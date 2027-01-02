//! What only says something to type checkers: type parameters, aliases of types, and
//! most of the module `typing`.
//!
//! The types of a program are worked out without it. So for every module, this removes
//! the definitions that only other tools need, such as `T = TypeVar("T")`, and replaces
//! what does very little when it runs, such as `cast(int, x)`. Annotations stay, with
//! the types that aliases stand for, because they help to type empty containers.
//!
//! A name is only special if it has one meaning in its scope.

use crate::error::{err, Pos, Result};
use crate::parser::ast::*;
use crate::semantic::{assigned_names, target_names};
use std::collections::{HashMap, HashSet};

/// The method that marks a protocol, and one that `isinstance` accepts. It returns the
/// names of the members.
pub const PROTOCOL: &str = "_typing_protocol";
pub const RUNTIME_PROTOCOL: &str = "_typing_runtime_protocol";

/// Modules whose names only matter for annotations.
const ABC: &str = "collections.abc";

/// Builtin classes that can have arguments in brackets, and those of `collections`.
const BUILTIN: &[&str] = &["list", "dict", "set", "frozenset", "tuple", "type"];
const COLLECTIONS: &[&str] = &["deque", "defaultdict", "OrderedDict", "Counter"];
const PLAIN: &[&str] = &["int", "float", "bool", "str", "bytes", "bytearray", "complex", "object"];

/// The classes that old names stand for.
const OLD_NAMES: &[(&str, &str)] = &[("List", "list"), ("Dict", "dict"), ("Set", "set"), ("FrozenSet", "frozenset"), ("Tuple", "tuple"), ("Type", "type")];

/// Around a type, these add something that does not matter here.
const WRAPPERS: &[&str] = &["Annotated", "Required", "NotRequired", "ReadOnly", "Final"];

/// Decorators that return what they get.
const DECORATORS: &[&str] = &["final", "override", "no_type_check", "runtime_checkable"];

/// Stands for an argument of an alias, before its number.
const ARGUMENT: &str = "$";

/// What a name means, if that matters here.
#[derive(Clone, Debug, PartialEq)]
pub enum Meaning {
    /// A name of the module `typing`.
    Known(String),
    Typing,
    /// Another module of the program.
    Module(String),
    /// `T = TypeVar("T")`
    Variable,
    /// A type with another name, and how many arguments it takes.
    Alias(Annotation, usize),
    /// `UserId = NewType("UserId", int)`
    New(Annotation),
    /// A class that derives from `TypedDict`, with the types of its values.
    Dict(Vec<(String, Annotation)>),
    /// A class that can have arguments in brackets.
    Generic,
    /// The same for one of a library module.
    Library,
    Other,
}

impl Meaning {
    /// Whether the program has no such name when it runs.
    pub fn is_erased(&self) -> bool {
        matches!(self, Meaning::Variable | Meaning::Alias(..) | Meaning::New(_) | Meaning::Dict(_))
    }
}

/// The names at the top level of a module.
pub type Names = HashMap<String, Meaning>;

/// What the other modules of the program have.
pub struct Modules<'a> {
    /// The full name of a module in an import statement.
    pub absolute: &'a dyn Fn(usize, &str) -> Option<String>,
    pub names: &'a dyn Fn(&str) -> Option<&'a Names>,
}

fn unknown() -> Annotation {
    Annotation { name: String::new(), args: Vec::new() }
}

// ---- TYPE_CHECKING ----

/// Removes what is under `if TYPE_CHECKING:`, as its imports do not have to exist.
pub fn strip(body: &mut Vec<Stmt>) {
    let mut names = HashSet::new();
    checking_names(body, &mut names);
    if !names.is_empty() {
        strip_block(body, &names);
    }
}

fn checking_names(body: &[Stmt], out: &mut HashSet<String>) {
    for stmt in body {
        match &stmt.kind {
            StmtKind::Import(names) => {
                let typing = names.iter().filter(|item| item.name == "typing");
                out.extend(typing.map(|item| format!("{}.TYPE_CHECKING", item.alias.as_ref().unwrap_or(&item.name))));
            }
            StmtKind::ImportFrom { level: 0, module, names } if module == "typing" => {
                let found = names.iter().filter(|item| item.name == "TYPE_CHECKING" || item.name == "*");
                out.extend(found.map(|item| item.alias.clone().unwrap_or("TYPE_CHECKING".into())));
            }
            // Type checkers accept this too.
            StmtKind::Assign { name, value: Expr { kind: ExprKind::Bool(false), .. }, .. } if name == "TYPE_CHECKING" => {
                out.insert(name.clone());
            }
            StmtKind::FunctionDef(FunctionDef { body, .. }) => checking_names(body, out),
            _ => stmt.parts().1.into_iter().for_each(|block| checking_names(block, out)),
        }
    }
}

