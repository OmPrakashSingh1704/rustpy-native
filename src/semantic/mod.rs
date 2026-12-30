//! Name resolution and type inference.
//!
//! Parameters have no declared types, so a function is compiled once per
//! combination of argument types it is called with: `add(1, 2)` and
//! `add("a", "b")` give two native functions. Such a copy is an [`Instance`].
//!
//! Recursive functions need their own return type while it is being inferred.
//! The analyzer therefore walks the whole program repeatedly. Types start as
//! `Unknown`, only ever change from `Unknown` to a known type, and are kept
//! between rounds, so the process reaches a fixed point. A last strict round
//! rejects whatever is still unknown and yields the typed tree.
//!
//! The type of `[]` is a list of `Unknown`. It is completed by later uses such
//! as `append`. Because several names can refer to the same list, that must
//! also reach the places the list came from: see [`Analyzer::refine`].

mod calls;
mod classes;
mod functions;
mod exceptions;
mod library;
mod scopes;
pub mod typed;

use crate::error::{err, Pos, Result};
use crate::parser::ast::{self, BinaryOp, LogicalOp, UnaryOp};
use std::collections::{HashMap, HashSet};
use calls::Given;
use classes::ClassData;
use functions::Callable;
use scopes::label;
use typed::*;

#[derive(Debug)]
pub struct Analysis {
    pub program: Program,
    pub warnings: Vec<String>,
}

pub fn analyze(module: &ast::Module) -> Result<Analysis> {
    let extended = exceptions::with_builtin_classes(module);
    let module = extended.as_ref().unwrap_or(module);
    let mut functions = HashMap::new();
    let mut module_names = HashSet::new();
    assigned_names(&module.body, &mut module_names);
    for stmt in &module.body {
        let ast::StmtKind::FunctionDef(def) = &stmt.kind else { continue };
        if !def.decorators.is_empty() {
            // The name is a variable for what the decorators return.
            module_names.insert(def.name.clone());
            continue;
        }
        if module_names.contains(&def.name) {
            return err(stmt.pos, format!("'{}' is used both as a function and as a variable", def.name));
        }
        if functions.insert(def.name.clone(), Source::new(def, stmt.pos)?).is_some() {
            return err(stmt.pos, format!("function '{}' is defined twice", def.name));
        }
    }
    let (classes, fields) = classes::collect(module, &mut functions, &mut module_names)?;
    let module_cells = scopes::scan(module, &mut functions)?;
    for source in functions.values() {
        for name in &source.globals {
            if functions.contains_key(name) || classes.iter().any(|c| c.info.0.name == *name) {
                return err(source.pos, format!("cannot rebind function '{name}' with 'global'"));
            }
            module_names.insert(name.clone());
        }
    }

    // Defaults are evaluated once, where the function is defined.
    for (name, source) in functions.iter().filter(|(name, _)| !name.contains('@')) {
        for param in source.def.params.iter().filter(|p| p.default.as_ref().is_some_and(|d| !calls::is_constant(d))) {
            module_names.insert(calls::default_name(name, param));
        }
    }

    let mut deleted_globals = HashSet::new();
    for source in functions.values() {
        let mut deleted = HashSet::new();
        deleted_names(&source.def.body, &mut deleted);
        deleted_globals.extend(deleted.intersection(&source.globals).cloned());
    }

    let mut analyzer = Analyzer {
        functions,
        deleted_globals,
        module_names,
        classes,
        fields,
        hooks: HashMap::new(),
        globals: Vec::new(),
        instances: vec![Instance { name: "<module>".into(), ..Instance::default() }],
        changed: true,
        settled: false,
        strict: false,
        keyword_types: HashMap::new(),
        module_cells,
        callables: Vec::new(),
        live: Vec::new(),
    };
    for settled in [false, true] {
        (analyzer.settled, analyzer.changed) = (settled, true);
        while analyzer.changed {
            analyzer.changed = false;
            analyzer.round(module)?;
        }
    }
    analyzer.find_live();
    analyzer.strict = true;
    // Specializations that turned out not to be needed stay empty.
    analyzer.instances.iter_mut().for_each(|instance| instance.body = None);
    analyzer.round(module)?;

    let mut warnings = Vec::new();
    for stmt in &module.body {
        if let ast::StmtKind::FunctionDef(def) = &stmt.kind {
            if def.decorators.is_empty() && !analyzer.instances.iter().any(|i| i.name == def.name) {
                warnings.push(format!(
                    "line {}: function '{}' is never called, so it was not type-checked or compiled",
                    stmt.pos.line, def.name
                ));
            }
        }
    }
    warnings.extend(analyzer.class_warnings());
    warnings.extend(analyzer.nested_warnings());
    let values = analyzer.function_values();
    let classes = analyzer.class_layouts();
    let captures: Vec<usize> =
        analyzer.instances.iter().map(|i| analyzer.functions.get(&i.name).map_or(0, |f| f.captures.len())).collect();
    let functions = analyzer
        .instances
        .into_iter()
        .zip(captures)
        .map(|(i, captures)| Function {
            name: label(&i.name).to_string(),
            params: i.args.len() + captures,
            captures,
            locals: i.locals,
            ret: i.ret,
            body: i.body.unwrap_or_default(),
        })
        .collect();
    let catches = exceptions::catches(module);
    let program = Program { functions, globals: analyzer.globals, classes, values, fields: analyzer.fields, catches };
    Ok(Analysis { program, warnings })
}

/// Collects every name that a list of statements assigns or deletes.
fn assigned_names(body: &[ast::Stmt], names: &mut HashSet<String>) {
    for stmt in body {
        match &stmt.kind {
            ast::StmtKind::Assign { name, .. } | ast::StmtKind::AugAssign { name, .. } => {
                names.insert(name.clone());
            }
            ast::StmtKind::Unpack { target, .. } | ast::StmtKind::For { target, .. } => target_names(target, names),
            ast::StmtKind::Delete(targets) => targets.iter().for_each(|target| target_names(target, names)),
            ast::StmtKind::With { target: Some(target), .. } => target_names(target, names),
            _ => {}
        }
        let (exprs, blocks) = stmt.parts();
        exprs.into_iter().for_each(|expr| named_names(expr, names));
        blocks.into_iter().for_each(|block| assigned_names(block, names));
    }
}

/// Collects the names that a target assigns.
fn target_names(target: &ast::Expr, names: &mut HashSet<String>) {
    match &target.kind {
        ast::ExprKind::Name(name) => {
            names.insert(name.clone());
        }
        ast::ExprKind::Tuple(targets) | ast::ExprKind::Chain(targets) => {
            targets.iter().for_each(|target| target_names(target, names));
        }
        ast::ExprKind::Starred(target) => target_names(target, names),
        _ => named_names(target, names),
    }
}

/// Collects the names that `:=` assigns in an expression.
fn named_names(expr: &ast::Expr, names: &mut HashSet<String>) {
    if let ast::ExprKind::Named { name, .. } = &expr.kind {
        names.insert(name.clone());
    }
    if let ast::ExprKind::Lambda(def) = &expr.kind {
        // Its body has its own variables.
        return def.params.iter().filter_map(|p| p.default.as_ref()).for_each(|default| named_names(default, names));
    }
    expr.children().into_iter().for_each(|child| named_names(child, names));
}

/// Collects the names that statements delete.
fn deleted_names(body: &[ast::Stmt], names: &mut HashSet<String>) {
    for stmt in body {
        if let ast::StmtKind::Delete(targets) = &stmt.kind {
            for target in targets {
                if let ast::ExprKind::Name(name) = &target.kind {
                    names.insert(name.clone());
                }
            }
        }
        stmt.parts().1.into_iter().for_each(|block| deleted_names(block, names));
    }
}

/// Without what `body` may delete, these variables are assigned.
fn without_deleted(mut flow: Flow, body: &[ast::Stmt]) -> Flow {
    if let Some(assigned) = &mut flow {
        let mut deleted = HashSet::new();
        deleted_names(body, &mut deleted);
        // Some variables have other names inside, such as `name@value`.
        assigned.retain(|name| !deleted.contains(name.split('@').next().unwrap_or(name)));
    }
    flow
}

/// Collects the names in `global` statements.
fn global_names(body: &[ast::Stmt], names: &mut HashSet<String>) {
    for stmt in body {
        match &stmt.kind {
            ast::StmtKind::Global(list) => names.extend(list.iter().cloned()),
            ast::StmtKind::If { body, else_body, .. }
            | ast::StmtKind::While { body, else_body, .. }
            | ast::StmtKind::For { body, else_body, .. } => {
                global_names(body, names);
                global_names(else_body, names);
            }
            ast::StmtKind::Try { .. } | ast::StmtKind::With { .. } => {
                stmt.parts().1.into_iter().for_each(|block| global_names(block, names));
            }
            _ => {}
        }
    }
}

/// A source function with its scope information.
struct Source<'a> {
    def: &'a ast::FunctionDef,
    pos: Pos,
    locals: HashSet<String>,
    globals: HashSet<String>,
    nonlocals: HashSet<String>,
    // The rest is filled in by `scopes::scan`.
    /// The function around this one; empty for the module.
    parent: String,
    /// What is passed to it after the arguments.
    captures: Vec<scopes::Capture>,
    /// Nested functions of functions around this one that it uses, by name.
    outer: HashMap<String, String>,
    /// Its variables that nested functions use while they can still change.
    cells: HashSet<String>,
}

impl<'a> Source<'a> {
    fn new(def: &'a ast::FunctionDef, pos: Pos) -> Result<Self> {
        let mut globals = HashSet::new();
        global_names(&def.body, &mut globals);
        if let Some(name) = def.params.iter().map(|p| &p.name).find(|p| globals.contains(*p)) {
            return err(pos, format!("'{name}' is both a parameter and global"));
        }
        let mut locals = def.params.iter().map(|p| p.name.clone()).collect();
        assigned_names(&def.body, &mut locals);
        let mut nested = Vec::new();
        scopes::definitions(&def.body, &mut nested);
        locals.extend(nested.iter().map(|(def, _)| def.name.clone()));
        let mut nonlocals = HashSet::new();
        scopes::nonlocal_names(&def.body, false, &mut nonlocals);
        if let Some(name) = nonlocals.iter().find(|n| globals.contains(*n) || def.params.iter().any(|p| p.name == **n)) {
            return err(pos, format!("'{name}' cannot be 'nonlocal' and also a parameter or global"));
        }
        locals.retain(|name| !globals.contains(name) && !nonlocals.contains(name));
        Ok(Source {
            def,
            pos,
            locals,
            globals,
            nonlocals,
            parent: String::new(),
            captures: Vec::new(),
            outer: HashMap::new(),
            cells: HashSet::new(),
        })
    }
}

#[derive(Default)]
struct Instance {
    /// The key of the function in [`Analyzer::functions`].
    name: String,
    /// If it captures variables, the instance of the function around it.
    parent: Option<usize>,
    /// The names in `**kwargs`, if they are known and the function passes them on.
    keywords: Option<Vec<String>>,
    /// Parameters that a new variable has replaced, see `replace_none`.
    renamed: HashSet<String>,
    args: Vec<Type>,
    /// The parameters, the captured variables, and all others.
    locals: Vec<Variable>,
    ret: Type,
    /// The result of the current round.
    body: Option<Vec<Stmt>>,
    visited: bool,
    /// Whether the walk of the body has found a way to return.
    returned: bool,
    /// Whether calls always end with an exception.
    never_returns: bool,
}

impl Default for Type {
    fn default() -> Self {
        Type::Unknown
    }
}

struct Analyzer<'a> {
    /// Methods are called `Class.method`. The keys of nested and decorated
    /// functions, lambdas and helpers contain an `@`.
    functions: HashMap<String, Source<'a>>,
    classes: Vec<ClassData<'a>>,
    fields: Vec<FieldInfo>,
    /// The functions for [`HOOKS`], by class and position.
    hooks: HashMap<(usize, usize), usize>,
    /// Every name the module assigns, directly or through `global`. Class
    /// variables are called `Class.variable`.
    module_names: HashSet<String>,
    /// Module variables that some function deletes, so that no code can be sure
    /// that they are assigned.
    deleted_globals: HashSet<String>,
    /// The module variables that functions were found to use.
    globals: Vec<Variable>,
    /// `instances[0]` is the module itself. Indexes are stable across rounds.
    instances: Vec<Instance>,
    changed: bool,
    /// Whether the types of all arguments that occur are known. What can then
    /// still be empty everywhere gets some type.
    settled: bool,
    strict: bool,
    /// The type of the values that each function gets in `**kwargs`.
    keyword_types: HashMap<String, Type>,
    /// Variables of comprehensions in the module that need cells.
    module_cells: HashSet<String>,
    /// The functions that are used as values. Indexes are stable.
    callables: Vec<Callable>,
    /// Which instances the finished program needs. Set before the last round.
    live: Vec<bool>,
}

/// The variables certainly assigned at a program point; `None` if the point is
/// unreachable.
type Flow = Option<HashSet<String>>;

fn join(a: Flow, b: Flow) -> Flow {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.intersection(&b).cloned().collect()),
        (a, b) => a.or(b),
    }
}

/// State for the function body being walked.
struct Context {
    instance: usize,
    flow: Flow,
    /// For each enclosing loop, whether a `break` was seen.
    breaks: Vec<bool>,
    /// Functions whose `def` has run. Only tracked for the module.
    defined: HashSet<String>,
    /// The number of enclosing `except` blocks.
    handlers: u32,
    /// The loop variables of enclosing comprehensions, with the names of the
    /// local variables that hold them.
    scopes: Vec<(String, String)>,
    /// Whether the current statement always runs, and only once, if the
    /// function does not return earlier.
    straight: bool,
    /// Variables of this function that function values already use.
    captured: HashSet<String>,
}