fn strip_block(body: &mut Vec<Stmt>, names: &HashSet<String>) {
    let asks = |e: &Expr| e.dotted().is_some_and(|name| names.contains(&name));
    for mut stmt in std::mem::take(body) {
        if let StmtKind::If { condition, body: then_body, else_body } = &mut stmt.kind {
            let kept = match &condition.kind {
                ExprKind::Unary { op: UnaryOp::Not, operand } if asks(operand) => Some(then_body),
                _ if asks(condition) => Some(else_body),
                _ => None,
            };
            if let Some(kept) = kept {
                strip_block(kept, names);
                body.append(kept);
                continue;
            }
        }
        match &mut stmt.kind {
            StmtKind::FunctionDef(FunctionDef { body: inner, .. }) | StmtKind::ClassDef(ClassDef { body: inner, .. }) => strip_inner(inner, names, stmt.pos),
            kind => {
                for block in kind.blocks_mut() {
                    // An empty block such as `else` stays empty.
                    if !block.is_empty() {
                        strip_inner(block, names, stmt.pos);
                    }
                }
            }
        }
        body.push(stmt);
    }
}

fn strip_inner(body: &mut Vec<Stmt>, names: &HashSet<String>, pos: Pos) {
    strip_block(body, names);
    if body.is_empty() {
        body.push(Stmt { kind: StmtKind::Pass, pos });
    }
}

// ---- Types in expressions ----

/// Reads an expression as a type.
fn read(expr: &Expr) -> Annotation {
    let plain = |name: String| Annotation { name, args: Vec::new() };
    match &expr.kind {
        ExprKind::None => plain("None".into()),
        // A class that is defined later.
        ExprKind::Str(text) if !text.is_empty() && text.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.') => plain(text.clone()),
        ExprKind::Index { base, index } => {
            let args = if let ExprKind::Tuple(items) = &index.kind { items.iter().map(read).collect() } else { vec![read(index)] };
            Annotation { name: base.dotted().unwrap_or_default(), args }
        }
        ExprKind::Binary { op: BinaryOp::BitOr, .. } => {
            let mut parts = Vec::new();
            alternatives(expr, &mut parts);
            Annotation::union(parts.into_iter().map(read).collect())
        }
        _ => plain(expr.dotted().unwrap_or_default()),
    }
}

/// The parts of `a | b | c`.
fn alternatives<'e>(expr: &'e Expr, out: &mut Vec<&'e Expr>) {
    if let ExprKind::Binary { left, op: BinaryOp::BitOr, right } = &expr.kind {
        alternatives(left, out);
        alternatives(right, out);
    } else {
        out.push(expr);
    }
}

/// Collects the names in a type, in order.
fn names_in(ty: &Annotation, out: &mut Vec<String>) {
    if !out.contains(&ty.name) {
        out.push(ty.name.clone());
    }
    ty.args.iter().for_each(|arg| names_in(arg, out));
}

fn replace_names(ty: &mut Annotation, new: &dyn Fn(&str) -> Option<Annotation>) {
    ty.args.iter_mut().for_each(|arg| replace_names(arg, new));
    if let Some(new) = new(&ty.name) {
        *ty = new;
    }
}

fn number_arguments(ty: &mut Annotation, params: &[String]) {
    replace_names(ty, &|name| {
        let index = params.iter().position(|param| param == name)?;
        Some(Annotation { name: format!("{ARGUMENT}{index}"), args: Vec::new() })
    });
}

// ---- The pass ----

struct Scope {
    names: Names,
    /// Functions do not see the names in the body of a class around them.
    is_class: bool,
}

struct Walker<'m, 'a> {
    modules: &'m Modules<'a>,
    scopes: Vec<Scope>,
}

/// Removes and replaces what `typing` and types do in a module. Returns the meanings of
/// its names, for the modules that import them.
pub fn expand(body: &mut [Stmt], modules: &Modules) -> Result<Names> {
    let mut walker = Walker { modules, scopes: Vec::new() };
    walker.enter(body, HashSet::new(), false);
    walker.block(body)?;
    let own = walker.scopes[0].names.clone();
    let done = own.into_iter().filter(|(_, meaning)| *meaning != Meaning::Other).map(|(name, meaning)| {
        let meaning = match meaning {
            Meaning::Alias(ty, count) => Meaning::Alias(walker.expanded(&ty, 0), count),
            Meaning::New(ty) => Meaning::New(walker.expanded(&ty, 0)),
            Meaning::Dict(fields) => Meaning::Dict(fields.into_iter().map(|(name, ty)| (name, walker.expanded(&ty, 0))).collect()),
            other => other,
        };
        (name, meaning)
    });
    Ok(done.collect())
}

/// Gives the classes in the types their full names, which mean the same everywhere.
pub fn qualify(names: &mut Names, full: &dyn Fn(&str) -> Option<String>) {
    let change = |ty: &mut Annotation| {
        // This also goes through the arguments.
        fn each(ty: &mut Annotation, full: &dyn Fn(&str) -> Option<String>) {
            if let Some(name) = full(&ty.name) {
                ty.name = name;
            }
            ty.args.iter_mut().for_each(|arg| each(arg, full));
        }
        each(ty, full);
    };
    for meaning in names.values_mut() {
        match meaning {
            Meaning::Alias(ty, _) | Meaning::New(ty) => change(ty),
            Meaning::Dict(fields) => fields.iter_mut().for_each(|(_, ty)| change(ty)),
            _ => {}
        }
    }
}

impl Walker<'_, '_> {
    // ---- Names ----

    fn lookup(&self, name: &str) -> Option<&Meaning> {
        let last = self.scopes.len().saturating_sub(1);
        let visible = self.scopes.iter().enumerate().rev().filter(|(i, scope)| !scope.is_class || *i == last);
        visible.map(|(_, scope)| scope).find_map(|scope| scope.names.get(name))
    }

    /// What a name with dots means. `None` if it is nothing special.
    fn resolve(&self, name: &str) -> Option<Meaning> {
        let mut parts = name.split('.');
        let mut found = self.lookup(parts.next()?)?.clone();
        for part in parts {
            found = match found {
                Meaning::Typing => Meaning::Known(part.into()),
                Meaning::Module(module) => {
                    let inner = format!("{module}.{part}");
                    match (self.modules.names)(&module).and_then(|names| names.get(part)) {
                        Some(meaning) => meaning.clone(),
                        None if (self.modules.names)(&inner).is_some() => Meaning::Module(inner),
                        None => return None,
                    }
                }
                _ => return None,
            };
        }
        (found != Meaning::Other).then_some(found)
    }

    fn known(&self, name: &str) -> Option<String> {
        if let Some(Meaning::Known(name)) = self.resolve(name) { Some(name) } else { None }
    }

    fn is_builtin(&self, name: &str, all: &[&str]) -> bool {
        all.contains(&name) && self.lookup(name).is_none()
    }

    /// Whether `name[...]` is a type.
    fn has_arguments(&self, name: &str) -> bool {
        match self.resolve(name) {
            Some(Meaning::Alias(_, count)) => count > 0,
            Some(meaning) => matches!(meaning, Meaning::Known(_) | Meaning::Generic | Meaning::Library),
            None => self.is_builtin(name, BUILTIN),
        }
    }

    /// Whether an expression can only be a type.
    fn is_type(&self, expr: &Expr) -> bool {
        match &expr.kind {
            ExprKind::Index { base, .. } => base.dotted().is_some_and(|name| self.has_arguments(&name)),
            ExprKind::Binary { op: BinaryOp::BitOr, .. } => {
                let mut parts = Vec::new();
                alternatives(expr, &mut parts);
                parts.into_iter().any(|part| match &part.kind {
                    ExprKind::None => true,
                    ExprKind::Name(name) if self.is_builtin(name, BUILTIN) || self.is_builtin(name, PLAIN) => true,
                    _ => self.is_type(part),
                })
            }
            ExprKind::Name(_) | ExprKind::Attribute { .. } => {
                let name = expr.dotted().unwrap_or_default();
                match self.resolve(&name) {
                    // Functions and constants have small letters, or only large ones.
                    Some(Meaning::Known(name)) => name.starts_with(char::is_uppercase) && name.contains(char::is_lowercase),
                    meaning => meaning.is_some_and(|meaning| meaning.is_erased()),
                }
            }
            _ => false,
        }
    }

    /// Starts a scope, with what its statements give the names in it.
    fn enter(&mut self, body: &[Stmt], own: HashSet<String>, is_class: bool) {
        let names = own.into_iter().map(|name| (name, Meaning::Other)).collect();
        self.scopes.push(Scope { names, is_class });
        self.collect(body);
    }

    fn bind(&mut self, name: &str, meaning: Meaning) {
        let names = &mut self.scopes.last_mut().expect("there is a scope").names;
        match names.get_mut(name) {
            Some(known) if *known != meaning => *known = Meaning::Other,
            Some(_) => {}
            None => {
                names.insert(name.into(), meaning);
            }
        }
    }