impl Context {
    /// The variable that a name in the source refers to.
    fn scoped<'n>(&'n self, name: &'n str) -> &'n str {
        self.scopes.iter().rev().find(|(n, _)| n == name).map_or(name, |(_, hidden)| hidden)
    }
}

impl<'a> Analyzer<'a> {
    fn round(&mut self, module: &ast::Module) -> Result<()> {
        for instance in &mut self.instances {
            instance.visited = false;
        }
        self.body(0, &module.body)?;
        self.class_hooks()
    }

    fn body(&mut self, instance: usize, body: &[ast::Stmt]) -> Result<()> {
        self.instances[instance].visited = true;
        self.instances[instance].returned = false;
        self.share_types(instance)?;
        let params = self.instances[instance].args.len();
        let mut assigned: HashSet<String> =
            self.instances[instance].locals[..params].iter().map(|v| v.name.clone()).collect();
        let mut scopes = Vec::new();
        if instance != 0 {
            for capture in self.functions[self.instances[instance].name.as_str()].captures.iter().filter(|c| !c.default) {
                scopes.push((capture.visible.clone(), capture.hidden()));
                if !capture.cell {
                    assigned.insert(capture.hidden());
                }
            }
        }
        let mut cx = Context {
            instance,
            flow: Some(assigned),
            breaks: Vec::new(),
            defined: HashSet::new(),
            handlers: 0,
            scopes,
            straight: instance != 0,
            captured: HashSet::new(),
        };
        let typed = self.block(&mut cx, body)?;
        if cx.flow.is_some() {
            // Control can reach the end, which returns None.
            let ret = self.instances[instance].ret;
            if !matches!(ret, Type::None | Type::Unknown) && !ret.is_nullable() {
                let name = &self.instances[instance].name;
                let pos = self.functions[name.as_str()].pos;
                let name = label(name);
                return err(pos, format!("'{name}' returns {ret} on some paths but can also end without 'return'"));
            }
            self.returns(&cx, Type::None, Pos::default())?;
        }
        self.share_types(instance)?;
        let never_returns = !self.instances[instance].returned;
        self.changed |= never_returns != self.instances[instance].never_returns;
        self.instances[instance].never_returns = never_returns;
        if never_returns {
            // Callers need some type for the result.
            self.returns(&cx, Type::None, Pos::default())?;
        }
        // The types of parameters can have been widened, see `specialize`.
        let instance = &mut self.instances[instance];
        for (arg, local) in instance.args.iter_mut().zip(&instance.locals) {
            *arg = local.ty;
        }
        instance.body = Some(typed);
        Ok(())
    }

    fn returns(&mut self, cx: &Context, ty: Type, pos: Pos) -> Result<()> {
        let instance = &mut self.instances[cx.instance];
        let Some(merged) = instance.ret.merge(ty) else {
            return err(pos, format!("'{}' returns {ty} here but {} elsewhere", label(&instance.name), instance.ret));
        };
        self.changed |= merged != instance.ret;
        instance.ret = merged;
        instance.returned = true;
        Ok(())
    }

    // ---- Variables ----

    fn is_local(&self, cx: &Context, name: &str) -> bool {
        cx.instance != 0 && self.functions[self.instances[cx.instance].name.as_str()].locals.contains(name)
    }

    /// Finds a variable, creating it on first sight. `None` if no such name.
    fn resolve(&mut self, cx: &Context, name: &str) -> Option<VarRef> {
        let name = cx.scoped(name);
        let mut new = Variable { name: name.to_string(), ty: Type::Unknown, needs_flag: false, cell: false };
        let local = name.contains('@') || self.is_local(cx, name);
        if !local {
            if !self.module_names.contains(name) {
                return None;
            }
            if let Some(index) = self.globals.iter().position(|v| v.name == name) {
                return Some(VarRef::Global(index));
            }
            if cx.instance != 0 {
                // The module may have treated the name as its own local so
                // far; `changed` makes the next round see it as shared.
                self.globals.push(new);
                self.changed = true;
                return Some(VarRef::Global(self.globals.len() - 1));
            }
        }
        new.cell = self.is_cell(cx.instance, name);
        let locals = &mut self.instances[cx.instance].locals;
        Some(VarRef::Local(locals.iter().position(|v| v.name == name).unwrap_or_else(|| {
            locals.push(new);
            locals.len() - 1
        })))
    }

    fn variable(&mut self, cx: &Context, var: VarRef) -> &mut Variable {
        match var {
            VarRef::Local(index) => &mut self.instances[cx.instance].locals[index],
            VarRef::Global(index) => &mut self.globals[index],
        }
    }

    fn assign(&mut self, cx: &mut Context, name: &str, ty: Type, pos: Pos) -> Result<VarRef> {
        if self.functions.contains_key(name) && !self.is_local(cx, name) {
            return err(pos, format!("cannot assign to function '{name}'"));
        }
        let var = self.resolve(cx, name).expect("assigned names were collected");
        let variable = self.variable(cx, var);
        if let Some(merged) = variable.ty.merge(ty) {
            let changed = merged != variable.ty;
            variable.ty = merged;
            self.changed |= changed;
        } else {
            let hint = if (variable.ty, ty) == (Type::Int, Type::Float) {
                "; start it as a float, such as 0.0"
            } else {
                ""
            };
            return err(pos, format!("cannot assign {ty} to '{name}', which is {}{hint}", variable.ty));
        }
        let certain = self.is_local(cx, name) || !self.deleted_globals.contains(name);
        if let Some(assigned) = cx.flow.as_mut().filter(|_| certain) {
            let name = cx.scopes.iter().rev().find(|(n, _)| n == name).map_or(name, |(_, hidden)| hidden);
            assigned.insert(name.to_string());
        }
        Ok(var)
    }

    /// Assigns the value of an expression.
    fn assign_value(&mut self, cx: &mut Context, name: &str, value: &mut Expr, pos: Pos) -> Result<VarRef> {
        let var = self.assign(cx, name, value.ty, pos)?;
        let ty = self.variable(cx, var).ty;
        self.refine(cx, value, ty);
        Ok(var)
    }