    fn collect(&mut self, body: &[Stmt]) {
        for stmt in body {
            match &stmt.kind {
                StmtKind::Import(list) => {
                    for ImportedName { name, alias, .. } in list {
                        let first = name.split('.').next().unwrap_or_default();
                        let (own, full) = alias.as_ref().map_or((first, first), |alias| (alias, name));
                        let meaning = match full {
                            "typing" => Meaning::Typing,
                            _ if (self.modules.names)(full).is_some() => Meaning::Module(full.into()),
                            _ => Meaning::Other,
                        };
                        self.bind(own, meaning);
                    }
                }
                StmtKind::ImportFrom { level, module, names } => self.collect_import(*level, module, names),
                StmtKind::TypeAlias { name, params, value } => {
                    let mut ty = value.clone();
                    number_arguments(&mut ty, params);
                    self.bind(name, Meaning::Alias(ty, params.len()));
                }
                StmtKind::Assign { name, annotation, value } => {
                    let meaning = self.assigned(annotation.as_ref(), value);
                    self.bind(name, meaning);
                }
                StmtKind::FunctionDef(def) => self.bind(&def.name, Meaning::Other),
                StmtKind::ClassDef(def) => {
                    let meaning = if let Some(fields) = self.dict_fields(def) {
                        Meaning::Dict(fields)
                    } else if def.bases.iter().any(|(name, _)| name == GENERIC) {
                        Meaning::Generic
                    } else {
                        Meaning::Other
                    };
                    self.bind(&def.name, meaning);
                }
                _ => {
                    let mut names = HashSet::new();
                    match &stmt.kind {
                        StmtKind::For { target, .. } | StmtKind::With { target: Some(target), .. } => target_names(target, &mut names),
                        _ if stmt.parts().1.is_empty() => assigned_names(std::slice::from_ref(stmt), &mut names),
                        _ => {}
                    }
                    if let StmtKind::Try { handlers, .. } = &stmt.kind {
                        names.extend(handlers.iter().filter_map(|handler| handler.name.clone()));
                    }
                    names.iter().for_each(|name| self.bind(name, Meaning::Other));
                    stmt.parts().1.into_iter().for_each(|block| self.collect(block));
                }
            }
        }
    }

    fn collect_import(&mut self, level: usize, module: &str, list: &[ImportedName]) {
        let own = |item: &ImportedName| item.alias.clone().unwrap_or(item.name.clone());
        match (level, module) {
            (0, "typing") => {
                for item in list {
                    if item.name == "*" {
                        for name in ["Any", "Callable", "Generic", "NewType", "Optional", "ParamSpec", "Protocol", "TYPE_CHECKING", "TypeAlias", "TypeVar", "TypeVarTuple", "TypedDict", "Union", "cast", "final", "overload", "override", "runtime_checkable"] {
                            self.bind(name, Meaning::Known(name.into()));
                        }
                        for (name, _) in OLD_NAMES {
                            self.bind(name, Meaning::Known(name.to_string()));
                        }
                        continue;
                    }
                    self.bind(&own(item), Meaning::Known(item.name.clone()));
                }
            }
            // Here they are only good for annotations.
            (0, ABC) => list.iter().for_each(|item| self.bind(&own(item), Meaning::Known(item.name.clone()))),
            (0, "collections") => {
                for item in list {
                    let meaning = if COLLECTIONS.contains(&item.name.as_str()) { Meaning::Library } else { Meaning::Other };
                    self.bind(&own(item), meaning);
                }
            }
            _ => {
                let full = (self.modules.absolute)(level, module).unwrap_or_default();
                let names = (self.modules.names)(&full);
                for item in list {
                    if item.name == "*" {
                        for (name, meaning) in names.into_iter().flatten().filter(|(name, _)| !name.starts_with('_')) {
                            self.bind(name, meaning.clone());
                        }
                        continue;
                    }
                    let inner = format!("{full}.{}", item.name);
                    let meaning = match names.and_then(|names| names.get(&item.name)) {
                        Some(meaning) => meaning.clone(),
                        None if (self.modules.names)(&inner).is_some() => Meaning::Module(inner),
                        None => Meaning::Other,
                    };
                    self.bind(&own(item), meaning);
                }
            }
        }
    }

    /// What `name = value` makes of the name.
    fn assigned(&self, annotation: Option<&Annotation>, value: &Expr) -> Meaning {
        let is_alias = annotation.is_some_and(|ty| self.known(&ty.name).as_deref() == Some("TypeAlias"));
        if let Some((function, args)) = called(value) {
            return match (self.known(&function).as_deref(), args) {
                (Some("TypeVar" | "ParamSpec" | "TypeVarTuple"), _) => Meaning::Variable,
                (Some("NewType"), [_, ty]) => Meaning::New(read(ty)),
                (Some("TypedDict"), [_, Expr { kind: ExprKind::Dict(items), .. }]) => {
                    let field = |(name, ty): &(Expr, Expr)| if let ExprKind::Str(name) = &name.kind { Some((name.clone(), read(ty))) } else { None };
                    items.iter().map(field).collect::<Option<_>>().map_or(Meaning::Other, Meaning::Dict)
                }
                _ => Meaning::Other,
            };
        }
        if !self.is_type(value) && !(is_alias && matches!(value.kind, ExprKind::Str(_))) {
            return Meaning::Other;
        }
        let mut ty = read(value);
        let mut params = Vec::new();
        names_in(&ty, &mut params);
        params.retain(|name| self.resolve(name) == Some(Meaning::Variable));
        number_arguments(&mut ty, &params);
        Meaning::Alias(ty, params.len())
    }

    /// The fields of a class that is a `TypedDict`.
    fn dict_fields(&self, def: &ClassDef) -> Option<Vec<(String, Annotation)>> {
        let mut is_dict = false;
        let mut fields: Vec<(String, Annotation)> = Vec::new();
        for (name, _) in &def.bases {
            match self.resolve(name) {
                Some(Meaning::Known(name)) if name == "TypedDict" => is_dict = true,
                Some(Meaning::Dict(more)) => {
                    is_dict = true;
                    fields.extend(more);
                }
                _ => {}
            }
        }
        for stmt in &def.body {
            if let StmtKind::Declare { name, annotation } = &stmt.kind {
                fields.retain(|(known, _)| known != name);
                fields.push((name.clone(), annotation.clone()));
            }
        }
        is_dict.then_some(fields)
    }

    // ---- Annotations ----

    fn annotation(&self, ty: &mut Annotation) {
        *ty = self.expanded(ty, 0);
    }

    /// A type without aliases and type variables.
    fn expanded(&self, ty: &Annotation, depth: usize) -> Annotation {
        // An alias can contain itself.
        if depth > 12 {
            return unknown();
        }
        let args = || ty.args.iter().map(|arg| self.expanded(arg, depth + 1)).collect::<Vec<_>>();
        match self.resolve(&ty.name) {
            Some(Meaning::Variable) => unknown(),
            Some(Meaning::Alias(mut value, _)) => {
                let args = args();
                replace_names(&mut value, &|name| {
                    let index: usize = name.strip_prefix(ARGUMENT)?.parse().ok()?;
                    // Without arguments, they can be anything. The alias itself keeps them.
                    Some(args.get(index).cloned().unwrap_or_else(unknown))
                });
                self.expanded(&value, depth + 1)
            }
            Some(Meaning::New(value)) => self.expanded(&value, depth + 1),
            Some(Meaning::Dict(fields)) => {
                let mut values: Vec<Annotation> = Vec::new();
                for (_, ty) in &fields {
                    let ty = self.expanded(ty, depth + 1);
                    if !values.contains(&ty) {
                        values.push(ty);
                    }
                }
                let key = Annotation { name: "str".into(), args: Vec::new() };
                let value = if values.is_empty() { unknown() } else { Annotation::union(values) };
                Annotation { name: "dict".into(), args: vec![key, value] }
            }
            Some(Meaning::Known(name)) if WRAPPERS.contains(&name.as_str()) && !ty.args.is_empty() => self.expanded(&ty.args[0], depth + 1),
            Some(Meaning::Generic) => Annotation { name: ty.name.clone(), args: Vec::new() },
            _ => Annotation { name: ty.name.clone(), args: args() },
        }
    }

    // ---- Statements ----

    fn block(&mut self, body: &mut [Stmt]) -> Result<()> {
        body.iter_mut().try_for_each(|stmt| self.stmt(stmt))
    }

    fn is_erased(&self, name: &str) -> bool {
        self.lookup(name).is_some_and(Meaning::is_erased)
    }

    fn stmt(&mut self, stmt: &mut Stmt) -> Result<()> {
        let pos = stmt.pos;
        match &mut stmt.kind {
            StmtKind::TypeAlias { .. } => stmt.kind = StmtKind::Pass,
            StmtKind::Assign { name, .. } if self.is_erased(name) => stmt.kind = StmtKind::Pass,
            StmtKind::ClassDef(def) if self.is_erased(&def.name) => {
                check_dict(def)?;
                stmt.kind = StmtKind::Pass;
            }
            StmtKind::ImportFrom { level, names, .. } => {
                let keep = |s: &Self, item: &ImportedName| !s.is_erased(item.alias.as_ref().unwrap_or(&item.name));
                // Without names, it still runs the module.
                if *level > 0 || names.iter().any(|item| !keep(self, item)) {
                    names.retain(|item| keep(self, item));
                }
            }
            StmtKind::FunctionDef(def) => {
                let is = |s: &Self, e: &Expr, wanted: &[&str]| e.dotted().and_then(|name| s.known(&name)).is_some_and(|name| wanted.contains(&name.as_str()));
                if def.decorators.iter().any(|e| is(self, e, &["overload"])) {
                    stmt.kind = StmtKind::Pass;
                    return Ok(());
                }
                def.decorators.retain(|e| !is(self, e, DECORATORS));
                def.decorators.iter_mut().try_for_each(|e| self.expr(e))?;
                self.function(def)?;
            }
            StmtKind::ClassDef(def) => self.class(def, pos)?,
            kind => {
                if let StmtKind::Assign { annotation: Some(ty), .. } | StmtKind::AssignAttribute { annotation: Some(ty), .. } | StmtKind::Declare { annotation: ty, .. } = kind {
                    self.annotation(ty);
                }
                kind.exprs_mut().into_iter().try_for_each(|e| self.expr(e))?;
                for block in kind.blocks_mut() {
                    self.block(block)?;
                }
            }
        }
        Ok(())
    }