    /// Completes the list type of an expression with `ty`, which must be the
    /// result of merging it with another type, and passes the new knowledge on
    /// to wherever the list comes from.
    fn refine(&mut self, cx: &Context, expr: &mut Expr, ty: Type) {
        // An object can be used where a more general type is expected. Only the
        // contents of containers must have exactly the type expected.
        if expr.ty == Type::None || expr.ty.is_nullable() {
            return;
        }
        // A contradiction is reported where the value is used.
        let Some(ty) = expr.ty.merge(ty) else { return };
        if expr.ty == ty || expr.ty == Type::Unknown {
            return;
        }
        expr.ty = ty;
        match &mut expr.kind {
            ExprKind::Load { var, .. } => {
                let variable = self.variable(cx, *var);
                let merged = variable.ty.merge(ty).unwrap_or(variable.ty);
                let changed = merged != variable.ty;
                variable.ty = merged;
                self.changed |= changed;
            }
            ExprKind::Call { function, .. } if *function != 0 => {
                let instance = &mut self.instances[*function];
                let merged = instance.ret.merge(ty).unwrap_or(instance.ret);
                self.changed |= merged != instance.ret;
                instance.ret = merged;
            }
            ExprKind::Invoke { targets, .. } | ExprKind::CallValue { targets, .. } => {
                for (_, target) in targets {
                    let instance = &mut self.instances[target.function];
                    let merged = instance.ret.merge(ty).unwrap_or(instance.ret);
                    self.changed |= merged != instance.ret;
                    instance.ret = merged;
                }
            }
            ExprKind::Let { body, .. } => self.refine(cx, body, ty),
            ExprKind::Keep { var, value } | ExprKind::Store { var, value } => {
                let variable = self.variable(cx, *var);
                variable.ty = variable.ty.merge(ty).unwrap_or(variable.ty);
                self.refine(cx, value, ty);
            }
            ExprKind::Attribute { field, defaults, .. } => {
                if let Some(field) = field {
                    let info = &mut self.fields[field.id];
                    let merged = info.ty.merge(ty).unwrap_or(info.ty);
                    self.changed |= merged != info.ty;
                    info.ty = merged;
                }
                for (_, value) in defaults {
                    self.refine(cx, value, ty);
                }
            }
            ExprKind::List(items) => {
                for item in items {
                    self.refine(cx, item, ty.item());
                }
            }
            ExprKind::Tuple(items) => {
                let Type::Tuple(types) = ty else { return };
                for (item, ty) in items.iter_mut().zip(types) {
                    self.refine(cx, item, *ty);
                }
            }
            ExprKind::TupleItem { base, index } => {
                let Type::Tuple(types) = base.ty else { return };
                let mut types = vec![Type::Unknown; types.len()];
                types[*index] = ty;
                self.refine(cx, base, Type::tuple(types));
            }
            ExprKind::TupleSlice { base, indexes } => {
                let (Type::Tuple(types), Type::Tuple(known)) = (base.ty, ty) else { return };
                let mut types = vec![Type::Unknown; types.len()];
                for (index, ty) in indexes.iter().zip(known) {
                    types[*index] = *ty;
                }
                self.refine(cx, base, Type::tuple(types));
            }
            ExprKind::Binary { left, op: BinaryOp::Add, right } if matches!(ty, Type::Tuple(_)) => {
                let (Type::Tuple(types), Type::Tuple(first)) = (ty, left.ty) else { return };
                let (first, second) = types.split_at(first.len());
                self.refine(cx, left, Type::tuple(first.to_vec()));
                self.refine(cx, right, Type::tuple(second.to_vec()));
            }
            ExprKind::Dict(items) => {
                for (_, value) in items {
                    self.refine(cx, value, ty.item());
                }
            }
            ExprKind::Comprehension { element, value, .. } => {
                self.refine(cx, value.as_mut().unwrap_or(element), ty.item());
            }
            ExprKind::Conditional { then_value: a, else_value: b, .. }
            | ExprKind::And(a, b)
            | ExprKind::Or(a, b)
            | ExprKind::Binary { left: a, op: BinaryOp::Add, right: b } => {
                self.refine(cx, a, ty);
                self.refine(cx, b, ty);
            }
            ExprKind::Binary { left, right, .. } => {
                let list = if matches!(left.ty, Type::List(_)) { left } else { right };
                self.refine(cx, list, ty);
            }
            ExprKind::Slice { base, .. } => self.refine(cx, base, ty),
            ExprKind::Index { base, .. } | ExprKind::Pop { list: base, .. } => self.refine_item(cx, base, ty),
            ExprKind::Method { method, object, args } => match method {
                Method::ListCopy | Method::DictCopy | Method::ListSorted | Method::ListSortedBy | Method::ListReversed => self.refine(cx, object, ty),
                Method::ListExtreme | Method::ListExtremeBy => self.refine(cx, object, ty.list()),
                Method::TupleIndex | Method::TupleToList => {
                    let Type::Tuple(types) = object.ty else { return };
                    let item = if *method == Method::TupleIndex { ty } else { ty.item() };
                    self.refine(cx, object, Type::tuple(vec![item; types.len()]));
                }
                Method::DictKeys => self.refine(cx, object, Type::dict(ty.item(), Type::Unknown)),
                Method::DictValues => self.refine_item(cx, object, ty.item()),
                Method::DictGet | Method::DictPop | Method::DictPopOr | Method::DictSetDefault => {
                    self.refine_item(cx, object, ty);
                    if let [_, default] = &mut args[..] {
                        self.refine(cx, default, ty);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    /// Refines a list or dict of which one item has the type `ty`.
    fn refine_item(&mut self, cx: &Context, container: &mut Expr, ty: Type) {
        match container.ty {
            Type::List(_) => self.refine(cx, container, ty.list()),
            Type::Dict(..) => self.refine(cx, container, Type::dict(Type::Unknown, ty)),
            _ => {}
        }
    }

    /// Gives two expressions their common type.
    fn same_type(&mut self, cx: &Context, a: &mut Expr, b: &mut Expr, pos: Pos) -> Result<Type> {
        let Some(ty) = a.ty.merge(b.ty) else {
            return err(pos, format!("both branches must have the same type, found {} and {}", a.ty, b.ty));
        };
        self.refine(cx, a, ty);
        self.refine(cx, b, ty);
        Ok(ty)
    }

    fn load(&mut self, cx: &mut Context, name: &str, pos: Pos) -> Result<Expr> {
        let Some(var) = self.resolve(cx, name) else {
            if name == "__name__" {
                return Ok(Expr { kind: ExprKind::Str("__main__".into()), ty: Type::Str, pos });
            }
            if let Some(function) = self.named_function(cx, name, pos)? {
                return Ok(function);
            }
            if self.functions.contains_key(name) || BUILTINS.contains(&name) || SEQUENCE_BUILTINS.contains(&name) {
                return err(pos, format!("function '{name}' can only be called, not used as a value"));
            }
            return err(pos, format!("name '{name}' is not defined"));
        };
        let checked = cx.flow.as_ref().is_some_and(|assigned| !assigned.contains(cx.scoped(name)));
        let strict = self.strict;
        let variable = self.variable(cx, var);
        variable.needs_flag |= checked;
        let ty = variable.ty;
        if strict && ty == Type::Unknown {
            return err(pos, format!("cannot infer the type of '{name}'"));
        }
        Ok(Expr { kind: ExprKind::Load { var, name: name.to_string(), checked }, ty, pos })
    }

    // ---- Statements ----

    fn block(&mut self, cx: &mut Context, body: &[ast::Stmt]) -> Result<Vec<Stmt>> {
        let mut out = Vec::new();
        for stmt in body {
            if let ast::StmtKind::ClassDef(def) = &stmt.kind {
                self.class_body(cx, def, &mut out)?;
            } else if let ast::StmtKind::FunctionDef(def) = &stmt.kind {
                if cx.instance != 0 || !def.decorators.is_empty() {
                    let definition = self.definition(cx, def, stmt.pos)?;
                    out.push(definition);
                    continue;
                }
                self.defaults(cx, &def.name, def, &mut out)?;
                cx.defined.insert(def.name.clone());
            } else if let ast::StmtKind::If { condition, body, else_body } = &stmt.kind {
                let condition = self.condition(cx, condition)?;
                if let Some(result) = calls::known(&condition) {
                    // For these argument types, only one branch ever runs, and
                    // the other one may not even make sense.
                    out.extend(self.block(cx, if result { body } else { else_body })?);
                    if cx.flow.is_none() {
                        break;
                    }
                    continue;
                }
                let before = cx.flow.clone();
                let body = self.nested_block(cx, body)?;
                let after_body = std::mem::replace(&mut cx.flow, before);
                let else_body = self.nested_block(cx, else_body)?;
                cx.flow = join(after_body, cx.flow.take());
                out.push(Stmt::If { condition, body, else_body });
            } else if let ast::StmtKind::Delete(targets) = &stmt.kind {
                for target in targets {
                    out.push(self.delete(cx, target, stmt.pos)?);
                }
            } else if let (ast::StmtKind::While { else_body, .. }, true) = (&stmt.kind, self.never_starts(cx, stmt)?) {
                out.extend(self.block(cx, else_body)?);
            } else if let (ast::StmtKind::For { iterable, else_body, .. }, true) = (&stmt.kind, self.is_empty(cx, stmt)?) {
                self.expr(cx, iterable)?;
                out.extend(self.block(cx, else_body)?);
            } else if let Some(stmt) = self.statement(cx, stmt)? {
                out.push(stmt);
            }
        }
        Ok(out)
    }

    /// Types statements that may not run, or run several times.
    fn nested_block(&mut self, cx: &mut Context, body: &[ast::Stmt]) -> Result<Vec<Stmt>> {
        let straight = std::mem::replace(&mut cx.straight, false);
        let body = self.block(cx, body);
        cx.straight = straight;
        body
    }

    /// Whether a statement is a `while` loop with a condition that is false for
    /// these argument types.
    fn never_starts(&mut self, cx: &mut Context, stmt: &ast::Stmt) -> Result<bool> {
        let ast::StmtKind::While { condition, .. } = &stmt.kind else { return Ok(false) };
        // If the loop does start, its condition is typed again.
        let before = cx.flow.clone();
        let never = calls::known(&self.condition(cx, condition)?) == Some(false);
        if !never {
            cx.flow = before;
        }
        Ok(never)
    }

    /// Whether a statement is a loop over an empty tuple in a variable, such as
    /// `*args` without arguments.
    fn is_empty(&mut self, cx: &mut Context, stmt: &ast::Stmt) -> Result<bool> {
        let ast::StmtKind::For { iterable, .. } = &stmt.kind else { return Ok(false) };
        self.is_empty_tuple(cx, iterable)
    }

    fn is_empty_tuple(&mut self, cx: &mut Context, expr: &ast::Expr) -> Result<bool> {
        let ast::ExprKind::Name(name) = &expr.kind else { return Ok(false) };
        if self.resolve(cx, name).is_none() {
            return Ok(false);
        }
        let value = self.load(cx, name, expr.pos)?;
        Ok(value.ty == Type::tuple(Vec::new()) && calls::is_loaded(&value))
    }

    fn statement(&mut self, cx: &mut Context, stmt: &ast::Stmt) -> Result<Option<Stmt>> {
        let pos = stmt.pos;
        Ok(Some(match &stmt.kind {
            ast::StmtKind::Pass | ast::StmtKind::Global(_) | ast::StmtKind::Nonlocal(_) => return Ok(None),
            ast::StmtKind::FunctionDef(_) | ast::StmtKind::ClassDef(_) | ast::StmtKind::If { .. } | ast::StmtKind::Delete(_) => unreachable!("handled by `block`"),
            ast::StmtKind::Expr(expr) => Stmt::Expr(self.expr(cx, expr)?),
            ast::StmtKind::Assign { name, annotation, value } => {
                let mut value = self.expr(cx, value)?;
                self.declare(cx, annotation.as_ref(), &mut value);
                if cx.straight && !matches!(value.ty, Type::None | Type::Class(_) | Type::Unknown) {
                    self.replace_none(cx, name);
                }
                Stmt::Assign { var: self.assign_value(cx, name, &mut value, pos)?, value }
            }
            ast::StmtKind::AssignIndex { base, index, value } => {
                let mut value = self.expr(cx, value)?;
                let base = self.expr(cx, base)?;
                if let Type::Class(_) = base.ty {
                    let index = self.expr(cx, index)?;
                    return Ok(Some(Stmt::Expr(self.invoke(cx, base, "__setitem__", Given::plain(vec![index, value]), 2, pos)?)));
                }
                let (mut base, index) = self.subscript_of(cx, base, index)?;
                self.item_value(cx, &mut base, &mut value)?;
                self.known_items(&base)?;
                Stmt::AssignIndex { base, index, value }
            }
            ast::StmtKind::AugAssignIndex { base, index, op, value } => {
                let (mut base, index) = self.subscript(cx, base, index)?;
                self.known_items(&base)?;
                let ty = base.ty.item();
                let mut right = self.expr(cx, value)?;
                if *op == BinaryOp::Add && matches!(ty, Type::List(_)) {
                    let mut target = Expr {
                        kind: ExprKind::Index { base: Box::new(base), index: Box::new(index) },
                        ty,
                        pos,
                    };
                    self.extend(cx, &mut target, &mut right, pos)?;
                    return Ok(Some(Stmt::Extend { target, value: right }));
                }
                let item = Expr { kind: ExprKind::Item, ty, pos };
                let mut value = self.binary(cx, item, *op, right, pos)?;
                self.item_value(cx, &mut base, &mut value)?;
                Stmt::UpdateIndex { base, index, value }
            }
            ast::StmtKind::AugAssign { name, op, value } => {
                self.update_variable(cx, name, *op, value, pos)?
            }
            ast::StmtKind::AssignAttribute { object, name, annotation, value } => {
                let mut value = self.expr(cx, value)?;
                self.declare(cx, annotation.as_ref(), &mut value);
                if let Some(variable) = self.class_variable(cx, object, name, true)? {
                    return Ok(Some(Stmt::Assign { var: self.assign_value(cx, &variable, &mut value, pos)?, value }));
                }
                let (object, field) = self.attribute_target(cx, object, name, value.ty, pos)?;
                let ty = field.map_or(Type::Unknown, |field| self.fields[field.id].ty);
                self.refine(cx, &mut value, ty);
                let field = field.unwrap_or(Field { slot: 0, id: 0 });
                Stmt::AssignAttribute { object, field, value }
            }
            ast::StmtKind::AugAssignAttribute { object, name, op, value } => {
                if let Some(variable) = self.class_variable(cx, object, name, true)? {
                    return self.update_variable(cx, &variable, *op, value, pos).map(Some);
                }
                let mut target = self.attribute(cx, object, name, pos)?;
                let mut right = self.expr(cx, value)?;
                if *op == BinaryOp::Add && matches!(target.ty, Type::List(_)) {
                    self.extend(cx, &mut target, &mut right, pos)?;
                    self.updatable(&target, name)?;
                    return Ok(Some(Stmt::Extend { target, value: right }));
                }
                let item = Expr { kind: ExprKind::Item, ty: target.ty, pos };
                let mut value = self.binary(cx, item, *op, right, pos)?;
                self.updatable(&target, name)?;
                if let ExprKind::Attribute { field: Some(field), .. } = target.kind {
                    self.assign_field(field.id, name, value.ty, pos)?;
                    self.refine(cx, &mut value, self.fields[field.id].ty);
                }
                Stmt::UpdateAttribute { target, value }
            }
            ast::StmtKind::Return(value) => {
                let mut value = value.as_ref().map(|v| self.expr(cx, v)).transpose()?;
                self.returns(cx, value.as_ref().map_or(Type::None, |v| v.ty), pos)?;
                if let Some(value) = &mut value {
                    self.refine(cx, value, self.instances[cx.instance].ret);
                }
                cx.flow = None;
                Stmt::Return(value)
            }
            ast::StmtKind::Raise { value, cause } => self.raise(cx, value.as_ref(), cause.as_ref(), pos)?,
            ast::StmtKind::Assert { condition, message } => self.assert(cx, condition, message.as_ref(), pos)?,
            ast::StmtKind::Try { body, handlers, else_body, finally_body } => {
                self.try_statement(cx, body, handlers, else_body, finally_body)?
            }
            ast::StmtKind::With { manager, target, body } => {
                self.with_statement(cx, manager, target.as_ref(), body, pos)?
            }
            ast::StmtKind::Break => {
                *cx.breaks.last_mut().expect("the parser checks 'break'") = true;
                cx.flow = None;
                Stmt::Break
            }
            ast::StmtKind::Continue => {
                cx.flow = None;
                Stmt::Continue
            }
            ast::StmtKind::While { condition, body, else_body } => {
                cx.flow = without_deleted(cx.flow.take(), body);
                let condition = self.condition(cx, condition)?;
                let endless = matches!(condition.kind, ExprKind::Bool(true));
                let before = cx.flow.clone();
                let (body, else_body) = self.loop_blocks(cx, body, else_body, before, endless)?;
                Stmt::While { condition, body, else_body }
            }
            ast::StmtKind::For { target, iterable, body, else_body } => {
                let (mut iterable, ty) = self.iterable(cx, iterable)?;
                cx.flow = without_deleted(cx.flow.take(), body);
                let before = cx.flow.clone();
                let pattern = self.bind_loop(cx, target, &mut iterable, ty, None)?;
                let (body, else_body) = self.loop_blocks(cx, body, else_body, before, false)?;
                Stmt::For { pattern, iterable, body, else_body }
            }
            ast::StmtKind::Unpack { target, value } => {
                let mut value = self.expr(cx, value)?;
                let mut pattern = self.bind(cx, target, value.ty, None)?;
                let ty = self.pattern_type(cx, &pattern, value.ty);
                self.refine(cx, &mut value, ty);
                if let ast::ExprKind::Chain(_) = target.kind {
                    // One target can say something about the types of the others.
                    pattern = self.bind(cx, target, value.ty, None)?;
                }
                Stmt::Unpack { pattern, value }
            }
        }))
    }

    /// Types `del target`.
    fn delete(&mut self, cx: &mut Context, target: &ast::Expr, pos: Pos) -> Result<Stmt> {
        if let ast::ExprKind::Name(name) = &target.kind {
            let hidden = cx.scoped(name).to_string();
            let source = self.functions.get(&self.instances[cx.instance].name);
            if source.is_some_and(|source| source.captures.iter().any(|c| !c.default && c.hidden() == hidden)) {
                return err(target.pos, format!("cannot delete '{name}', which belongs to the function around this one"));
            }
            let ExprKind::Load { var, checked, .. } = self.load(cx, name, target.pos)?.kind else {
                return err(target.pos, format!("cannot delete '{name}'"));
            };
            self.variable(cx, var).needs_flag = true;
            if let Some(assigned) = &mut cx.flow {
                assigned.remove(&hidden);
            }
            return Ok(Stmt::Delete { var, name: name.clone(), checked, pos });
        }
        let ast::ExprKind::Index { base, index } = &target.kind else { unreachable!("the parser checks targets") };
        let (base, index) = self.subscript(cx, base, index)?;
        let (method, ty) = match base.ty {
            Type::Dict(..) => (Method::DictPop, base.ty.item()),
            Type::Str => return err(pos, "strings cannot be changed"),
            _ => (Method::ListDelete, Type::None),
        };
        self.known_items(&base)?;
        let kind = ExprKind::Method { method, object: Box::new(base), args: vec![index] };
        Ok(Stmt::Expr(Expr { kind, ty, pos }))
    }

    /// Prepares for an assignment to a parameter that is None in this instance,
    /// as in `if x is None: x = []`. From here on, a new variable holds the
    /// value, which can have any type.
    fn replace_none(&mut self, cx: &mut Context, name: &str) {
        let args = &self.instances[cx.instance].args;
        let param = self.instances[cx.instance].locals[..args.len()].iter().position(|local| local.name == name);
        let replaceable = cx.scoped(name) == name && !cx.captured.contains(name);
        if param.is_some_and(|i| args[i] == Type::None) && replaceable {
            self.instances[cx.instance].renamed.insert(name.to_string());
            cx.scopes.push((name.to_string(), format!("{name}@value")));
        }
    }

    /// `name op= value`
    fn update_variable(
        &mut self,
        cx: &mut Context,
        name: &str,
        op: BinaryOp,
        value: &ast::Expr,
        pos: Pos,
    ) -> Result<Stmt> {
        let mut left = self.load(cx, name, pos)?;
        let mut right = self.expr(cx, value)?;
        if op == BinaryOp::Add && matches!(left.ty, Type::List(_)) {
            self.extend(cx, &mut left, &mut right, pos)?;
            return Ok(Stmt::Extend { target: left, value: right });
        }
        let mut value = self.binary(cx, left, op, right, pos)?;
        Ok(Stmt::Assign { var: self.assign_value(cx, name, &mut value, pos)?, value })
    }

    /// Completes the type of a value with that in an annotation.
    fn declare(&mut self, cx: &Context, annotation: Option<&ast::Annotation>, value: &mut Expr) {
        if value.ty.has_unknown() {
            let declared = annotation.and_then(|annotation| self.annotated_type(annotation));
            if let Some(ty) = declared.and_then(|ty| ty.merge(value.ty)) {
                self.refine(cx, value, ty);
            }
        }
    }

    /// Reads an annotation such as `list[int]`. `None` for anything unusual.
    fn annotated_type(&self, annotation: &ast::Annotation) -> Option<Type> {
        let read = |annotation| self.annotated_type(annotation);
        match (annotation.name.as_str(), &annotation.args[..]) {
            ("int", []) => Some(Type::Int),
            ("float", []) => Some(Type::Float),
            ("bool", []) => Some(Type::Bool),
            ("str", []) => Some(Type::Str),
            ("None", []) => Some(Type::None),
            ("list" | "List", [item]) => read(item).map(Type::list),
            ("tuple" | "Tuple", items) => Some(Type::tuple(items.iter().map(read).collect::<Option<_>>()?)),
            ("dict" | "Dict", [key, value]) => Some(Type::dict(read(key)?, read(value)?)),
            ("Optional", [item]) => read(item).filter(|ty| matches!(ty, Type::Class(_))),
            (name, []) => self.classes.iter().find(|c| c.info.0.name == name).map(|c| Type::Class(c.info)),
            _ => None,
        }
    }

    /// In early rounds, a variable that is None so far may turn out to hold
    /// objects, so its type does not count as known where None has no meaning.
    fn soften(&self, value: &mut Expr) {
        if !self.strict && value.ty == Type::None {
            value.ty = Type::Unknown;
        }
    }

    /// Walks a loop's body and `else`. `before` is the flow state ahead of the
    /// loop, which is also what is certain once the loop has finished.
    fn loop_blocks(
        &mut self,
        cx: &mut Context,
        body: &[ast::Stmt],
        else_body: &[ast::Stmt],
        before: Flow,
        endless: bool,
    ) -> Result<(Vec<Stmt>, Vec<Stmt>)> {
        cx.breaks.push(false);
        // The condition can assign what the body then deletes.
        let after_break = without_deleted(before.clone(), body);
        let body = self.nested_block(cx, body)?;
        let breaks = cx.breaks.pop().unwrap();
        cx.flow = if endless { None } else { before };
        let else_body = self.nested_block(cx, else_body)?;
        if breaks {
            cx.flow = join(cx.flow.take(), after_break);
        }
        Ok((body, else_body))
    }

    fn range(&mut self, cx: &mut Context, iterable: &ast::Expr) -> Result<Range> {
        let pos = iterable.pos;
        let args = match &iterable.kind {
            ast::ExprKind::Call { args, keywords, .. } if keywords.is_empty() => args,
            _ => return err(pos, "range() takes no keyword arguments"),
        };
        let mut typed = Vec::new();
        for arg in args {
            let arg = self.expr(cx, arg)?;
            if !matches!(arg.ty, Type::Int | Type::Bool | Type::Unknown) {
                return err(arg.pos, format!("range() needs int arguments, not {}", arg.ty));
            }
            typed.push(arg);
        }
        let int = |n| Expr { kind: ExprKind::Int(n), ty: Type::Int, pos };
        let mut args = typed.into_iter();
        let (start, stop, step) = match (args.next(), args.next(), args.next(), args.next()) {
            (Some(stop), None, None, None) => (int(0), stop, int(1)),
            (Some(start), Some(stop), None, None) => (start, stop, int(1)),
            (Some(start), Some(stop), Some(step), None) => (start, stop, step),
            _ => return err(pos, "range() takes 1 to 3 arguments"),
        };
        Ok(Range { start, stop, step, reversed: false, pos })
    }

    // ---- Lists ----

    /// In the strict round, rejects containers whose items would have to be
    /// used although nothing says what they are.
    fn known_items(&self, container: &Expr) -> Result<()> {
        let unknown = match container.ty {
            Type::Dict(key, value) => *key == Type::Unknown || *value == Type::Unknown,
            ty => ty.item() == Type::Unknown,
        };
        if self.strict && unknown {
            return err(container.pos, format!("cannot infer the item type of this container; {ANNOTATE}"));
        }
        Ok(())
    }

    /// Types `base[index]`, up to checking what is known about the items.
    fn subscript(&mut self, cx: &mut Context, base: &ast::Expr, index: &ast::Expr) -> Result<(Expr, Expr)> {
        let base = self.expr(cx, base)?;
        self.subscript_of(cx, base, index)
    }

    fn subscript_of(&mut self, cx: &mut Context, mut base: Expr, index: &ast::Expr) -> Result<(Expr, Expr)> {
        self.soften(&mut base);
        let index = match base.ty {
            Type::Tuple(_) => return err(base.pos, "tuples cannot be changed"),
            Type::Dict(..) => self.key(cx, &mut base, index)?,
            Type::List(_) | Type::Str => self.index(cx, index)?,
            Type::Unknown => self.expr(cx, index)?,
            ty => return err(base.pos, format!("{ty} has no items")),
        };
        Ok((base, index))
    }

    /// Types `base[index]` for a tuple. The item's type is only known if the
    /// index is, or if all items have the same type.
    fn tuple_item(&mut self, cx: &mut Context, base: Expr, index: &ast::Expr, pos: Pos) -> Result<Expr> {
        let Type::Tuple(types) = base.ty else { unreachable!("checked by the caller") };
        let index = self.index(cx, index)?;
        let base = Box::new(base);
        if let ExprKind::Int(n) = index.kind {
            let at = if n < 0 { n + types.len() as i64 } else { n };
            let Some(ty) = usize::try_from(at).ok().and_then(|at| types.get(at)) else {
                return err(index.pos, format!("a tuple of {} items has no item {n}", types.len()));
            };
            return Ok(Expr { kind: ExprKind::TupleItem { base, index: at as usize }, ty: *ty, pos });
        }
        let Some(ty) = base.ty.common_item() else {
            return err(index.pos, format!("the index into {} must be a number, because the item types differ", base.ty));
        };
        Ok(Expr { kind: ExprKind::Method { method: Method::TupleIndex, object: base, args: vec![index] }, ty, pos })
    }

    fn index(&mut self, cx: &mut Context, index: &ast::Expr) -> Result<Expr> {
        let index = self.expr(cx, index)?;
        if !matches!(index.ty, Type::Int | Type::Bool | Type::Unknown) {
            return err(index.pos, format!("indices must be int, not {}", index.ty));
        }
        Ok(index)
    }

    /// Types an expression that is used as a key of `dict`.
    fn key(&mut self, cx: &mut Context, dict: &mut Expr, key: &ast::Expr) -> Result<Expr> {
        let key = self.expr(cx, key)?;
        self.key_type(cx, dict, key.ty, key.pos)?;
        Ok(key)
    }

    fn key_type(&mut self, cx: &Context, dict: &mut Expr, key: Type, pos: Pos) -> Result<()> {
        if !key.is_hashable() {
            let reason = if let Type::Class(_) = key { "its class defines __eq__" } else { "it can change" };
            return err(pos, format!("{key} cannot be a dict key, because {reason}"));
        }
        if dict.ty.key().merge(key).is_none() {
            return err(pos, format!("the keys of this dict are {}, not {key}", dict.ty.key()));
        }
        self.refine(cx, dict, Type::dict(key, Type::Unknown));
        Ok(())
    }

    /// Makes sure that a value of type `ty` can be an item of a list or a value
    /// of a dict.
    fn item_type(&mut self, cx: &Context, container: &mut Expr, ty: Type, pos: Pos) -> Result<()> {
        let part = match container.ty {
            Type::List(_) => ty.list(),
            Type::Dict(..) => Type::dict(Type::Unknown, ty),
            Type::Str => return err(container.pos, "strings cannot be changed"),
            _ => return Ok(()),
        };
        let Some(ty) = container.ty.merge(part) else {
            return err(pos, format!("cannot put {ty} into a {}", container.ty));
        };
        self.refine(cx, container, ty);
        Ok(())
    }

    /// Like [`Self::item_type`], for the value of an expression.
    fn item_value(&mut self, cx: &Context, container: &mut Expr, value: &mut Expr) -> Result<()> {
        self.item_type(cx, container, value.ty, value.pos)?;
        self.refine(cx, value, container.ty.item());
        Ok(())
    }

    fn extend(&mut self, cx: &Context, target: &mut Expr, value: &mut Expr, pos: Pos) -> Result<()> {
        let Some(ty) = target.ty.merge(value.ty) else {
            return err(pos, format!("cannot extend {} with {}", target.ty, value.ty));
        };
        self.refine(cx, target, ty);
        self.refine(cx, value, ty);
        Ok(())
    }

    /// Types an argument that must have a particular type.
    fn argument(&mut self, cx: &mut Context, arg: &ast::Expr, ty: Type) -> Result<Expr> {
        let arg = self.expr(cx, arg)?;
        if arg.ty.merge(ty).is_none() {
            return err(arg.pos, format!("expected {ty} here, found {}", arg.ty));
        }
        Ok(arg)
    }

    /// The `reverse` option of `sort` and `sorted`.
    fn reverse(&mut self, cx: &mut Context, keywords: &[(String, ast::Expr)], pos: Pos) -> Result<Expr> {
        match keywords {
            [] => Ok(Expr { kind: ExprKind::Bool(false), ty: Type::Bool, pos }),
            [(name, value)] if name == "reverse" => self.condition(cx, value),
            [(name, _), rest @ ..] | [rest @ .., (name, _)] if name == "key" => self.reverse(cx, rest, pos),
            [(name, value), ..] => err(value.pos, format!("option '{name}' is not supported yet")),
        }
    }

    fn orderable(&self, list: &Expr, pos: Pos) -> Result<()> {
        match list.ty.item() {
            item if item.is_ordered() => Ok(()),
            item => err(pos, format!("{item} items have no order")),
        }
    }

    fn method(
        &mut self,
        cx: &mut Context,
        object: &ast::Expr,
        name: &str,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Expr> {
        if let Some(call) = self.class_call(cx, object, name, args, keywords, pos)? {
            return Ok(call);
        }
        let mut object = Box::new(self.expr(cx, object)?);
        self.soften(&mut object);
        if let Type::Class(class) = object.ty {
            if self.method_of(class, name, pos).is_err() && self.has_field(class, name) {
                // The attribute holds a function.
                let callee = self.attribute_of(cx, *object, name, pos)?;
                return self.call_with(cx, callee, args, keywords, pos);
            }
            let Some(given) = self.given(cx, args, keywords)? else {
                return Ok(Expr { kind: ExprKind::None, ty: Type::Unknown, pos });
            };
            return self.invoke(cx, *object, name, given, 0, pos);
        }
        if object.ty == Type::Unknown {
            return Ok(Expr { kind: ExprKind::None, ty: Type::Unknown, pos });
        }
        if object.ty == Type::Str {
            return self.string_method(cx, object, name, args, keywords, pos);
        }
        if !keywords.is_empty() && name != "sort" {
            return err(pos, format!("'{name}' takes no keyword arguments here"));
        }
        let container = object.ty;
        let (method, args, ty) = match (container, name, args) {
            (Type::List(_), "append", [value]) => {
                let mut value = Box::new(self.expr(cx, value)?);
                self.item_value(cx, &mut object, &mut value)?;
                return Ok(Expr { kind: ExprKind::Append { list: object, value }, ty: Type::None, pos });
            }
            (Type::List(_), "pop", [] | [_]) => {
                self.known_items(&object)?;
                let index = args.first().map(|i| self.index(cx, i)).transpose()?.map(Box::new);
                return Ok(Expr { ty: object.ty.item(), kind: ExprKind::Pop { list: object, index }, pos });
            }
            (Type::List(_), "sort", []) => {
                if let Some(key) = key_option(keywords) {
                    let reverse = self.reverse(cx, keywords, pos)?;
                    return self.by_key(cx, *object, key, reverse, Method::ListSortBy, pos);
                }
                self.orderable(&object, pos)?;
                (Method::ListSort, vec![self.reverse(cx, keywords, pos)?], Type::None)
            }
            (Type::List(_), "reverse", []) => (Method::ListReverse, vec![], Type::None),
            (Type::List(_), "clear", []) => (Method::ListClear, vec![], Type::None),
            (Type::List(_), "copy", []) => (Method::ListCopy, vec![], object.ty),
            (Type::List(_), "insert", [index, value]) => {
                let index = self.index(cx, index)?;
                let mut value = self.expr(cx, value)?;
                self.item_value(cx, &mut object, &mut value)?;
                (Method::ListInsert, vec![index, value], Type::None)
            }
            (Type::List(_), "remove" | "index" | "count", [value]) => {
                let mut value = self.expr(cx, value)?;
                self.item_value(cx, &mut object, &mut value)?;
                match name {
                    "remove" => (Method::ListRemove, vec![value], Type::None),
                    "index" => (Method::ListIndex, vec![value], Type::Int),
                    _ => (Method::ListCount, vec![value], Type::Int),
                }
            }
            (Type::List(_), "extend", [items]) => {
                let mut items = self.sequence(cx, items)?;
                self.extend(cx, &mut object, &mut items, pos)?;
                (Method::ListExtend, vec![items], Type::None)
            }
            (Type::Dict(..), "get", [key]) if object.ty.item().is_nullable() => {
                let key = self.key(cx, &mut object, key)?;
                let ty = object.ty.item();
                (Method::DictGet, vec![key, Expr { kind: ExprKind::None, ty, pos }], ty)
            }
            (Type::Dict(..), "get", [_]) if self.strict => {
                return err(pos, "get() needs a default here, as in d.get(key, 0), because a value keeps one type");
            }
            (Type::Dict(..), "get", [key]) => {
                self.key(cx, &mut object, key)?;
                return Ok(Expr { kind: ExprKind::None, ty: Type::Unknown, pos });
            }
            (Type::Dict(..), "get" | "pop" | "setdefault", [key, default]) => {
                let key = self.key(cx, &mut object, key)?;
                let mut default = self.expr(cx, default)?;
                self.item_value(cx, &mut object, &mut default)?;
                let method = match name {
                    "get" => Method::DictGet,
                    "pop" => Method::DictPopOr,
                    _ => Method::DictSetDefault,
                };
                let ty = object.ty.item();
                (method, vec![key, default], ty)
            }
            (Type::Dict(..), "pop", [key]) => {
                let key = self.key(cx, &mut object, key)?;
                self.known_items(&object)?;
                (Method::DictPop, vec![key], object.ty.item())
            }
            (Type::Dict(..), "update", [other]) => {
                let mut other = self.expr(cx, other)?;
                self.extend(cx, &mut object, &mut other, pos)?;
                (Method::DictUpdate, vec![other], Type::None)
            }
            (Type::Dict(..), "clear", []) => (Method::DictClear, vec![], Type::None),
            (Type::Dict(..), "copy", []) => (Method::DictCopy, vec![], object.ty),
            (Type::Dict(..), "keys" | "values", []) => {
                return err(pos, format!("{name}() can be used in a loop, or as in list(d.{name}())"));
            }
            (Type::Dict(..), "items", []) => return err(pos, "items() can only be used as in 'for k, v in d.items()'"),
            _ => {
                let count = args.len();
                return err(pos, format!("method '{name}' of {container} with {count} argument(s) is not supported yet"));
            }
        };
        Ok(Expr { kind: ExprKind::Method { method, object, args }, ty, pos })
    }

    // ---- Assigning to patterns ----

    /// Assigns a value of type `ty`. With a `scope`, names become the hidden
    /// variables of a comprehension.
    fn bind(&mut self, cx: &mut Context, target: &ast::Expr, ty: Type, scope: Option<&str>) -> Result<Pattern> {
        let pos = target.pos;
        Ok(match &target.kind {
            ast::ExprKind::Name(name) => {
                let name = format!("{name}{}", scope.unwrap_or(""));
                Pattern::Var(self.assign(cx, &name, ty, pos)?)
            }
            ast::ExprKind::Index { base, index } => {
                let (mut base, index) = self.subscript(cx, base, index)?;
                self.item_type(cx, &mut base, ty, pos)?;
                self.known_items(&base)?;
                Pattern::Item { base, index }
            }
            ast::ExprKind::Attribute { object, name } => {
                if let Some(variable) = self.class_variable(cx, object, name, true)? {
                    return Ok(Pattern::Var(self.assign(cx, &variable, ty, pos)?));
                }
                let (object, field) = self.attribute_target(cx, object, name, ty, pos)?;
                Pattern::Attribute { object, field: field.unwrap_or(Field { slot: 0, id: 0 }) }
            }
            ast::ExprKind::Tuple(targets) => {
                let star = targets.iter().position(|target| matches!(target.kind, ast::ExprKind::Starred(_)));
                let types = match (ty, star) {
                    (Type::Tuple(items), Some(star)) => {
                        let after = targets.len() - star - 1;
                        if items.len() < star + after {
                            let (got, least) = (items.len(), star + after);
                            return err(pos, format!("cannot unpack {got} values into at least {least} targets"));
                        }
                        let (first, last) = (&items[..star], &items[items.len() - after..]);
                        let rest = Type::tuple(items[star..items.len() - after].to_vec());
                        let Some(item) = rest.common_item() else {
                            return err(targets[star].pos, "the values for a target with a star must have the same type");
                        };
                        [first, &[item.list()], last].concat()
                    }
                    (Type::Tuple(items), None) if items.len() == targets.len() => items.to_vec(),
                    (Type::Tuple(items), None) => {
                        return err(pos, format!("cannot unpack {} values into {} targets", items.len(), targets.len()));
                    }
                    (Type::List(item), _) => {
                        let mut types = vec![*item; targets.len()];
                        if let Some(star) = star {
                            types[star] = ty;
                        }
                        types
                    }
                    (Type::Unknown, _) => vec![Type::Unknown; targets.len()],
                    _ => return err(pos, format!("cannot unpack {ty}")),
                };
                let bind = |(target, ty): (&ast::Expr, Type)| self.bind(cx, target, ty, scope);
                Pattern::Tuple(targets.iter().zip(types).map(bind).collect::<Result<_>>()?, pos)
            }
            ast::ExprKind::Starred(target) => Pattern::Starred(Box::new(self.bind(cx, target, ty, scope)?)),
            ast::ExprKind::Chain(targets) => {
                Pattern::Chain(targets.iter().map(|target| self.bind(cx, target, ty, scope)).collect::<Result<_>>()?)
            }
            _ => return err(pos, "can only assign to a name or an item"),
        })
    }

    /// What the variables of a pattern say about the type of its value, of
    /// which `source` is known.
    fn pattern_type(&mut self, cx: &Context, pattern: &Pattern, source: Type) -> Type {
        match (pattern, source) {
            (Pattern::Var(var), _) => self.variable(cx, *var).ty,
            (Pattern::Item { base, .. }, _) => base.ty.item(),
            (Pattern::Attribute { field, .. }, _) => self.fields.get(field.id).map_or(Type::Unknown, |field| field.ty),
            (Pattern::Starred(pattern), _) => self.pattern_type(cx, pattern, source),
            (Pattern::Chain(patterns), _) => {
                let merge = |ty: Type, part| ty.merge(self.pattern_type(cx, part, source)).unwrap_or(ty);
                patterns.iter().fold(source, merge)
            }
            (Pattern::Tuple(parts, _), Type::Tuple(items)) if parts.iter().any(Pattern::is_starred) => {
                let star = parts.iter().position(Pattern::is_starred).expect("checked");
                let after = parts.len() - star - 1;
                let mut types = items.to_vec();
                for (i, part) in parts.iter().enumerate() {
                    if i == star {
                        let rest = star..items.len() - after;
                        let item = Type::tuple(items[rest.clone()].to_vec()).common_item().unwrap_or_default();
                        let item = self.pattern_type(cx, part, item.list()).item();
                        types[rest].fill(item);
                    } else {
                        let at = if i < star { i } else { items.len() + i - parts.len() };
                        types[at] = self.pattern_type(cx, part, items[at]);
                    }
                }
                Type::tuple(types)
            }
            (Pattern::Tuple(parts, _), Type::Tuple(items)) => {
                Type::tuple(parts.iter().zip(items).map(|(p, ty)| self.pattern_type(cx, p, *ty)).collect())
            }
            (Pattern::Tuple(parts, _), Type::List(item)) => {
                let merge = |ty: Type, part: &Pattern| {
                    let known = if part.is_starred() {
                        self.pattern_type(cx, part, source).item()
                    } else {
                        self.pattern_type(cx, part, *item)
                    };
                    ty.merge(known).unwrap_or(ty)
                };
                parts.iter().fold(*item, merge).list()
            }
            _ => Type::Unknown,
        }
    }

    // ---- Iteration ----

    /// Types what a loop goes through, and says what it yields each time.
    fn iterable(&mut self, cx: &mut Context, iterable: &ast::Expr) -> Result<(Iterable, Type)> {
        let pos = iterable.pos;
        let mut parts = (true, false);
        let mut object = match &iterable.kind {
            ast::ExprKind::Call { .. } if self.is_builtin_call(iterable, "range") => {
                return Ok((Iterable::Range(Box::new(self.range(cx, iterable)?)), Type::Int));
            }
            ast::ExprKind::Call { args, .. } if self.is_builtin_call(iterable, "reversed") => match &args[..] {
                [inner] if self.is_builtin_call(inner, "range") => {
                    let range = Range { reversed: true, ..self.range(cx, inner)? };
                    return Ok((Iterable::Range(Box::new(range)), Type::Int));
                }
                _ => self.sequence(cx, iterable)?,
            },
            ast::ExprKind::Call { args, keywords, .. } if self.is_builtin_call(iterable, "enumerate") => {
                let (inner, start) = match (&args[..], &keywords[..]) {
                    ([inner], []) => (inner, None),
                    ([inner, start], []) => (inner, Some(start)),
                    ([inner], [(name, start)]) if name == "start" => (inner, Some(start)),
                    _ => return err(pos, "enumerate() takes something iterable and an optional start"),
                };
                let (inner, ty) = self.iterable(cx, inner)?;
                let start = match start {
                    Some(start) => self.index(cx, start)?,
                    None => Expr { kind: ExprKind::Int(0), ty: Type::Int, pos },
                };
                return Ok((Iterable::Enumerate { inner: Box::new(inner), start }, Type::tuple(vec![Type::Int, ty])));
            }
            ast::ExprKind::Call { args, keywords, .. } if self.is_builtin_call(iterable, "zip") => {
                if args.is_empty() || !keywords.is_empty() {
                    return err(pos, "zip() needs arguments, and options are not supported yet");
                }
                let all = args.iter().map(|a| self.iterable(cx, a)).collect::<Result<Vec<_>>>()?;
                let (inner, types) = all.into_iter().unzip();
                return Ok((Iterable::Zip(inner), Type::tuple(types)));
            }
            ast::ExprKind::Call { function, args, keywords }
                if self.is_builtin_call(iterable, "map") || self.is_builtin_call(iterable, "filter") =>
            {
                if !keywords.is_empty() {
                    return err(pos, format!("{function}() takes no keyword arguments"));
                }
                return self.mapped(cx, args, function == "filter", pos);
            }
            ast::ExprKind::MethodCall { object, method, args, keywords }
                if ["keys", "values", "items"].contains(&method.as_str()) && args.is_empty() && keywords.is_empty() =>
            {
                parts = (method != "values", method != "keys");
                let object = self.expr(cx, object)?;
                if !matches!(object.ty, Type::Dict(..) | Type::Unknown) {
                    return err(pos, format!("{} has no method '{method}'", object.ty));
                }
                object
            }
            _ => self.list_or(cx, iterable)?,
        };
        self.soften(&mut object);
        if let Type::Tuple(_) = object.ty {
            object = self.tuple_to_list(object)?;
        }
        Ok(match object.ty {
            Type::Unknown | Type::List(_) | Type::Str => {
                let ty = object.ty.item();
                (Iterable::Sequence(object), ty)
            }
            Type::Dict(key, value) => {
                let (keys, values) = parts;
                let ty = match parts {
                    (true, true) => Type::tuple(vec![*key, *value]),
                    (true, _) => *key,
                    _ => *value,
                };
                (Iterable::Dict { dict: object, keys, values }, ty)
            }
            ty => return err(pos, format!("cannot iterate over {ty}")),
        })
    }

    /// Types an expression of which only the items matter, so that a tuple
    /// written in place can be a list.
    fn list_or(&mut self, cx: &mut Context, expr: &ast::Expr) -> Result<Expr> {
        match &expr.kind {
            ast::ExprKind::Tuple(items) => {
                self.expr(cx, &ast::Expr { kind: ast::ExprKind::List(items.clone()), pos: expr.pos })
            }
            _ => self.expr(cx, expr),
        }
    }

    fn tuple_to_list(&self, tuple: Expr) -> Result<Expr> {
        let pos = tuple.pos;
        if self.settled && tuple.ty == Type::tuple(Vec::new()) {
            // Nothing says what the items would be, and there are none.
            return Ok(Expr { kind: ExprKind::List(Vec::new()), ty: Type::Int.list(), pos });
        }
        let Some(item) = tuple.ty.common_item() else {
            return err(pos, format!("the items of {} have different types; unpack it instead", tuple.ty));
        };
        let kind = ExprKind::Method { method: Method::TupleToList, object: Box::new(tuple), args: Vec::new() };
        Ok(Expr { kind, ty: item.list(), pos })
    }

    /// Passes on what the loop variables say about what is yielded.
    fn refine_iterable(&mut self, cx: &Context, iterable: &mut Iterable, ty: Type) -> Result<()> {
        match iterable {
            Iterable::Range(_) => {}
            Iterable::Sequence(sequence) => {
                self.refine_item(cx, sequence, ty);
                self.known_items(sequence)?;
            }
            Iterable::Dict { dict, keys, values } => {
                let dict_type = match (*keys, *values, ty) {
                    (true, true, Type::Tuple(&[key, value])) => Type::dict(key, value),
                    (true, true, _) => Type::Unknown,
                    (true, _, key) => Type::dict(key, Type::Unknown),
                    (_, _, value) => Type::dict(Type::Unknown, value),
                };
                self.refine(cx, dict, dict_type);
                self.known_items(dict)?;
            }
            Iterable::Enumerate { inner, .. } => {
                let ty = if let Type::Tuple(&[_, ty]) = ty { ty } else { Type::Unknown };
                self.refine_iterable(cx, inner, ty)?;
            }
            Iterable::Zip(all) => {
                for (i, inner) in all.iter_mut().enumerate() {
                    let ty = if let Type::Tuple(types) = ty { types[i] } else { Type::Unknown };
                    self.refine_iterable(cx, inner, ty)?;
                }
            }
            Iterable::Map { inner, filter: true, .. } => self.refine_iterable(cx, inner, ty)?,
            Iterable::Map { call, .. } => self.refine(cx, call, ty),
        }
        Ok(())
    }

    /// Assigns what a loop yields to its target.
    fn bind_loop(
        &mut self,
        cx: &mut Context,
        target: &ast::Expr,
        iterable: &mut Iterable,
        ty: Type,
        scope: Option<&str>,
    ) -> Result<Pattern> {
        let pattern = self.bind(cx, target, ty, scope)?;
        let ty = self.pattern_type(cx, &pattern, ty);
        self.refine_iterable(cx, iterable, ty)?;
        Ok(pattern)
    }

    fn is_builtin_call(&self, expr: &ast::Expr, name: &str) -> bool {
        matches!(&expr.kind, ast::ExprKind::Call { function, .. } if function == name)
            && !self.functions.contains_key(name)
    }

    /// Types an argument that may be anything iterable, as a list.
    fn sequence(&mut self, cx: &mut Context, expr: &ast::Expr) -> Result<Expr> {
        let pos = expr.pos;
        let is_items = matches!(&expr.kind, ast::ExprKind::MethodCall { method, args, .. }
            if method == "items" && args.is_empty());
        if is_items || ["range", "enumerate", "zip", "map", "filter"].iter().any(|name| self.is_builtin_call(expr, name)) {
            // The same as [i for i in ...].
            let name = || ast::Expr { kind: ast::ExprKind::Name("i".into()), pos };
            let clause = ast::Clause { target: name(), iterable: expr.clone(), conditions: Vec::new() };
            return self.comprehension(cx, &name(), None, &[clause], pos);
        }
        if let (ast::ExprKind::Call { args, keywords, .. }, true) = (&expr.kind, self.is_builtin_call(expr, "reversed")) {
            let ([inner], []) = (&args[..], &keywords[..]) else {
                return err(pos, format!("reversed() takes exactly one argument, got {}", args.len() + keywords.len()));
            };
            if ["reversed", "enumerate", "zip", "map", "filter"].iter().any(|name| self.is_builtin_call(inner, name)) {
                return err(inner.pos, "reversed() needs something with a length, such as a list");
            }
            let object = self.sequence(cx, inner)?;
            if object.ty == Type::Unknown {
                return Ok(object);
            }
            let ty = object.ty;
            let kind = ExprKind::Method { method: Method::ListReversed, object: Box::new(object), args: Vec::new() };
            return Ok(Expr { kind, ty, pos });
        }
        let mut method = Method::DictKeys;
        let object = match &expr.kind {
            ast::ExprKind::MethodCall { object, method: name, args, keywords }
                if (name == "keys" || name == "values") && args.is_empty() && keywords.is_empty() =>
            {
                if name == "values" {
                    method = Method::DictValues;
                }
                let object = self.expr(cx, object)?;
                if !matches!(object.ty, Type::Dict(..) | Type::Unknown) {
                    return err(pos, format!("{} has no method '{name}'", object.ty));
                }
                object
            }
            _ => self.list_or(cx, expr)?,
        };
        let ty = match object.ty {
            Type::List(_) | Type::Unknown => return Ok(object),
            Type::Tuple(_) => return self.tuple_to_list(object),
            Type::Dict(key, _) if method == Method::DictKeys => key.list(),
            Type::Dict(_, value) => value.list(),
            Type::Str => {
                method = Method::StrChars;
                Type::Str.list()
            }
            ty => return err(pos, format!("cannot iterate over {ty}")),
        };
        Ok(Expr { kind: ExprKind::Method { method, object: Box::new(object), args: Vec::new() }, ty, pos })
    }

    /// The loop variables of a comprehension are its own. They become local
    /// variables whose names no program can contain.
    fn comprehension(
        &mut self,
        cx: &mut Context,
        element: &ast::Expr,
        value: Option<&ast::Expr>,
        clauses: &[ast::Clause],
        pos: Pos,
    ) -> Result<Expr> {
        let (outer, flow) = (cx.scopes.len(), cx.flow.clone());
        let mut typed = Vec::new();
        for (i, clause) in clauses.iter().enumerate() {
            let (mut iterable, ty) = self.iterable(cx, &clause.iterable)?;
            let scope = scopes::clause_scope(pos, i);
            let pattern = self.bind_loop(cx, &clause.target, &mut iterable, ty, Some(&scope))?;
            let mut names = HashSet::new();
            target_names(&clause.target, &mut names);
            cx.scopes.extend(names.into_iter().map(|name| (name.clone(), format!("{name}{scope}"))));
            let conditions = clause.conditions.iter().map(|c| self.condition(cx, c)).collect::<Result<_>>()?;
            typed.push(Clause { pattern, iterable, conditions });
        }
        let element = Box::new(self.expr(cx, element)?);
        let value = value.map(|v| self.expr(cx, v)).transpose()?.map(Box::new);
        cx.scopes.truncate(outer);
        cx.flow = flow;
        let ty = match &value {
            Some(value) => Type::dict(element.ty, value.ty),
            None => element.ty.list(),
        };
        let mut result = Expr { kind: ExprKind::None, ty, pos };
        if value.is_some() {
            self.key_type(cx, &mut result, element.ty, element.pos)?;
        }
        result.kind = ExprKind::Comprehension { element, value, clauses: typed };
        Ok(result)
    }

    /// `tuple(...)`. The length must be known, because it is part of the type.
    fn tuple_from(&mut self, cx: &mut Context, args: &[ast::Expr], pos: Pos) -> Result<Expr> {
        let items = match args {
            [] => Vec::new(),
            [ast::Expr { kind: ast::ExprKind::List(items) | ast::ExprKind::Tuple(items), .. }] => items.clone(),
            [arg] => {
                let mut arg = self.expr(cx, arg)?;
                self.soften(&mut arg);
                if matches!(arg.ty, Type::Tuple(_) | Type::Unknown) {
                    return Ok(arg);
                }
                return err(pos, format!("tuple() of {} is not supported, because the number of items must be known", arg.ty));
            }
            _ => return err(pos, format!("tuple() takes at most one argument, got {}", args.len())),
        };
        self.expr(cx, &ast::Expr { kind: ast::ExprKind::Tuple(items), pos })
    }

    /// `dict(...)` of a dict, or of something that yields pairs.
    fn dict_from(&mut self, cx: &mut Context, arg: &ast::Expr, pos: Pos) -> Result<Expr> {
        if let ast::ExprKind::Name(_) = arg.kind {
            let object = Box::new(self.expr(cx, arg)?);
            if let ty @ Type::Dict(..) = object.ty {
                return Ok(Expr { kind: ExprKind::Method { method: Method::DictCopy, object, args: Vec::new() }, ty, pos });
            }
        }
        // The same as {k: v for k, v in ...}.
        let name = |name: &str| ast::Expr { kind: ast::ExprKind::Name(name.into()), pos };
        let target = ast::Expr { kind: ast::ExprKind::Tuple(vec![name("k"), name("v")]), pos };
        let clause = ast::Clause { target, iterable: arg.clone(), conditions: Vec::new() };
        self.comprehension(cx, &name("k"), Some(&name("v")), &[clause], pos)
    }

    // ---- Formatting ----

    /// Types the parts of an f-string as one string.
    fn fstring(&mut self, cx: &mut Context, parts: &[ast::FStringPart], pos: Pos) -> Result<Expr> {
        let mut typed = Vec::new();
        for part in parts {
            let (value, conversion, spec) = match part {
                ast::FStringPart::Text(text) => {
                    typed.push(Expr { kind: ExprKind::Str(text.clone()), ty: Type::Str, pos });
                    continue;
                }
                ast::FStringPart::Value { value, conversion, spec } => (value, conversion, spec),
            };
            let mut value = self.expr(cx, value)?;
            let to_string = |builtin, value: Expr| {
                let pos = value.pos;
                Expr { kind: ExprKind::Builtin { builtin, arg: Box::new(value) }, ty: Type::Str, pos }
            };
            match conversion {
                None => {}
                Some('r') => value = to_string(Builtin::Repr, value),
                Some('s') => value = to_string(Builtin::Str, value),
                Some(_) => return err(value.pos, "the conversion '!a' is not supported yet"),
            }
            typed.push(if spec.is_empty() {
                to_string(Builtin::Str, value)
            } else {
                let spec = self.fstring(cx, spec, pos)?;
                format_value(value, spec)?
            });
        }
        Ok(Expr { kind: ExprKind::Concat(typed), ty: Type::Str, pos })
    }

    /// Builtins whose argument can be anything iterable.
    fn sequence_builtin(
        &mut self,
        cx: &mut Context,
        name: &str,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Expr> {
        let key = if matches!(name, "sorted" | "min" | "max") { key_option(keywords) } else { None };
        if name != "sorted" && keywords.iter().any(|(option, _)| option != "key" || !matches!(name, "min" | "max")) {
            return err(pos, format!("options of {name}() are not supported yet"));
        }
        if let ("min" | "max", [_, _, ..], Some(key)) = (name, args, key) {
            let list = self.expr(cx, &ast::Expr { kind: ast::ExprKind::List(args.to_vec()), pos })?;
            let max = Expr { kind: ExprKind::Bool(name == "max"), ty: Type::Bool, pos };
            return self.by_key(cx, list, key, max, Method::ListExtremeBy, pos);
        }
        if let ("min" | "max", [_, _, ..]) = (name, args) {
            let args = args.iter().map(|a| self.expr(cx, a)).collect::<Result<Vec<_>>>()?;
            let mut ty = Type::Unknown;
            for arg in &args {
                ty = match ty.merge(arg.ty) {
                    Some(ty) if ty.is_ordered() => ty,
                    _ => return err(arg.pos, format!("{name}() needs values of one ordered type, found {}", arg.ty)),
                };
            }
            let mut args = args;
            if args.iter().any(|a| a.ty == Type::Unknown) {
                ty = Type::Unknown;
            }
            for arg in &mut args {
                self.refine(cx, arg, ty);
            }
            return Ok(Expr { kind: ExprKind::Extreme { args, max: name == "max" }, ty, pos });
        }
        let arg = match (name, args) {
            ("list", []) => return Ok(Expr { kind: ExprKind::List(Vec::new()), ty: Type::Unknown.list(), pos }),
            ("dict", []) => {
                let ty = Type::dict(Type::Unknown, Type::Unknown);
                return Ok(Expr { kind: ExprKind::Dict(Vec::new()), ty, pos });
            }
            ("dict", [arg]) => return self.dict_from(cx, arg, pos),
            ("tuple", _) => return self.tuple_from(cx, args, pos),
            ("reversed", _) => return err(pos, "reversed() can be used in a loop, or as in list(reversed(...))"),
            (_, [arg]) => self.sequence(cx, arg)?,
            _ => return err(pos, format!("{name}() with {} argument(s) is not supported yet", args.len())),
        };
        if arg.ty == Type::Unknown {
            return Ok(arg);
        }
        let item = arg.ty.item();
        if let Some(key) = key {
            let (method, option) = match name {
                "sorted" => (Method::ListSortedBy, self.reverse(cx, keywords, pos)?),
                _ => (Method::ListExtremeBy, Expr { kind: ExprKind::Bool(name == "max"), ty: Type::Bool, pos }),
            };
            return self.by_key(cx, arg, key, option, method, pos);
        }
        let (method, args, ty) = match name {
            // These are new lists, which need no copy.
            "list" if matches!(arg.kind, ExprKind::Comprehension { .. } | ExprKind::Method {
                method: Method::TupleToList | Method::DictKeys | Method::DictValues | Method::StrChars
                    | Method::ListReversed | Method::ListSorted | Method::StrSplit | Method::StrSplitOn, .. }) => return Ok(arg),
            "any" => (Method::ListAny, vec![], Type::Bool),
            "all" => (Method::ListAll, vec![], Type::Bool),
            "list" => (Method::ListCopy, vec![], arg.ty),
            "sorted" => {
                self.orderable(&arg, pos)?;
                (Method::ListSorted, vec![self.reverse(cx, keywords, pos)?], arg.ty)
            }
            "sum" => match item {
                Type::Int | Type::Bool | Type::Unknown => (Method::ListSumInt, vec![], Type::Int),
                Type::Float => (Method::ListSumFloat, vec![], Type::Float),
                _ => return err(pos, format!("cannot add up {item} items")),
            },
            _ => {
                self.orderable(&arg, pos)?;
                self.known_items(&arg)?;
                let max = Expr { kind: ExprKind::Bool(name == "max"), ty: Type::Bool, pos };
                (Method::ListExtreme, vec![max], item)
            }
        };
        Ok(Expr { kind: ExprKind::Method { method, object: Box::new(arg), args }, ty, pos })
    }

    // ---- Expressions ----

    /// Types an expression of which only the truth value matters. Unlike in a
    /// value context, `and` and `or` may then mix operand types.
    fn condition(&mut self, cx: &mut Context, expr: &ast::Expr) -> Result<Expr> {
        let kind = match &expr.kind {
            ast::ExprKind::Unary { op: UnaryOp::Not, operand } => {
                ExprKind::Not(Box::new(self.condition(cx, operand)?))
            }
            ast::ExprKind::Logical { left, op, right } => {
                let left = Box::new(self.condition(cx, left)?);
                match calls::known(&left) {
                    Some(result) if result == (*op == LogicalOp::Or) => return Ok(*left),
                    Some(_) => return self.condition(cx, right),
                    None => {}
                }
                let before = cx.flow.clone();
                let right = Box::new(self.condition(cx, right)?);
                cx.flow = join(before, cx.flow.take());
                match op {
                    LogicalOp::And => ExprKind::And(left, right),
                    LogicalOp::Or => ExprKind::Or(left, right),
                }
            }
            ast::ExprKind::Integer(n) => ExprKind::Bool(*n != 0),
            _ => {
                let value = self.expr(cx, expr)?;
                if value.ty == Type::Bool {
                    return Ok(value);
                }
                ExprKind::Truthy(Box::new(value))
            }
        };
        Ok(Expr { kind, ty: Type::Bool, pos: expr.pos })
    }

    fn expr(&mut self, cx: &mut Context, expr: &ast::Expr) -> Result<Expr> {
        let pos = expr.pos;
        let (kind, ty) = match &expr.kind {
            ast::ExprKind::Integer(n) => (ExprKind::Int(*n), Type::Int),
            ast::ExprKind::Float(n) => (ExprKind::Float(*n), Type::Float),
            ast::ExprKind::Bool(b) => (ExprKind::Bool(*b), Type::Bool),
            ast::ExprKind::Str(s) => (ExprKind::Str(s.clone()), Type::Str),
            ast::ExprKind::None => (ExprKind::None, Type::None),
            ast::ExprKind::Name(name) => return self.load(cx, name, pos),
            ast::ExprKind::Unary { op: UnaryOp::Not, .. } => return self.condition(cx, expr),
            ast::ExprKind::Unary { op, operand } => {
                let mut value = self.expr(cx, operand)?;
                self.soften(&mut value);
                if let (UnaryOp::Neg | UnaryOp::Invert, Type::Class(_)) = (op, value.ty) {
                    let name = if *op == UnaryOp::Neg { "__neg__" } else { "__invert__" };
                    return self.invoke(cx, value, name, Given::plain(Vec::new()), 0, pos);
                }
                if *op == UnaryOp::Invert {
                    // ~x is x ^ -1.
                    let ones = Expr { kind: ExprKind::Int(-1), ty: Type::Int, pos };
                    if !matches!(value.ty, Type::Int | Type::Bool | Type::Unknown) {
                        return err(pos, format!("bad operand type for unary operator: {}", value.ty));
                    }
                    return self.binary(cx, value, BinaryOp::BitXor, ones, pos);
                }
                let ty = match value.ty {
                    Type::Int | Type::Bool => Type::Int,
                    Type::Float | Type::Unknown => value.ty,
                    other => return err(pos, format!("bad operand type for unary operator: {other}")),
                };
                match (op, value.kind) {
                    (UnaryOp::Neg, ExprKind::Int(n)) if n != i64::MIN => (ExprKind::Int(-n), ty),
                    (UnaryOp::Neg, ExprKind::Float(n)) => (ExprKind::Float(-n), ty),
                    (UnaryOp::Neg, kind) => (ExprKind::Neg(Box::new(Expr { kind, ..value })), ty),
                    // Unary plus only turns a bool into an int.
                    (_, kind) if value.ty == Type::Bool => {
                        let arg = Box::new(Expr { kind, ..value });
                        (ExprKind::Builtin { builtin: Builtin::Int, arg }, ty)
                    }
                    (_, kind) => (kind, ty),
                }
            }
            ast::ExprKind::Binary { left, op, right } => {
                let left = self.expr(cx, left)?;
                let right = self.expr(cx, right)?;
                return self.binary(cx, left, *op, right, pos);
            }
            ast::ExprKind::List(items) => {
                let mut typed = Vec::new();
                let mut ty = Type::Unknown;
                for item in items {
                    let item = self.expr(cx, item)?;
                    let Some(merged) = ty.merge(item.ty) else {
                        return err(item.pos, format!("all items of a list must have the same type, found {ty} and {}", item.ty));
                    };
                    ty = merged;
                    typed.push(item);
                }
                for item in &mut typed {
                    self.refine(cx, item, ty);
                }
                (ExprKind::List(typed), ty.list())
            }
            ast::ExprKind::Index { base, index } => {
                let base = self.expr(cx, base)?;
                if matches!(base.ty, Type::Tuple(_)) {
                    return self.tuple_item(cx, base, index, pos);
                }
                if let Type::Class(_) = base.ty {
                    let index = self.expr(cx, index)?;
                    return self.invoke(cx, base, "__getitem__", Given::plain(vec![index]), 0, pos);
                }
                let (base, index) = self.subscript_of(cx, base, index)?;
                self.known_items(&base)?;
                let ty = base.ty.item();
                (ExprKind::Index { base: Box::new(base), index: Box::new(index) }, ty)
            }
            ast::ExprKind::Slice { base, lower, upper, step } => {
                let mut base = Box::new(self.expr(cx, base)?);
                self.soften(&mut base);
                let mut bound = |bound: &Option<Box<ast::Expr>>| {
                    bound.as_ref().map(|b| self.index(cx, b)).transpose().map(|b| b.map(Box::new))
                };
                let (lower, upper, step) = (bound(lower)?, bound(upper)?, bound(step)?);
                if let Type::Tuple(types) = base.ty {
                    let indexes = tuple_slice(types.len(), &lower, &upper, &step, pos)?;
                    let ty = Type::tuple(indexes.iter().map(|index| types[*index]).collect());
                    return Ok(Expr { kind: ExprKind::TupleSlice { base, indexes }, ty, pos });
                }
                if !matches!(base.ty, Type::List(_) | Type::Str | Type::Unknown) {
                    return err(pos, format!("cannot slice {}", base.ty));
                }
                let ty = base.ty;
                (ExprKind::Slice { base, lower, upper, step }, ty)
            }
            ast::ExprKind::Named { name, value } => {
                let mut value = self.expr(cx, value)?;
                let outer = cx.instance != 0 && self.functions[&self.instances[cx.instance].name].nonlocals.contains(name);
                if (cx.scoped(name) != name && !outer) || self.resolve(cx, name).is_none() {
                    return err(pos, format!("':=' cannot assign to '{name}' here"));
                }
                let var = self.assign_value(cx, name, &mut value, pos)?;
                let ty = value.ty;
                (ExprKind::Keep { var, value: Box::new(value) }, ty)
            }
            ast::ExprKind::Chain(_) => unreachable!("only a target"),
            ast::ExprKind::Tuple(items) => {
                if items.len() > MAX_TUPLE {
                    return err(pos, format!("tuples can have at most {MAX_TUPLE} items"));
                }
                let items = items.iter().map(|i| self.expr(cx, i)).collect::<Result<Vec<_>>>()?;
                let ty = Type::tuple(items.iter().map(|i| i.ty).collect());
                (ExprKind::Tuple(items), ty)
            }
            ast::ExprKind::FString(parts) => return self.fstring(cx, parts, pos),
            ast::ExprKind::Dict(items) => {
                let mut dict = Expr { kind: ExprKind::None, ty: Type::dict(Type::Unknown, Type::Unknown), pos };
                let mut typed = Vec::new();
                for (key, value) in items {
                    let key = self.key(cx, &mut dict, key)?;
                    let value = self.expr(cx, value)?;
                    let Some(ty) = dict.ty.merge(Type::dict(Type::Unknown, value.ty)) else {
                        let known = dict.ty.item();
                        return err(value.pos, format!("all values of a dict must have the same type, found {known} and {}", value.ty));
                    };
                    dict.ty = ty;
                    typed.push((key, value));
                }
                for (_, value) in &mut typed {
                    self.refine(cx, value, dict.ty.item());
                }
                (ExprKind::Dict(typed), dict.ty)
            }
            ast::ExprKind::Comprehension { element, value, clauses } => {
                if self.is_empty_tuple(cx, &clauses[0].iterable)? {
                    let (kind, ty) = match value {
                        Some(_) => (ExprKind::Dict(Vec::new()), Type::dict(Type::Unknown, Type::Unknown)),
                        None => (ExprKind::List(Vec::new()), Type::Unknown.list()),
                    };
                    return Ok(Expr { kind, ty, pos });
                }
                return self.comprehension(cx, element, value.as_deref(), clauses, pos);
            }
            ast::ExprKind::MethodCall { object, method, args, keywords } => {
                return self.method(cx, object, method, args, keywords, pos);
            }
            ast::ExprKind::Starred(_) => {
                return err(pos, "'*' only works on the left of '=', and in calls of print() and of functions, methods and classes in this file");
            }
            ast::ExprKind::Attribute { object, name } => {
                if let Some(method) = self.class_method(cx, object, name, pos) {
                    return Ok(method);
                }
                if let Some(variable) = self.class_variable(cx, object, name, false)? {
                    return self.load(cx, &variable, pos);
                }
                if let Some(type_name) = self.type_name(cx, object, name, pos)? {
                    return Ok(type_name);
                }
                return self.attribute(cx, object, name, pos);
            }
            ast::ExprKind::Is { left, right, negated } => {
                let (left, right) = (Box::new(self.expr(cx, left)?), Box::new(self.expr(cx, right)?));
                let has_identity = |ty: Type| ty.is_nullable() || matches!(ty, Type::List(_) | Type::Dict(..) | Type::Unknown);
                let none = left.ty == Type::None || right.ty == Type::None;
                if !none && !(has_identity(left.ty) && has_identity(right.ty)) {
                    return err(pos, format!("use == to compare {} with {}", left.ty, right.ty));
                }
                (ExprKind::Is { left, right, negated: *negated }, Type::Bool)
            }
            ast::ExprKind::Contains { item, container, negated } => {
                let mut item = Box::new(self.expr(cx, item)?);
                let is_view = matches!(&container.kind, ast::ExprKind::MethodCall { method, .. }
                    if method == "keys" || method == "values");
                let container = if is_view { self.sequence(cx, container)? } else { self.list_or(cx, container)? };
                let is_tuple = matches!(container.ty, Type::Tuple(_));
                let container = if is_tuple { self.tuple_to_list(container)? } else { container };
                let mut container = Box::new(container);
                self.soften(&mut container);
                if let Type::Class(_) = container.ty {
                    let result = self.invoke(cx, *container, "__contains__", Given::plain(vec![*item]), 1, pos)?;
                    let result = Box::new(result);
                    let truth = Expr { kind: ExprKind::Truthy(result), ty: Type::Bool, pos };
                    return Ok(if *negated {
                        Expr { kind: ExprKind::Not(Box::new(truth)), ty: Type::Bool, pos }
                    } else {
                        truth
                    });
                }
                match (item.ty, container.ty) {
                    (_, Type::Unknown) | (Type::Str | Type::Unknown, Type::Str) => {}
                    (_, Type::List(_)) if item.ty.merge(container.ty.item()).is_some() => {
                        self.item_value(cx, &mut container, &mut item)?;
                    }
                    (key, Type::Dict(..)) => self.key_type(cx, &mut container, key, item.pos)?,
                    (a, b) => return err(pos, format!("cannot look for {a} in {b}")),
                }
                (ExprKind::Contains { item, container, negated: *negated }, Type::Bool)
            }
            ast::ExprKind::Compare { first, rest } => {
                let first = Box::new(self.expr(cx, first)?);
                let mut left = first.ty;
                let mut typed = Vec::new();
                let mut certain = None;
                for (op, right) in rest {
                    let mut right = self.expr(cx, right)?;
                    // The first two operands are always evaluated.
                    certain.get_or_insert_with(|| cx.flow.clone());
                    let equality = matches!(op, ast::CompareOp::Eq | ast::CompareOp::Ne);
                    let none = left == Type::None || right.ty == Type::None;
                    if none && (equality || !self.strict) {
                        left = right.ty;
                        typed.push((*op, right));
                        continue;
                    }
                    if let (Type::Class(a), Type::Class(b)) = (left, right.ty) {
                        self.comparable(a, *op, b, right.pos)?;
                        left = right.ty;
                        typed.push((*op, right));
                        continue;
                    }
                    if matches!(left, Type::List(_) | Type::Dict(..) | Type::Tuple(_)) && right.ty != Type::Unknown {
                        let merged = left.merge(right.ty);
                        if let Some(ty) = merged.filter(|ty| equality || ty.is_ordered()) {
                            // An always empty list on the left has no items to
                            // compare, so only the right side is completed.
                            self.refine(cx, &mut right, ty);
                            left = ty;
                            typed.push((*op, right));
                            continue;
                        }
                    }
                    let comparable = left == Type::Unknown
                        || right.ty == Type::Unknown
                        || (equality && matches!((left, right.ty), (Type::Function(_), Type::Function(_))))
                        || (left.is_numeric() && right.ty.is_numeric())
                        || (left, right.ty) == (Type::Str, Type::Str);
                    if !comparable {
                        return err(right.pos, format!("cannot compare {left} with {}", right.ty));
                    }
                    left = right.ty;
                    typed.push((*op, right));
                }
                cx.flow = certain.unwrap_or_default();
                (ExprKind::Compare { first, rest: typed }, Type::Bool)
            }
            ast::ExprKind::Logical { left, op, right } => {
                let mut left = Box::new(self.expr(cx, left)?);
                if left.ty == Type::None && calls::is_loaded(&left) {
                    return if *op == LogicalOp::Or { self.expr(cx, right) } else { Ok(*left) };
                }
                let before = cx.flow.clone();
                let mut right = Box::new(self.expr(cx, right)?);
                cx.flow = join(before, cx.flow.take());
                let ty = self.same_type(cx, &mut left, &mut right, pos)?;
                match op {
                    LogicalOp::And => (ExprKind::And(left, right), ty),
                    LogicalOp::Or => (ExprKind::Or(left, right), ty),
                }
            }
            ast::ExprKind::Conditional { condition, then_value, else_value } => {
                let condition = Box::new(self.condition(cx, condition)?);
                if let Some(result) = calls::known(&condition) {
                    return self.expr(cx, if result { then_value } else { else_value });
                }
                let before = cx.flow.clone();
                let mut then_value = Box::new(self.expr(cx, then_value)?);
                let after_then = std::mem::replace(&mut cx.flow, before);
                let mut else_value = Box::new(self.expr(cx, else_value)?);
                cx.flow = join(after_then, cx.flow.take());
                let ty = self.same_type(cx, &mut then_value, &mut else_value, pos)?;
                (ExprKind::Conditional { condition, then_value, else_value }, ty)
            }
            ast::ExprKind::Lambda(def) => return self.function_value(cx, &scopes::nested_key(&def.name, pos), pos),
            ast::ExprKind::CallValue { callee, args, keywords } => {
                let callee = self.expr(cx, callee)?;
                return self.call_with(cx, callee, args, keywords, pos);
            }
            ast::ExprKind::Call { function, args, keywords } => {
                return self.call(cx, function, args, keywords, pos);
            }
        };
        Ok(Expr { kind, ty, pos })
    }

    fn binary(&mut self, cx: &Context, mut left: Expr, op: BinaryOp, mut right: Expr, pos: Pos) -> Result<Expr> {
        if left.ty == Type::Str && op == BinaryOp::Mod {
            return Ok(percent(left, right, pos));
        }
        if matches!(left.ty, Type::Class(_)) || matches!(right.ty, Type::Class(_)) {
            return self.operator(cx, left, op, right, pos);
        }
        self.soften(&mut left);
        self.soften(&mut right);
        let ty = match (left.ty, op, right.ty) {
            (Type::List(_), BinaryOp::Add, Type::List(_)) if left.ty.merge(right.ty).is_some() => {
                self.same_type(cx, &mut left, &mut right, pos)?
            }
            (Type::List(_), BinaryOp::Mul, Type::Int | Type::Bool) => left.ty,
            (Type::Int | Type::Bool, BinaryOp::Mul, Type::List(_)) => right.ty,
            (Type::Unknown, ..) | (.., Type::Unknown) => Type::Unknown,
            (Type::Str, BinaryOp::Add, Type::Str) => Type::Str,
            (Type::Str, BinaryOp::Mul, Type::Int | Type::Bool) => Type::Str,
            (Type::Int | Type::Bool, BinaryOp::Mul, Type::Str) => Type::Str,
            (Type::Tuple(a), BinaryOp::Add, Type::Tuple(b)) => {
                if a.len() + b.len() > MAX_TUPLE {
                    return err(pos, format!("tuples can have at most {MAX_TUPLE} items"));
                }
                Type::tuple([a, b].concat())
            }
            (Type::Bool, BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor, Type::Bool) => Type::Bool,
            (l, BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor | BinaryOp::Shl | BinaryOp::Shr, r)
                if l.is_numeric() && r.is_numeric() =>
            {
                if l == Type::Float || r == Type::Float {
                    return err(pos, format!("unsupported operand types for {}: {l} and {r}", op.symbol()));
                }
                Type::Int
            }
            (l, op, r) if l.is_numeric() && r.is_numeric() => {
                let negative_power = op == BinaryOp::Pow && matches!(right.kind, ExprKind::Int(n) if n < 0);
                if l == Type::Float || r == Type::Float || op == BinaryOp::Div || negative_power {
                    Type::Float
                } else {
                    Type::Int
                }
            }
            (l, op, r) => {
                return err(pos, format!("unsupported operand types for {}: {l} and {r}", op.symbol()));
            }
        };
        Ok(Expr { kind: ExprKind::Binary { left: Box::new(left), op, right: Box::new(right) }, ty, pos })
    }

    fn call(
        &mut self,
        cx: &mut Context,
        name: &str,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Expr> {
        if cx.scoped(name) != name || self.is_local(cx, name) || self.module_names.contains(name) {
            let callee = self.load(cx, name, pos)?;
            return self.call_with(cx, callee, args, keywords, pos);
        }
        if cx.instance != 0 && self.functions[self.instances[cx.instance].name.as_str()].outer.contains_key(name) {
            let callee = self.load(cx, name, pos)?;
            return self.call_with(cx, callee, args, keywords, pos);
        }
        if let Some(class) = self.class_named(cx, name) {
            return self.construct(cx, class, args, keywords, pos);
        }
        if name == "isinstance" && !self.functions.contains_key(name) {
            return self.is_instance(cx, args, pos);
        }
        if !self.functions.contains_key(name) && SEQUENCE_BUILTINS.contains(&name) {
            return self.sequence_builtin(cx, name, args, keywords, pos);
        }
        if !self.functions.contains_key(name) {
            if name == "print" && args.iter().any(|arg| matches!(arg.kind, ast::ExprKind::Starred(_))) {
                return self.print_starred(cx, args, keywords, pos);
            }
            let typed = args.iter().map(|a| self.expr(cx, a)).collect::<Result<Vec<_>>>()?;
            return self.builtin(cx, name, args, typed, keywords, pos);
        }
        if cx.instance == 0 && !cx.defined.contains(name) {
            return err(pos, format!("'{name}' is called before it is defined"));
        }
        let unknown = |args| Ok(Expr { kind: ExprKind::Call { function: 0, args, passed: Vec::new() }, ty: Type::Unknown, pos });
        let Some(mut given) = self.given(cx, args, keywords)? else { return unknown(Vec::new()) };
        let mut passed = self.match_arguments(cx, name, &mut given, 0, pos)?;
        let types = self.passed_types(name, &passed, &given.values, pos)?;
        // Not enough may be known to choose a specialization in this round.
        let keywords = self.passed_keywords(name, &passed);
        let Some(function) = self.specialize_in(name, None, types, keywords, pos)? else { return unknown(given.values) };
        self.pass(cx, function, &mut passed, &mut given.values);
        let ty = self.instances[function].ret;
        if self.strict && ty == Type::Unknown {
            return err(pos, format!("cannot infer what '{name}' returns; does it always call itself?"));
        }
        Ok(Expr { kind: ExprKind::Call { function, args: given.values, passed }, ty, pos })
    }

    /// Finds or creates the instance of a function for some argument types.
    /// `None` if they are not known well enough yet.
    fn specialize(&mut self, name: &str, types: Vec<Type>, pos: Pos) -> Result<Option<usize>> {
        self.specialize_in(name, None, types, None, pos)
    }

    /// Like [`Self::specialize`]. A function that captures variables belongs to
    /// the instance `parent` of the function around it. `keywords` are the
    /// names in `**kwargs`, if they matter.
    fn specialize_in(
        &mut self,
        name: &str,
        parent: Option<usize>,
        types: Vec<Type>,
        keywords: Option<Vec<String>>,
        pos: Pos,
    ) -> Result<Option<usize>> {
        let def = self.functions[name].def;
        if types.len() != def.params.len() {
            let count = types.len();
            return err(pos, format!("'{}' must have exactly {count} parameter(s), because operators and builtins call it", label(name)));
        }
        if types.iter().any(|ty| ty.depth() > MAX_DEPTH) {
            // A function that calls itself with ever deeper types, such as
            // f([x]), would need an endless number of specializations.
            return err(pos, format!("the types passed to '{}' are nested too deeply", label(name)));
        }
        if types.iter().any(|ty| ty.has_unknown()) {
            if self.strict {
                return err(pos, format!("cannot infer the item type of a container passed to '{}'; {ANNOTATE}", label(name)));
            }
            return Ok(None);
        }
        // Types that only differ in object types, including None, share an
        // instance, whose parameters have the more general types.
        let fits_type = |(a, b): (&Type, &Type)| a.accepts(*b);
        let fits = |i: &Instance| {
            i.name == name && i.parent == parent && i.keywords == keywords && i.args.iter().zip(&types).all(fits_type)
        };
        let known = self.instances.iter().skip(1).position(fits).map(|i| i + 1);
        let known = if known.is_some() { known } else { self.shared_instance(name, parent, &types, pos)? };
        let function = known.unwrap_or_else(|| {
            let cells = &self.functions[name].cells;
            let param = |(param, ty): (&ast::Param, &Type)| Variable {
                name: param.name.clone(),
                ty: *ty,
                needs_flag: false,
                cell: cells.contains(&param.name),
            };
            let mut locals: Vec<Variable> = def.params.iter().zip(&types).map(param).collect();
            locals.extend(self.capture_variables(name));
            self.instances.push(Instance {
                name: name.to_string(),
                parent,
                keywords,
                locals,
                args: types.clone(),
                ..Instance::default()
            });
            self.changed = true;
            self.instances.len() - 1
        });
        let instance = &mut self.instances[function];
        for (i, ty) in types.into_iter().enumerate() {
            let merged = instance.locals[i].ty.merge(ty).expect("checked to be compatible");
            self.changed |= merged != instance.locals[i].ty;
            instance.locals[i].ty = merged;
            instance.args[i] = merged;
        }
        if !self.instances[function].visited {
            self.body(function, &def.body)?;
        }
        Ok(Some(function))
    }

    fn builtin(
        &mut self,
        cx: &mut Context,
        name: &str,
        args: &[ast::Expr],
        mut typed: Vec<Expr>,
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Expr> {
        if name == "print" {
            let (mut sep, mut end) = (None, None);
            for (keyword, value) in keywords {
                let value = self.expr(cx, value)?;
                if !matches!(value.ty, Type::Str | Type::Unknown) {
                    return err(value.pos, format!("'{keyword}' must be a string"));
                }
                match keyword.as_str() {
                    "sep" => sep = Some(Box::new(value)),
                    "end" => end = Some(Box::new(value)),
                    _ => return err(value.pos, format!("print() option '{keyword}' is not supported")),
                }
            }
            return Ok(Expr { kind: ExprKind::Print { args: typed, sep, end }, ty: Type::None, pos });
        }
        if !BUILTINS.contains(&name) {
            return err(pos, format!("function '{name}' is not defined"));
        }
        if name == "range" {
            return err(pos, "range() can only be used directly in a 'for' loop");
        }
        if name == "pow" && keywords.is_empty() && args.len() == 2 {
            let exponent = typed.pop().unwrap();
            return self.binary(cx, typed.pop().unwrap(), BinaryOp::Pow, exponent, pos);
        }
        let mut typed = match self.library_call(cx, name, typed, keywords, pos)? {
            Ok(call) => return Ok(call),
            Err(typed) => typed,
        };
        if let ("format", [_, _], true) = (name, args, keywords.is_empty()) {
            let spec = typed.pop().unwrap();
            if !matches!(spec.ty, Type::Str | Type::Unknown) {
                return err(spec.pos, "the format must be a string");
            }
            return format_value(typed.pop().unwrap(), spec);
        }
        if matches!(name, "enumerate" | "zip" | "map" | "filter") {
            return err(pos, format!("{name}() can be used in a loop, or as in list({name}(...))"));
        }
        if !keywords.is_empty() || args.len() != 1 {
            return err(pos, format!("{name}() takes exactly one argument here"));
        }
        if name == "bool" {
            return self.condition(cx, &args[0]);
        }
        let mut arg = Box::new(typed.pop().unwrap());
        if !matches!(name, "str" | "repr") {
            self.soften(&mut arg);
        }
        if let ("len", Type::Class(class)) = (name, arg.ty) {
            self.method_of(class, "__len__", pos)?;
            return Ok(Expr { kind: ExprKind::Builtin { builtin: Builtin::Len, arg }, ty: Type::Int, pos });
        }
        let (builtin, ty) = match (name, arg.ty) {
            ("int", Type::Int | Type::Float | Type::Bool | Type::Unknown) => (Builtin::Int, Type::Int),
            ("float", Type::Int | Type::Float | Type::Bool | Type::Unknown) => (Builtin::Float, Type::Float),
            ("str", _) => (Builtin::Str, Type::Str),
            ("repr", _) => (Builtin::Repr, Type::Str),
            ("abs", Type::Float | Type::Unknown) => (Builtin::Abs, arg.ty),
            ("abs", Type::Int | Type::Bool) => (Builtin::Abs, Type::Int),
            ("len", Type::Str | Type::List(_) | Type::Dict(..) | Type::Tuple(_) | Type::Unknown) => (Builtin::Len, Type::Int),
            (_, ty) => return err(pos, format!("{name}() does not support {ty} here")),
        };
        Ok(Expr { kind: ExprKind::Builtin { builtin, arg }, ty, pos })
    }
}

/// The option `key` of `sort` and the like.
fn key_option(keywords: &[(String, ast::Expr)]) -> Option<&ast::Expr> {
    let (_, key) = keywords.iter().find(|(name, _)| name == "key")?;
    (key.kind != ast::ExprKind::None).then_some(key)
}

/// The runtime keeps four bits per item in one number.
const MAX_TUPLE: usize = 16;

fn format_value(value: Expr, spec: Expr) -> Result<Expr> {
    let pos = value.pos;
    if !value.ty.is_numeric() && !matches!(value.ty, Type::Str | Type::Unknown) {
        return err(pos, format!("{} does not support formats; convert it with str() first", value.ty));
    }
    Ok(Expr { kind: ExprKind::Format { value: Box::new(value), spec: Box::new(spec) }, ty: Type::Str, pos })
}

/// `format % values`
fn percent(format: Expr, values: Expr, pos: Pos) -> Expr {
    let values = if let Type::Tuple(_) = values.ty {
        values
    } else {
        Expr { ty: Type::tuple(vec![values.ty]), pos: values.pos, kind: ExprKind::Tuple(vec![values]) }
    };
    let kind = ExprKind::Method { method: Method::StrPercent, object: Box::new(format), args: vec![values] };
    Expr { kind, ty: Type::Str, pos }
}

/// The positions that a slice of a tuple with `len` items takes. They must be
/// known now, because they decide about the type.
fn tuple_slice(
    len: usize,
    lower: &Option<Box<Expr>>,
    upper: &Option<Box<Expr>>,
    step: &Option<Box<Expr>>,
    pos: Pos,
) -> Result<Vec<usize>> {
    let number = |bound: &Option<Box<Expr>>| match bound.as_ref().map(|bound| &bound.kind) {
        None => Ok(None),
        Some(ExprKind::Int(n)) => Ok(Some(*n as i128)),
        _ => err(pos, "the bounds of a slice of a tuple must be numbers, because they decide about its type"),
    };
    let step = number(step)?.unwrap_or(1);
    if step == 0 {
        return err(pos, "slice step cannot be zero");
    }
    let len = len as i128;
    // Going backwards, the bounds are one place further to the left.
    let (first, last) = if step > 0 { (0, len) } else { (-1, len - 1) };
    let resolve = |bound: i128| (if bound < 0 { bound + len } else { bound }).clamp(first, last);
    let (start, end) = if step > 0 { (first, last) } else { (last, first) };
    let mut at = number(lower)?.map_or(start, resolve);
    let upper = number(upper)?.map_or(end, resolve);
    let mut indexes = Vec::new();
    while if step > 0 { at < upper } else { at > upper } {
        indexes.push(at as usize);
        at += step;
    }
    Ok(indexes)
}

const ANNOTATE: &str = "declare it, for example 'xs: list[int] = []'";

const SEQUENCE_BUILTINS: &[&str] = &["list", "dict", "sorted", "sum", "min", "max", "any", "all", "tuple", "reversed"];

const BUILTINS: &[&str] = &[
    "print", "range", "int", "float", "str", "bool", "abs", "len", "repr", "format", "enumerate", "zip", "map", "filter", "isinstance",
    "super", "input", "round", "ord", "chr", "divmod", "pow",
];