    /// Goes through a function, except for its decorators.
    fn function(&mut self, def: &mut FunctionDef) -> Result<()> {
        for param in &mut def.params {
            param.annotation.iter_mut().for_each(|ty| self.annotation(ty));
            param.default.iter_mut().try_for_each(|e| self.expr(e))?;
        }
        let params = def.params.iter().map(|param| param.name.clone()).collect();
        self.enter(&def.body, params, false);
        let done = self.block(&mut def.body);
        self.scopes.pop();
        done
    }

    fn class(&mut self, def: &mut ClassDef, pos: Pos) -> Result<()> {
        let (mut is_protocol, mut is_runtime, mut is_generic) = (false, false, false);
        def.decorators.retain(|decorator| {
            let name = decorator.dotted().and_then(|name| self.known(&name)).unwrap_or_default();
            is_runtime |= name == "runtime_checkable";
            !DECORATORS.contains(&name.as_str())
        });
        def.bases.retain_mut(|(name, _)| {
            match self.resolve(name) {
                _ if name.starts_with(OPTION) => return false,
                _ if name == GENERIC => {
                    is_generic = true;
                    return false;
                }
                Some(Meaning::Known(known)) if known == "Generic" => {
                    is_generic = true;
                    return false;
                }
                Some(Meaning::Known(known)) if known == "Protocol" => {
                    is_protocol = true;
                    return false;
                }
                Some(Meaning::Alias(ty, _)) => *name = self.expanded(&ty, 0).name,
                _ => {}
            }
            true
        });
        def.has_more |= is_generic || def.body.iter().any(|stmt| matches!(stmt.kind, StmtKind::Declare { .. }));
        if is_runtime && !is_protocol {
            return err(pos, "TypeError: @runtime_checkable can be only applied to protocol classes");
        }
        def.decorators.iter_mut().chain(def.options.iter_mut().map(|(_, value)| value)).try_for_each(|e| self.expr(e))?;
        if is_protocol {
            let mut members = HashSet::new();
            for stmt in &def.body {
                match &stmt.kind {
                    StmtKind::FunctionDef(FunctionDef { name, .. }) | StmtKind::Declare { name, .. } | StmtKind::Assign { name, .. } => {
                        members.insert(name.clone());
                    }
                    _ => {}
                }
            }
            let mut members: Vec<String> = members.into_iter().collect();
            members.sort();
            let value = Expr { kind: ExprKind::Str(members.join(" ")), pos };
            let marker = FunctionDef {
                name: if is_runtime { RUNTIME_PROTOCOL } else { PROTOCOL }.into(),
                params: Vec::new(),
                body: vec![Stmt { kind: StmtKind::Return(Some(value)), pos }],
                is_async: false,
                decorators: vec![Expr { kind: ExprKind::Name("staticmethod".into()), pos }],
            };
            def.body.push(Stmt { kind: StmtKind::FunctionDef(marker), pos });
        }
        self.enter(&def.body, HashSet::new(), true);
        let done = self.block(&mut def.body);
        self.scopes.pop();
        done
    }

    // ---- Expressions ----

    fn expr(&mut self, expr: &mut Expr) -> Result<()> {
        let pos = expr.pos;
        if let ExprKind::CallValue { callee, args, keywords } = &mut expr.kind {
            if self.without_arguments(callee) {
                let (args, keywords) = (std::mem::take(args), std::mem::take(keywords));
                expr.kind = match std::mem::replace(&mut callee.kind, ExprKind::None) {
                    ExprKind::Name(function) => ExprKind::Call { function, args, keywords },
                    ExprKind::Attribute { object, name: method } => ExprKind::MethodCall { object, method, args, keywords },
                    _ => unreachable!("it is a name with dots"),
                };
            }
        }
        if let Some((function, _)) = called(expr) {
            if let Some(meaning) = self.resolve(&function) {
                if let Some(new) = self.call(&function, meaning, expr)? {
                    *expr = new;
                    return self.expr(expr);
                }
            }
        }
        match &mut expr.kind {
            ExprKind::Name(name) if name == "..." => return err(pos, "'...' only works as a statement of its own, and in types"),
            ExprKind::Name(_) | ExprKind::Attribute { .. } => {
                if let ExprKind::Attribute { object, .. } = &mut expr.kind {
                    self.without_arguments(object);
                }
                let name = expr.dotted();
                match name.as_ref().and_then(|name| self.resolve(name)) {
                    Some(Meaning::Known(known)) if known == "TYPE_CHECKING" => expr.kind = ExprKind::Bool(false),
                    Some(Meaning::New(_)) => *expr = same_value(pos),
                    Some(meaning) if meaning.is_erased() => {
                        return err(pos, format!("'{}' is a type that only exists in annotations here, so it cannot be used as a value", name.unwrap_or_default()));
                    }
                    _ => {}
                }
            }
            ExprKind::Call { function, args, .. } if matches!(&function[..], "isinstance" | "issubclass") && self.lookup(function).is_none() && args.len() == 2 => {
                self.classes(&mut args[1])?;
            }
            ExprKind::MethodCall { object, .. } => {
                self.without_arguments(object);
            }
            ExprKind::Lambda(def) => return self.function(def),
            ExprKind::Comprehension { clauses, .. } | ExprKind::Generator { clauses, .. } => {
                let mut names = HashSet::new();
                clauses.iter().for_each(|clause| target_names(&clause.target, &mut names));
                self.enter(&[], names, false);
                let done = expr.children_mut().into_iter().try_for_each(|e| self.expr(e));
                self.scopes.pop();
                return done;
            }
            _ => {}
        }
        expr.children_mut().into_iter().try_for_each(|e| self.expr(e))
    }

    /// Makes `Box` of `Box[int]`. Returns whether it was something like that.
    fn without_arguments(&self, expr: &mut Expr) -> bool {
        if let ExprKind::Index { base, .. } = &mut expr.kind {
            if base.dotted().is_some_and(|name| self.has_arguments(&name)) {
                *expr = std::mem::replace(&mut **base, Expr { kind: ExprKind::None, pos: expr.pos });
                return true;
            }
        }
        false
    }

    /// What a call of something from here stands for. `None` if it stays.
    fn call(&self, function: &str, meaning: Meaning, expr: &mut Expr) -> Result<Option<Expr>> {
        let pos = expr.pos;
        let (ExprKind::Call { args, keywords, .. } | ExprKind::MethodCall { args, keywords, .. }) = &mut expr.kind else { return Ok(None) };
        let is_plain = keywords.is_empty() && !args.iter().any(|arg| matches!(arg.kind, ExprKind::Starred(_)));
        let call = |function: String, args: &mut Vec<Expr>, keywords: &mut Vec<(String, Expr)>| {
            Ok(Some(Expr { kind: ExprKind::Call { function, args: std::mem::take(args), keywords: std::mem::take(keywords) }, pos }))
        };
        match meaning {
            Meaning::Known(name) => match (name.as_str(), args.len()) {
                ("cast", 2) if is_plain => Ok(args.pop()),
                ("assert_type", 2) if is_plain => Ok(Some(args.swap_remove(0))),
                ("cast" | "assert_type", _) => err(pos, format!("{name}() takes two arguments here")),
                ("TypeVar" | "ParamSpec" | "TypeVarTuple" | "NewType" | "TypedDict", _) => {
                    err(pos, format!("{name}() only works as in 'Name = {name}(\"Name\", ...)', if nothing else has that name"))
                }
                _ => match OLD_NAMES.iter().find(|(old, _)| *old == name) {
                    Some((_, class)) => err(pos, format!("TypeError: Type {name} cannot be instantiated; use {class}() instead")),
                    None => Ok(None),
                },
            },
            Meaning::New(_) if is_plain && args.len() == 1 => Ok(args.pop()),
            Meaning::New(_) => err(pos, format!("{function}() takes exactly one argument")),
            Meaning::Dict(_) => {
                if args.is_empty() && !keywords.iter().any(|(name, _)| name == "**") {
                    let item = |(name, value): (String, Expr)| (Expr { kind: ExprKind::Str(name), pos: value.pos }, value);
                    let items = std::mem::take(keywords).into_iter().map(item).collect();
                    return Ok(Some(Expr { kind: ExprKind::Dict(items), pos }));
                }
                call("dict".into(), args, keywords)
            }
            Meaning::Alias(ty, _) => {
                let ty = self.expanded(&ty, 0);
                if let Some(Meaning::Known(name)) = self.resolve(&ty.name) {
                    if let Some((_, class)) = OLD_NAMES.iter().find(|(old, _)| *old == name) {
                        return err(pos, format!("TypeError: Type {name} cannot be instantiated; use {class}() instead"));
                    }
                }
                let class = self.class_of(&ty);
                match class {
                    Some(class) => call(class, args, keywords),
                    None => err(pos, format!("'{function}' is a type that cannot be called")),
                }
            }
            Meaning::Variable => err(pos, format!("'{function}' is a type variable, which cannot be called")),
            _ => Ok(None),
        }
    }

    /// The name of the class that a type without aliases belongs to.
    fn class_of(&self, ty: &Annotation) -> Option<String> {
        let known = self.known(&ty.name);
        let name = known.as_deref().unwrap_or(&ty.name);
        if let Some((_, class)) = OLD_NAMES.iter().find(|(old, _)| *old == name) {
            return Some(class.to_string());
        }
        (known.is_none() && !matches!(name, "" | "..." | "None" | "Union" | "Optional")).then(|| ty.name.clone())
    }

    /// Makes a tuple of `int | str` and of aliases, for `isinstance`.
    fn classes(&self, wanted: &mut Expr) -> Result<()> {
        let pos = wanted.pos;
        let parts: Vec<Expr> = match &wanted.kind {
            ExprKind::Tuple(items) => items.clone(),
            ExprKind::Binary { op: BinaryOp::BitOr, .. } if self.is_type(wanted) || self.are_classes(wanted) => {
                let mut parts = Vec::new();
                alternatives(wanted, &mut parts);
                parts.into_iter().cloned().collect()
            }
            _ => {
                let Some(name) = wanted.dotted() else { return Ok(()) };
                let ty = match self.resolve(&name) {
                    Some(Meaning::Alias(ty, _)) => self.expanded(&ty, 0),
                    Some(Meaning::Known(known)) if OLD_NAMES.iter().any(|(old, _)| *old == known) => read(wanted),
                    _ => return Ok(()),
                };
                let list = match (ty.name.as_str(), ty.args.is_empty()) {
                    ("Union", false) => ty.args,
                    ("Optional", false) => ty.args.into_iter().chain([read(&Expr { kind: ExprKind::None, pos })]).collect(),
                    (_, true) => vec![ty],
                    _ => return err(pos, "TypeError: isinstance() argument 2 cannot be a parameterized generic"),
                };
                let class = |ty: &Annotation| match ty.name.as_str() {
                    "None" => Ok(Expr { kind: ExprKind::None, pos }),
                    _ if !ty.args.is_empty() => err(pos, "TypeError: isinstance() argument 2 cannot be a parameterized generic"),
                    _ => match self.class_of(ty) {
                        Some(name) => Ok(dotted(&name, pos)),
                        None => err(pos, format!("'{name}' is not a class or a union of classes")),
                    },
                };
                list.iter().map(class).collect::<Result<_>>()?
            }
        };
        let mut all = Vec::new();
        for mut part in parts {
            self.classes(&mut part)?;
            match part.kind {
                ExprKind::Tuple(items) => all.extend(items),
                // `type(None)`
                ExprKind::None => all.push(Expr {
                    kind: ExprKind::Call { function: "type".into(), args: vec![part], keywords: Vec::new() },
                    pos,
                }),
                _ => all.push(part),
            }
        }
        wanted.kind = if all.len() == 1 { all.remove(0).kind } else { ExprKind::Tuple(all) };
        Ok(())
    }

    /// Whether all parts of `A | B` are names that could be classes.
    fn are_classes(&self, expr: &Expr) -> bool {
        let mut parts = Vec::new();
        alternatives(expr, &mut parts);
        parts.into_iter().all(|part| part.dotted().is_some())
    }
}

/// The name of the function that an expression calls, and the arguments without names.
fn called(expr: &Expr) -> Option<(String, &[Expr])> {
    match &expr.kind {
        ExprKind::Call { function, args, .. } => Some((function.clone(), args)),
        ExprKind::MethodCall { object, method, args, .. } => Some((format!("{}.{method}", object.dotted()?), args)),
        _ => None,
    }
}

fn dotted(name: &str, pos: Pos) -> Expr {
    let mut parts = name.split('.');
    let first = Expr { kind: ExprKind::Name(parts.next().unwrap_or_default().into()), pos };
    parts.fold(first, |object, name| Expr { kind: ExprKind::Attribute { object: Box::new(object), name: name.into() }, pos })
}

/// `lambda value: value`
fn same_value(pos: Pos) -> Expr {
    let value = Expr { kind: ExprKind::Name("value".into()), pos };
    let def = FunctionDef {
        name: "<lambda>".into(),
        params: vec![Param { name: "value".into(), kind: ParamKind::Plain, annotation: None, default: None }],
        body: vec![Stmt { kind: StmtKind::Return(Some(value)), pos }],
        is_async: false,
        decorators: Vec::new(),
    };
    Expr { kind: ExprKind::Lambda(Box::new(def)), pos }
}

/// Rejects what Python does not accept in a `TypedDict` either.
fn check_dict(def: &ClassDef) -> Result<()> {
    if let Some((name, pos)) = def.bases.iter().find(|(name, _)| name.strip_prefix(OPTION).is_some_and(|name| name != "total")) {
        return err(*pos, format!("the option '{}' of a class is not supported yet", &name[OPTION.len()..]));
    }
    for stmt in &def.body {
        let is_text = matches!(&stmt.kind, StmtKind::Expr(Expr { kind: ExprKind::Str(_), .. }));
        if !is_text && !matches!(stmt.kind, StmtKind::Declare { .. } | StmtKind::Pass) {
            return err(stmt.pos, "a TypedDict can only contain annotations, as in 'name: str'");
        }
    }
    Ok(())
}
