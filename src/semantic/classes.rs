//! Classes: which attributes their objects have, and calls of methods.
//!
//! An attribute belongs to the topmost class whose methods mention it as
//! `self.name` or that has a class variable `name`, and has one type in all objects. Each method is specialized
//! like a function, with the class that defines it as the type of `self`. When
//! subclasses override a method, the class of the object selects one of the
//! functions at run time.

use super::*;
use std::collections::BTreeSet;

pub(super) struct ClassData<'a> {
    pub info: Class,
    pub def: &'a ast::ClassDef,
    pub pos: Pos,
    /// The names assigned in the class body.
    pub variables: HashSet<String>,
    /// Whether the program creates objects of exactly this class.
    pub created: bool,
}

/// Special methods that operators and builtins call through `invoke`.
const OPERATORS: &[&str] = &[
    "__init__", "__add__", "__sub__", "__mul__", "__truediv__", "__floordiv__", "__mod__", "__pow__", "__radd__",
    "__rsub__", "__rmul__", "__rtruediv__", "__rfloordiv__", "__rmod__", "__rpow__", "__neg__", "__getitem__",
    "__setitem__", "__contains__", "__enter__", "__exit__",
    "__and__", "__or__", "__xor__", "__lshift__", "__rshift__", "__rand__", "__ror__",
    "__rxor__", "__rlshift__", "__rrshift__", "__invert__",
];

/// What the body of a class says about attributes.
#[derive(Default)]
struct Mentions {
    /// Attributes assigned through `self`, in order.
    assigned: Vec<String>,
    /// Attributes read through `self`.
    read: HashSet<String>,
}

type Methods<'a> = HashMap<String, Source<'a>>;

/// Finds all classes and works out the attributes of their objects. Adds the
/// methods to the functions, and the class variables to the module's names.
pub(super) fn collect<'a>(
    module: &'a ast::Module,
    functions: &mut Methods<'a>,
    names: &mut HashSet<String>,
) -> Result<(Vec<ClassData<'a>>, Vec<FieldInfo>)> {
    let mut classes: Vec<(&ast::ClassDef, Pos, Option<usize>, HashSet<String>)> = Vec::new();
    let mut mentions = Vec::new();
    for stmt in &module.body {
        let ast::StmtKind::ClassDef(def) = &stmt.kind else { continue };
        let taken = classes.iter().any(|(other, ..)| other.name == def.name);
        if taken || names.contains(&def.name) || functions.contains_key(&def.name) {
            return err(stmt.pos, format!("the name '{}' is used for a class and for something else", def.name));
        }
        let parent = match &def.base {
            None => None,
            Some(base) => match classes.iter().position(|(other, ..)| other.name == *base) {
                None => return err(stmt.pos, format!("the base class '{base}' is not defined before this class")),
                known => known,
            },
        };
        let mut variables = HashSet::new();
        let mut mentioned = Mentions::default();
        for item in &def.body {
            match &item.kind {
                ast::StmtKind::Pass => {}
                ast::StmtKind::Expr(ast::Expr { kind: ast::ExprKind::Str(_), .. }) => {}
                ast::StmtKind::Assign { name, .. } => {
                    names.insert(format!("{}.{name}", def.name));
                    variables.insert(name.clone());
                }
                ast::StmtKind::FunctionDef(method) => {
                    if let Some(decorator) = method.decorators.first() {
                        return err(decorator.pos, "decorators of methods are not supported yet");
                    }
                    let special = method.name.starts_with("__") && method.name.ends_with("__");
                    let known = OPERATORS.contains(&method.name.as_str()) || HOOKS.iter().any(|(n, _)| *n == method.name);
                    if special && !known {
                        return err(item.pos, format!("the special method '{}' is not supported yet", method.name));
                    }
                    let Some(ast::Param { name: receiver, kind: ast::ParamKind::Plain | ast::ParamKind::PositionalOnly, .. }) =
                        method.params.first()
                    else {
                        return err(item.pos, "a method needs a first parameter for the object, usually 'self'");
                    };
                    let key = format!("{}.{}", def.name, method.name);
                    if functions.insert(key.clone(), Source::new(method, item.pos)?).is_some() {
                        return err(item.pos, format!("method '{key}' is defined twice"));
                    }
                    mentioned.block(receiver, &method.body);
                }
                _ => return err(item.pos, "a class body can only contain methods and assignments to names"),
            }
        }
        classes.push((def, stmt.pos, parent, variables));
        mentions.push(mentioned);
    }

    // Class variables can be overridden in an object from anywhere.
    let mut overridden = HashSet::new();
    let is_class = |name: &str| classes.iter().any(|(def, ..)| def.name == name);
    attribute_targets(&module.body, &is_class, &mut overridden);
    for ((_, _, _, variables), mentioned) in classes.iter().zip(&mut mentions) {
        let mut names: Vec<_> = variables.intersection(&overridden).collect();
        names.sort();
        names.into_iter().for_each(|name| mentioned.assign(name));
    }

    let ancestors = |id: usize| std::iter::successors(Some(id), |id| classes[*id].2);
    // The attributes that each class introduces.
    let mut own: Vec<Vec<String>> = vec![Vec::new(); classes.len()];
    for (id, mentioned) in mentions.iter().enumerate() {
        for name in &mentioned.assigned {
            let mentions = |id: &usize| {
                let mentioned = &mentions[*id];
                mentioned.assigned.contains(name) || mentioned.read.contains(name) || classes[*id].3.contains(name)
            };
            let owner = ancestors(id).filter(mentions).last().expect("the class itself mentions it");
            if !own[owner].contains(name) {
                own[owner].push(name.clone());
            }
        }
    }
    for (id, (def, pos, ..)) in classes.iter().enumerate() {
        if pos.line == 0 {
            own[id].extend(exceptions::hidden_fields(&def.name).iter().map(|(name, _)| name.to_string()));
        }
    }
    for (id, (def, pos, ..)) in classes.iter().enumerate() {
        for name in own.iter().enumerate().filter(|(owner, _)| ancestors(id).any(|a| a == *owner)).flat_map(|(_, n)| n) {
            if functions.contains_key(&format!("{}.{name}", def.name)) {
                return err(*pos, format!("'{name}' is both a method and an attribute of '{}'", def.name));
            }
        }
    }

    let defines = |id: usize, name: &str| functions.contains_key(&format!("{}.{name}", classes[id].0.name));
    let root = |id| ancestors(id).last();
    let related_defines = |id: usize, name: &str| (0..classes.len()).any(|c| root(c) == root(id) && defines(c, name));
    let mut fields = Vec::new();
    let mut result: Vec<ClassData> = Vec::new();
    for (id, (def, pos, parent, variables)) in classes.iter().enumerate() {
        let parent = parent.map(|parent| result[parent].info);
        let mut layout = parent.map_or(Vec::new(), |parent| parent.0.fields.clone());
        for name in &own[id] {
            let hidden = if pos.line == 0 { exceptions::hidden_fields(&def.name) } else { &[] };
            let ty = hidden.iter().find(|(hidden, _)| hidden == name).map_or(Type::Unknown, |(_, ty)| *ty);
            layout.push((name.clone(), fields.len()));
            fields.push(FieldInfo { owner: id, ty, checked: false });
        }
        if layout.len() > 64 {
            return err(*pos, "objects can have at most 64 attributes");
        }
        let info = Class(Box::leak(Box::new(ClassInfo {
            id,
            name: def.name.clone(),
            parent,
            fields: layout,
            has_hooks: HOOKS.iter().any(|(name, _)| related_defines(id, name)),
            has_equality: related_defines(id, "__eq__"),
            is_ordered: ancestors(id).any(|c| defines(c, "__lt__") || defines(c, "__gt__")),
            is_exception: ancestors(id).any(|c| {
                let (def, pos, ..) = &classes[c];
                pos.line == 0 && def.name.trim_start_matches('@') == "BaseException"
            }),
        })));
        result.push(ClassData { info, def, pos: *pos, variables: variables.clone(), created: pos.line == 0 });
    }
    for class in &result {
        let (assigned, _) = initialized(&result, functions, class.info);
        for (name, id) in &class.info.0.fields {
            let hidden = result[fields[*id].owner].pos.line == 0;
            fields[*id].checked |= !hidden && !assigned.contains(name);
        }
    }
    Ok((result, fields))
}

/// Collects the names of attributes that statements assign, except for those of
/// classes themselves.
fn attribute_targets(body: &[ast::Stmt], is_class: &impl Fn(&str) -> bool, out: &mut HashSet<String>) {
    fn target(object: &ast::Expr, name: &str, is_class: &impl Fn(&str) -> bool, out: &mut HashSet<String>) {
        if !matches!(&object.kind, ast::ExprKind::Name(object) if is_class(object)) {
            out.insert(name.to_string());
        }
    }
    fn unpack(expr: &ast::Expr, is_class: &impl Fn(&str) -> bool, out: &mut HashSet<String>) {
        match &expr.kind {
            ast::ExprKind::Attribute { object, name } => target(object, name, is_class, out),
            ast::ExprKind::Tuple(targets) | ast::ExprKind::Chain(targets) => {
                targets.iter().for_each(|expr| unpack(expr, is_class, out));
            }
            ast::ExprKind::Starred(target) => unpack(target, is_class, out),
            _ => {}
        }
    }
    for stmt in body {
        match &stmt.kind {
            ast::StmtKind::AssignAttribute { object, name, .. }
            | ast::StmtKind::AugAssignAttribute { object, name, .. } => target(object, name, is_class, out),
            ast::StmtKind::Unpack { target, .. } | ast::StmtKind::For { target, .. } => unpack(target, is_class, out),
            ast::StmtKind::With { target: Some(target), .. } => unpack(target, is_class, out),
            ast::StmtKind::FunctionDef(def) => attribute_targets(&def.body, is_class, out),
            ast::StmtKind::ClassDef(def) => attribute_targets(&def.body, is_class, out),
            _ => {}
        }
        stmt.parts().1.into_iter().for_each(|block| attribute_targets(block, is_class, out));
    }
}

/// The attribute that an expression names, if it is one of `receiver`.
fn own_attribute<'e>(receiver: &str, expr: &'e ast::Expr) -> Option<&'e str> {
    match &expr.kind {
        ast::ExprKind::Attribute { object, name } => {
            matches!(&object.kind, ast::ExprKind::Name(object) if object == receiver).then_some(name)
        }
        _ => None,
    }
}

impl Mentions {
    fn block(&mut self, receiver: &str, body: &[ast::Stmt]) {
        for stmt in body {
            match &stmt.kind {
                ast::StmtKind::AssignAttribute { object, name, .. }
                | ast::StmtKind::AugAssignAttribute { object, name, .. } => {
                    if matches!(&object.kind, ast::ExprKind::Name(object) if object == receiver) {
                        self.assign(name);
                    }
                }
                ast::StmtKind::Unpack { target, .. }
                | ast::StmtKind::For { target, .. }
                | ast::StmtKind::With { target: Some(target), .. } => {
                    self.target(receiver, target);
                }
                ast::StmtKind::FunctionDef(def) => self.block(receiver, &def.body),
                _ => {}
            }
            let (exprs, blocks) = stmt.parts();
            exprs.into_iter().for_each(|expr| self.expr(receiver, expr));
            blocks.into_iter().for_each(|block| self.block(receiver, block));
        }
    }

    fn assign(&mut self, name: &str) {
        if !self.assigned.iter().any(|known| known == name) {
            self.assigned.push(name.to_string());
        }
    }

    fn target(&mut self, receiver: &str, target: &ast::Expr) {
        match (own_attribute(receiver, target), &target.kind) {
            (Some(name), _) => self.assign(name),
            (_, ast::ExprKind::Tuple(targets) | ast::ExprKind::Chain(targets)) => {
                targets.iter().for_each(|target| self.target(receiver, target));
            }
            (_, ast::ExprKind::Starred(target)) => self.target(receiver, target),
            _ => self.expr(receiver, target),
        }
    }

    fn expr(&mut self, receiver: &str, expr: &ast::Expr) {
        if let Some(name) = own_attribute(receiver, expr) {
            self.read.insert(name.to_string());
        }
        expr.children().into_iter().for_each(|child| self.expr(receiver, child));
    }
}

/// The attributes that every new object of a class certainly has before
/// anything else can see it, and whether that is known up to the end of its
/// `__init__`.
fn initialized(classes: &[ClassData], functions: &Methods, class: Class) -> (HashSet<String>, bool) {
    let key = |class: Class| format!("{}.__init__", class.0.name);
    let Some(owner) = class.ancestors().find(|class| functions.contains_key(&key(*class))) else {
        return (HashSet::new(), true);
    };
    let def = functions[&key(owner)].def;
    let mut assigned = HashSet::new();
    let scan = Initializer { classes, functions, owner, receiver: &def.params[0].name };
    let complete = scan.block(&def.body, &mut assigned);
    (assigned, complete)
}

struct Initializer<'a, 'b> {
    classes: &'b [ClassData<'a>],
    functions: &'b Methods<'a>,
    owner: Class,
    receiver: &'b str,
}

impl Initializer<'_, '_> {
    /// Collects what is certainly assigned. Stops with `false` at anything that
    /// may use the unfinished object or leave the method.
    fn block(&self, body: &[ast::Stmt], assigned: &mut HashSet<String>) -> bool {
        body.iter().all(|stmt| self.statement(stmt, assigned))
    }

    fn statement(&self, stmt: &ast::Stmt, assigned: &mut HashSet<String>) -> bool {
        use ast::StmtKind::*;
        if let Expr(expr) = &stmt.kind {
            if let Some(result) = self.parent_call(expr, assigned) {
                return result;
            }
        }
        if let AssignAttribute { object, name, value, .. } = &stmt.kind {
            if matches!(&object.kind, ast::ExprKind::Name(object) if object == self.receiver) {
                return self.harmless(value, assigned) && {
                    assigned.insert(name.clone());
                    true
                };
            }
        }
        let (exprs, _) = stmt.parts();
        if !exprs.into_iter().all(|expr| self.harmless(expr, assigned)) {
            return false;
        }
        match &stmt.kind {
            // The function may use the object as soon as it exists.
            Return(_) | FunctionDef(_) => false,
            Assign { name, .. } | AugAssign { name, .. } => name != self.receiver,
            Unpack { target, .. } => self.target(target, assigned),
            If { body, else_body, .. } => {
                let (mut a, mut b) = (assigned.clone(), assigned.clone());
                let complete = [self.block(body, &mut a), self.block(else_body, &mut b)];
                // Nobody gets to see the object after a `raise`.
                let raises = |body: &[ast::Stmt]| matches!(body.last().map(|stmt| &stmt.kind), Some(Raise { .. }));
                assigned.extend(match (raises(body), raises(else_body)) {
                    (true, false) => b,
                    (false, true) => a,
                    _ => a.intersection(&b).cloned().collect(),
                });
                complete == [true, true]
            }
            For { target, body, else_body, .. } => {
                self.target(target, assigned)
                    && self.block(body, &mut assigned.clone())
                    && self.block(else_body, &mut assigned.clone())
            }
            While { body, else_body, .. } => {
                self.block(body, &mut assigned.clone()) && self.block(else_body, &mut assigned.clone())
            }
            Try { .. } => stmt.parts().1.into_iter().all(|block| self.block(block, &mut assigned.clone())),
            With { target, body, .. } => {
                target.as_ref().map_or(true, |target| self.target(target, &mut assigned.clone()))
                    && self.block(body, &mut assigned.clone())
            }
            _ => true,
        }
    }

    fn target(&self, target: &ast::Expr, assigned: &mut HashSet<String>) -> bool {
        if let Some(name) = own_attribute(self.receiver, target) {
            assigned.insert(name.to_string());
            return true;
        }
        match &target.kind {
            ast::ExprKind::Name(name) => name != self.receiver,
            ast::ExprKind::Tuple(targets) | ast::ExprKind::Chain(targets) => {
                targets.iter().all(|target| self.target(target, assigned))
            }
            ast::ExprKind::Starred(target) => self.target(target, assigned),
            _ => self.harmless(target, assigned),
        }
    }

    /// Whether the unfinished object is only used to read attributes it has.
    fn harmless(&self, expr: &ast::Expr, assigned: &HashSet<String>) -> bool {
        match own_attribute(self.receiver, expr) {
            Some(name) => assigned.contains(name),
            None if matches!(&expr.kind, ast::ExprKind::Name(name) | ast::ExprKind::Named { name, .. }
                if name == self.receiver) => false,
            None => expr.children().into_iter().all(|child| self.harmless(child, assigned)),
        }
    }

    /// Handles `super().__init__(...)`.
    fn parent_call(&self, expr: &ast::Expr, assigned: &mut HashSet<String>) -> Option<bool> {
        let ast::ExprKind::MethodCall { object, method, args, keywords } = &expr.kind else { return None };
        if method != "__init__" || !matches!(&object.kind, ast::ExprKind::Call { function, .. } if function == "super") {
            return None;
        }
        if !args.iter().chain(keywords.iter().map(|(_, arg)| arg)).all(|arg| self.harmless(arg, assigned)) {
            return Some(false);
        }
        let Some(parent) = self.owner.0.parent else { return Some(true) };
        let (names, complete) = initialized(self.classes, self.functions, parent);
        assigned.extend(names);
        Some(complete)
    }
}

impl<'a> Analyzer<'a> {
    /// The class that a name refers to, unless a variable hides it.
    pub(super) fn class_named(&self, cx: &Context, name: &str) -> Option<Class> {
        if cx.scoped(name) != name || self.is_local(cx, name) {
            return None;
        }
        self.classes.iter().find(|class| class.info.0.name == name).map(|class| class.info)
    }

    /// The class and its subclasses.
    fn family(&self, class: Class) -> Vec<Class> {
        self.classes.iter().map(|c| c.info).filter(|c| c.is_a(class)).collect()
    }

    /// The class that defines the method that objects of `class` have.
    pub(super) fn find_method(&self, class: Class, name: &str) -> Option<Class> {
        class.ancestors().find(|class| self.functions.contains_key(&format!("{}.{name}", class.0.name)))
    }

    /// The definitions of a method in a class and its subclasses.
    pub(super) fn methods_named<'s>(&'s self, class: Class, name: &'s str) -> impl Iterator<Item = &'s ast::FunctionDef> {
        let owners = self.family(class).into_iter().filter_map(move |class| self.find_method(class, name));
        owners.map(move |owner| self.functions[&format!("{}.{name}", owner.0.name)].def)
    }

    /// Makes sure that objects of a class, or of subclasses, have a method.
    pub(super) fn method_of(&self, class: Class, name: &str, pos: Pos) -> Result<()> {
        if self.family(class).into_iter().any(|class| self.find_method(class, name).is_some()) {
            return Ok(());
        }
        let what = if self.family(class).into_iter().any(|class| class.field(name).is_some()) {
            format!("'{name}' is an attribute of '{}', not a method", class.0.name)
        } else {
            format!("'{}' has no method '{name}'", class.0.name)
        };
        err(pos, what)
    }

    /// Whether objects of a class, or of subclasses, have an attribute.
    pub(super) fn has_field(&self, class: Class, name: &str) -> bool {
        self.family(class).into_iter().any(|class| class.field(name).is_some())
    }

    /// The name of the class variable that objects of `class` see.
    fn find_variable(&self, class: Class, name: &str) -> Option<String> {
        let owner = class.ancestors().find(|class| self.classes[class.0.id].variables.contains(name))?;
        Some(format!("{}.{name}", owner.0.name))
    }

    /// Resolves `Class.name`. `None` if `object` is not a class.
    pub(super) fn class_variable(
        &self,
        cx: &Context,
        object: &ast::Expr,
        name: &str,
        assigned: bool,
    ) -> Result<Option<String>> {
        let ast::ExprKind::Name(object_name) = &object.kind else { return Ok(None) };
        let Some(class) = self.class_named(cx, object_name) else { return Ok(None) };
        let own = self.classes[class.0.id].variables.contains(name);
        match self.find_variable(class, name) {
            Some(variable) if own || !assigned => Ok(Some(variable)),
            _ if assigned => {
                err(object.pos, format!("'{object_name}' has no class variable '{name}'; assign it in the class body first"))
            }
            _ => err(object.pos, format!("class '{object_name}' has no variable '{name}'")),
        }
    }

    /// Types the class variables of a class, in order.
    pub(super) fn class_body(&mut self, cx: &mut Context, def: &ast::ClassDef, out: &mut Vec<Stmt>) -> Result<()> {
        let scopes = cx.scopes.len();
        for stmt in &def.body {
            if let ast::StmtKind::FunctionDef(method) = &stmt.kind {
                self.defaults(cx, &format!("{}.{}", def.name, method.name), method, out)?;
            } else if let ast::StmtKind::Assign { name, annotation, value } = &stmt.kind {
                let mut value = self.expr(cx, value)?;
                self.declare(cx, annotation.as_ref(), &mut value);
                let variable = format!("{}.{name}", def.name);
                out.push(Stmt::Assign { var: self.assign_value(cx, &variable, &mut value, stmt.pos)?, value });
                // Later assignments can use the plain name.
                cx.scopes.push((name.clone(), variable));
            }
        }
        cx.scopes.truncate(scopes);
        cx.defined.insert(def.name.clone());
        Ok(())
    }

    // ---- Attributes ----

    /// Whether an expression is the unchanged `self` of a method.
    fn is_receiver(&self, cx: &Context, object: &Expr) -> bool {
        let ExprKind::Load { var: VarRef::Local(0), .. } = object.kind else { return false };
        let name = &self.instances[cx.instance].name;
        if !name.contains('.') {
            return false;
        }
        let def = self.functions[name.as_str()].def;
        let mut assigned = HashSet::new();
        assigned_names(&def.body, &mut assigned);
        !assigned.contains(&def.params[0].name)
    }

    /// Makes sure at run time that an object is not None.
    fn not_none(&self, cx: &Context, object: Expr, name: &str) -> Expr {
        if self.is_receiver(cx, &object) || matches!(object.kind, ExprKind::New { .. }) {
            return object;
        }
        let (ty, pos) = (object.ty, object.pos);
        Expr { kind: ExprKind::Require { object: Box::new(object), name: name.to_string(), classes: None }, ty, pos }
    }

    /// If only one subclass has an attribute, using it on an object that may be
    /// of another class is fine as long as the object has it at run time.
    fn narrow(&self, object: Expr, class: Class, name: &str) -> Result<(Expr, Class)> {
        let own = self.classes.iter().map(|c| c.info).find(|c| c.is_a(class) && c.field(name).is_some());
        if class.field(name).is_some() || self.find_variable(class, name).is_some() {
            return Ok((object, class));
        }
        let Some(first) = own else { return Ok((object, class)) };
        let id = first.field(name).unwrap().id;
        let having = self.family(class).into_iter().filter(|c| c.field(name).is_some());
        if having.clone().any(|c| c.field(name).unwrap().id != id) {
            let message = format!("several subclasses of '{}' have an attribute '{name}'; assign it in '{}' too", class.0.name, class.0.name);
            return err(object.pos, message);
        }
        let owner = self.classes[self.fields[id].owner].info;
        let (pos, ty) = (object.pos, Type::Class(owner));
        let classes = Some(having.map(|c| c.0.id).collect());
        Ok((Expr { kind: ExprKind::Require { object: Box::new(object), name: name.to_string(), classes }, ty, pos }, owner))
    }

    /// Types `object.name`.
    pub(super) fn attribute(&mut self, cx: &mut Context, object: &ast::Expr, name: &str, pos: Pos) -> Result<Expr> {
        let object = self.expr(cx, object)?;
        self.attribute_of(cx, object, name, pos)
    }

    pub(super) fn attribute_of(&mut self, cx: &mut Context, mut object: Expr, name: &str, pos: Pos) -> Result<Expr> {
        self.soften(&mut object);
        let class = match object.ty {
            Type::Class(class) => class,
            Type::Function(_) if name == "__name__" => {
                return Ok(Expr { kind: ExprKind::FunctionName(Box::new(object)), ty: Type::Str, pos });
            }
            Type::List(_) | Type::Dict(..) | Type::Str => return self.bound_method(cx, object, name, pos),
            Type::Unknown => return Ok(Expr { kind: ExprKind::None, ty: Type::Unknown, pos }),
            Type::None => return err(pos, format!("this is always None, which has no attribute '{name}'")),
            ty => return err(pos, format!("{ty} has no attribute '{name}'")),
        };
        let (object, class) = self.narrow(object, class, name)?;
        let field = class.field(name);
        let mut ty = Type::Unknown;
        let mut found = Vec::new();
        if let Some(field) = field {
            ty = self.fields[field.id].ty;
        }
        if field.map_or(true, |field| self.fields[field.id].checked) {
            // Objects of each class see their own class variable.
            let mut variables: Vec<(String, Vec<usize>)> = Vec::new();
            for class in self.family(class) {
                let Some(variable) = self.find_variable(class, name) else { continue };
                match variables.iter_mut().find(|(known, _)| *known == variable) {
                    Some((_, classes)) => classes.push(class.0.id),
                    None => variables.push((variable, vec![class.0.id])),
                }
            }
            for (variable, classes) in variables {
                let value = self.load(cx, &variable, pos)?;
                let Some(merged) = ty.merge(value.ty) else {
                    return err(pos, format!("the attribute '{name}' is {ty}, but '{variable}' is {}", value.ty));
                };
                ty = merged;
                found.push((classes, value));
            }
        }
        if field.is_none() && found.is_empty() {
            if self.method_of(class, name, pos).is_ok() {
                let object = self.not_none(cx, object, name);
                return self.bound_method(cx, object, name, pos);
            }
            let message = format!("'{}' has no attribute '{name}'; a method such as __init__ must assign it", class.0.name);
            return err(pos, message);
        }
        if self.strict && ty == Type::Unknown {
            let owner = field.map_or(class, |field| self.classes[self.fields[field.id].owner].info);
            let created = self.family(owner).iter().any(|class| self.classes[class.0.id].created);
            let reason = if created { "nothing assigns it" } else { "no object that has it is ever created" };
            return err(pos, format!("cannot infer the type of the attribute '{name}', because {reason}"));
        }
        let object = Box::new(self.not_none(cx, object, name));
        let mut result = Expr { ty, pos, kind: ExprKind::Attribute { object, name: name.to_string(), field, defaults: found } };
        if let ExprKind::Attribute { defaults, .. } = &mut result.kind {
            defaults.iter_mut().for_each(|(_, value)| self.refine(cx, value, ty));
        }
        Ok(result)
    }

    pub(super) fn assign_field(&mut self, id: usize, name: &str, ty: Type, pos: Pos) -> Result<()> {
        let field = &mut self.fields[id];
        let Some(merged) = field.ty.merge(ty) else {
            let hint = if (field.ty, ty) == (Type::Int, Type::Float) { "; start it as a float, such as 0.0" } else { "" };
            return err(pos, format!("cannot assign {ty} to the attribute '{name}', which is {}{hint}", field.ty));
        };
        self.changed |= merged != field.ty;
        field.ty = merged;
        Ok(())
    }

    /// Types the target `object.name`, which gets a value of type `ty`. No field
    /// is returned while the type of the object is unknown.
    pub(super) fn attribute_target(
        &mut self,
        cx: &mut Context,
        object: &ast::Expr,
        name: &str,
        ty: Type,
        pos: Pos,
    ) -> Result<(Expr, Option<Field>)> {
        let mut object = self.expr(cx, object)?;
        self.soften(&mut object);
        let class = match object.ty {
            Type::Class(class) => class,
            Type::Unknown => return Ok((object, None)),
            Type::None => return err(pos, format!("this is always None, which has no attribute '{name}'")),
            ty => return err(pos, format!("{ty} has no attribute '{name}'")),
        };
        let (object, class) = self.narrow(object, class, name)?;
        let Some(field) = class.field(name) else {
            return err(pos, format!("'{}' has no attribute '{name}'; a method such as __init__ must assign it", class.0.name));
        };
        self.assign_field(field.id, name, ty, pos)?;
        Ok((self.not_none(cx, object, name), Some(field)))
    }

    /// Makes sure that `target` can be changed with `+=` and the like.
    pub(super) fn updatable(&self, target: &Expr, name: &str) -> Result<()> {
        if self.strict && matches!(target.kind, ExprKind::Attribute { field: None, .. }) {
            return err(target.pos, format!("'{name}' is a class variable; change it with 'Class.{name}'"));
        }
        Ok(())
    }

    // ---- Calls ----

    /// Types `object.name(...)`. Of the object and the arguments, in that order,
    /// the one at `first` is evaluated before the others.
    pub(super) fn invoke(
        &mut self,
        cx: &Context,
        object: Expr,
        name: &str,
        given: Given,
        first: usize,
        pos: Pos,
    ) -> Result<Expr> {
        let Type::Class(class) = object.ty else { unreachable!("checked by the caller") };
        self.method_of(class, name, pos)?;
        let mut owners: Vec<(Class, Vec<usize>)> = Vec::new();
        let mut complete = true;
        for class in self.family(class) {
            if !self.classes[class.0.id].created {
                continue;
            }
            match self.find_method(class, name) {
                None => complete = false,
                Some(owner) => match owners.iter_mut().find(|(known, _)| *known == owner) {
                    Some((_, classes)) => classes.push(class.0.id),
                    None => owners.push((owner, vec![class.0.id])),
                },
            }
        }
        if owners.is_empty() {
            // Nothing creates such objects (yet), so this never runs.
            owners.extend(self.find_method(class, name).map(|owner| (owner, Vec::new())));
        }
        let given = given.with_object(self.not_none(cx, object, name), first);
        self.call_targets(cx, name, owners, complete, given, pos)
    }

    fn call_targets(
        &mut self,
        cx: &Context,
        name: &str,
        owners: Vec<(Class, Vec<usize>)>,
        complete: bool,
        mut given: Given,
        pos: Pos,
    ) -> Result<Expr> {
        let mut ty = Type::Unknown;
        let mut targets = Vec::new();
        let mut returns = false;
        for (owner, classes) in owners {
            let key = format!("{}.{name}", owner.0.name);
            let mut passed = self.match_arguments(cx, &key, &mut given, 0, pos)?;
            let mut types = self.passed_types(&key, &passed, &given.values, pos)?;
            types[0] = Type::Class(owner);
            let Some(function) = self.specialize(&key, types, pos)? else { continue };
            self.pass(cx, function, &mut passed, &mut given.values);
            if self.instances[function].never_returns {
                targets.push((classes, Target { function, passed }));
                continue;
            }
            returns = true;
            let ret = self.instances[function].ret;
            let Some(merged) = ty.merge(ret) else {
                return err(pos, format!("the methods '{name}' of different classes return {ty} and {ret}"));
            };
            ty = merged;
            targets.push((classes, Target { function, passed }));
        }
        if !returns && !targets.is_empty() {
            ty = Type::None;
        }
        if self.strict && ty == Type::Unknown {
            return err(pos, format!("cannot infer what the method '{name}' returns"));
        }
        let mut call = Expr {
            kind: ExprKind::Invoke { name: name.to_string(), targets, complete, args: given.values, object: given.positional[0] },
            ty: Type::Unknown,
            pos,
        };
        call.ty = ty;
        if let (true, ExprKind::Invoke { targets, .. }) = (ty.is_heap(), &call.kind) {
            // All methods must agree on what is in containers.
            if !ty.is_nullable() {
                for (_, target) in targets {
                    let instance = &mut self.instances[target.function];
                    if instance.never_returns {
                        continue;
                    }
                    self.changed |= instance.ret != ty;
                    instance.ret = ty;
                }
            }
        }
        Ok(call)
    }

    /// Handles `super().name(...)` and `Class.name(object, ...)`. `None` if
    /// `object` is something else.
    pub(super) fn class_call(
        &mut self,
        cx: &mut Context,
        object: &ast::Expr,
        name: &str,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Option<Expr>> {
        let is_super = matches!(&object.kind, ast::ExprKind::Call { function, args, .. }
            if function == "super" && args.is_empty() && !self.functions.contains_key("super"));
        if is_super {
            let function = self.instances[cx.instance].name.clone();
            let Some((class, _)) = function.split_once('.') else {
                return err(pos, "super() can only be used in a method");
            };
            let class = self.classes.iter().find(|c| c.info.0.name == class).expect("methods belong to classes").info;
            let owner = class.0.parent.and_then(|parent| self.find_method(parent, name));
            let Some(owner) = owner else {
                if name == "__init__" && class.0.is_exception {
                    let receiver = self.functions[function.as_str()].def.params[0].name.clone();
                    let object = self.load(cx, &receiver, pos)?;
                    let given = self.given(cx, args, keywords)?;
                    return self.init_exception(class, object, given, pos).map(Some);
                }
                if name == "__init__" && args.is_empty() && keywords.is_empty() {
                    return Ok(Some(Expr { kind: ExprKind::None, ty: Type::None, pos }));
                }
                return err(pos, format!("no base class of '{}' has a method '{name}'", class.0.name));
            };
            let receiver = self.functions[function.as_str()].def.params[0].name.clone();
            let receiver = self.load(cx, &receiver, pos)?;
            let Some(given) = self.given(cx, args, keywords)? else {
                return Ok(Some(Expr { kind: ExprKind::None, ty: Type::Unknown, pos }));
            };
            let given = given.with_object(receiver, 0);
            return self.call_targets(cx, name, vec![(owner, Vec::new())], true, given, pos).map(Some);
        }
        let ast::ExprKind::Name(class) = &object.kind else { return Ok(None) };
        if self.builtin_type(cx, object).is_some() {
            // str.upper(x) is x.upper().
            let Some((object, args)) = args.split_first() else {
                return err(pos, format!("'{class}.{name}' needs an object as its first argument"));
            };
            return self.method(cx, object, name, args, keywords, pos).map(Some);
        }
        let Some(class) = self.class_named(cx, class) else { return Ok(None) };
        if let (None, Some(variable)) = (self.find_method(class, name), self.find_variable(class, name)) {
            let callee = self.load(cx, &variable, pos)?;
            return self.call_with(cx, callee, args, keywords, pos).map(Some);
        }
        let owner = match self.find_method(class, name) {
            Some(owner) => owner,
            None if name == "__init__" && class.0.is_exception => class,
            None => return err(pos, format!("'{}' has no method '{name}'", class.0.name)),
        };
        let Some((object, args)) = args.split_first() else {
            return err(pos, format!("'{}.{name}' needs an object of the class as its first argument", class.0.name));
        };
        let object = self.expr(cx, object)?;
        let Some(given) = self.given(cx, args, keywords)? else {
            return Ok(Some(Expr { kind: ExprKind::None, ty: Type::Unknown, pos }));
        };
        match Some(object.ty) {
            Some(Type::Class(actual)) if actual.is_a(owner) => {}
            Some(Type::Unknown) => return Ok(Some(Expr { kind: ExprKind::None, ty: Type::Unknown, pos })),
            _ => return err(pos, format!("'{}.{name}' needs an object of the class as its first argument", class.0.name)),
        }
        let object = self.not_none(cx, object, name);
        if self.find_method(class, name).is_none() {
            return self.init_exception(class, object, Some(given), pos).map(Some);
        }
        let given = given.with_object(object, 0);
        self.call_targets(cx, name, vec![(owner, Vec::new())], true, given, pos).map(Some)
    }

    /// Types `Class(...)`.
    pub(super) fn construct(
        &mut self,
        cx: &mut Context,
        class: Class,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Expr> {
        let name = &class.0.name;
        if cx.instance == 0 && !cx.defined.contains(name) {
            return err(pos, format!("'{name}' is used before it is defined"));
        }
        let given = self.given(cx, args, keywords)?;
        let data = &mut self.classes[class.0.id];
        self.changed |= !data.created;
        data.created = true;
        let ty = Type::Class(class);
        let Some(mut given) = given else {
            return Ok(Expr { kind: ExprKind::New { class: class.0.id, init: None, args: Vec::new(), positional: 0 }, ty, pos });
        };
        if class.0.is_exception {
            self.known_arguments(&given, pos)?;
        }
        let mut init = None;
        if let Some(owner) = self.find_method(class, "__init__") {
            let key = format!("{}.__init__", owner.0.name);
            // The object itself is not among the arguments.
            let mut passed = self.match_arguments(cx, &key, &mut given, 1, pos)?;
            let mut types = vec![Type::Class(owner)];
            types.extend(self.passed_types(&key, &passed, &given.values, pos)?);
            if let Some(function) = self.specialize(&key, types, pos)? {
                self.pass(cx, function, &mut passed, &mut given.values);
                if !matches!(self.instances[function].ret, Type::None | Type::Unknown) {
                    return err(pos, format!("'{}.__init__' must not return a value", owner.0.name));
                }
                init = Some((function, passed));
            }
        } else if class.0.is_exception {
            self.exception_arguments(class, &given, pos)?;
        } else if !given.values.is_empty() {
            return err(pos, format!("'{name}' takes no arguments, because it has no __init__"));
        }
        let positional = given.positional.len();
        Ok(Expr { kind: ExprKind::New { class: class.0.id, init, args: given.values, positional }, ty, pos })
    }

    /// Types an arithmetic operator of which one operand is an object.
    pub(super) fn operator(&mut self, cx: &Context, left: Expr, op: BinaryOp, right: Expr, pos: Pos) -> Result<Expr> {
        let name = match op {
            BinaryOp::Add => "add",
            BinaryOp::Sub => "sub",
            BinaryOp::Mul => "mul",
            BinaryOp::Div => "truediv",
            BinaryOp::FloorDiv => "floordiv",
            BinaryOp::Mod => "mod",
            BinaryOp::Pow => "pow",
            BinaryOp::BitAnd => "and",
            BinaryOp::BitOr => "or",
            BinaryOp::BitXor => "xor",
            BinaryOp::Shl => "lshift",
            BinaryOp::Shr => "rshift",
        };
        let has = |ty: Type, name: &str| match ty {
            Type::Class(class) => self.family(class).into_iter().any(|class| self.find_method(class, name).is_some()),
            _ => false,
        };
        let (direct, reflected) = (format!("__{name}__"), format!("__r{name}__"));
        if let (Type::Class(a), Type::Class(b)) = (left.ty, right.ty) {
            // Python prefers the reflected method of a subclass.
            let overrides = |class: &Class| *class != a && self.find_method(*class, &reflected) == Some(*class);
            if has(left.ty, &direct) && a.ancestors().last() == b.ancestors().last() {
                let base = self.find_method(a, &reflected);
                if let Some(class) = self.family(b).iter().find(|class| overrides(class) && Some(**class) != base) {
                    let message = format!("'{reflected}' in '{}' for objects of related classes is not supported yet", class.0.name);
                    return err(pos, message);
                }
            }
        }
        if has(left.ty, &direct) {
            return self.invoke(cx, left, &direct, Given::plain(vec![right]), 0, pos);
        }
        if left.ty == Type::Unknown || (left.ty == Type::None && !self.strict) {
            return Ok(Expr { kind: ExprKind::None, ty: Type::Unknown, pos });
        }
        if has(right.ty, &reflected) {
            return self.invoke(cx, right, &reflected, Given::plain(vec![left]), 1, pos);
        }
        err(pos, format!("unsupported operand types for {}: {} and {}", op.symbol(), left.ty, right.ty))
    }

    /// Checks that `a op b` works for objects of two classes.
    pub(super) fn comparable(&self, a: Class, op: ast::CompareOp, b: Class, pos: Pos) -> Result<()> {
        let (name, reflected) = match op {
            // Without __eq__, objects are only equal to themselves.
            ast::CompareOp::Eq | ast::CompareOp::Ne => return Ok(()),
            ast::CompareOp::Lt => ("__lt__", "__gt__"),
            ast::CompareOp::Le => ("__le__", "__ge__"),
            ast::CompareOp::Gt => ("__gt__", "__lt__"),
            ast::CompareOp::Ge => ("__ge__", "__le__"),
        };
        if self.method_of(a, name, pos).is_ok() || self.method_of(b, reflected, pos).is_ok() {
            return Ok(());
        }
        err(pos, format!("cannot compare {} with {}, because '{name}' is not defined", a.0.name, b.0.name))
    }

    pub(super) fn is_instance(&mut self, cx: &mut Context, args: &[ast::Expr], pos: Pos) -> Result<Expr> {
        let [object, wanted] = args else { return err(pos, "isinstance() takes a value and a class") };
        let object = Box::new(self.expr(cx, object)?);
        let wanted = if let ast::ExprKind::Tuple(items) = &wanted.kind { &items[..] } else { std::slice::from_ref(wanted) };
        let (mut classes, mut otherwise) = (BTreeSet::new(), false);
        for item in wanted {
            let ast::ExprKind::Name(name) = &item.kind else { return err(item.pos, "expected the name of a class") };
            if let Some(class) = self.class_named(cx, name) {
                classes.extend(self.family(class).into_iter().map(|class| class.0.id));
                continue;
            }
            otherwise |= match (name.as_str(), object.ty) {
                ("int", ty) => matches!(ty, Type::Int | Type::Bool),
                ("float", ty) => ty == Type::Float,
                ("bool", ty) => ty == Type::Bool,
                ("str", ty) => ty == Type::Str,
                ("list", ty) => matches!(ty, Type::List(_)),
                ("dict", ty) => matches!(ty, Type::Dict(..)),
                ("tuple", ty) => matches!(ty, Type::Tuple(_)),
                _ => return err(item.pos, format!("'{name}' is not a class")),
            };
        }
        let kind = ExprKind::IsInstance { object, classes: classes.into_iter().collect(), otherwise };
        Ok(Expr { kind, ty: Type::Bool, pos })
    }

    /// Specializes the methods that the runtime calls, for every class that the
    /// program creates objects of.
    pub(super) fn class_hooks(&mut self) -> Result<()> {
        for id in 0..self.classes.len() {
            if !self.classes[id].created {
                continue;
            }
            for (index, (name, ret)) in HOOKS.iter().enumerate() {
                let Some(owner) = self.find_method(self.classes[id].info, name) else { continue };
                let key = format!("{}.{name}", owner.0.name);
                let pos = self.functions[&key].pos;
                let is_comparison = matches!(*name, "__eq__" | "__lt__" | "__le__" | "__gt__" | "__ge__");
                let mut types = vec![Type::Class(owner)];
                if is_comparison {
                    types.push(Type::Class(self.comparison_operand(owner, name)));
                }
                let Some(function) = self.specialize(&key, types, pos)? else { continue };
                let found = self.instances[function].ret;
                let returns = !self.instances[function].never_returns;
                if returns && found != *ret && (self.strict || found != Type::Unknown) {
                    return err(pos, format!("'{key}' must return {ret}, not {found}"));
                }
                self.hooks.insert((id, index), function);
            }
        }
        Ok(())
    }

    /// What a comparison method accepts as its second operand: objects of the
    /// topmost class that defines the method too.
    fn comparison_operand(&self, owner: Class, name: &str) -> Class {
        let defines = |class: &Class| self.functions.contains_key(&format!("{}.{name}", class.0.name));
        owner.ancestors().filter(defines).last().unwrap_or(owner)
    }

    pub(super) fn class_layouts(&self) -> Vec<ClassLayout> {
        let layout = |class: &ClassData| {
            let hook = |(index, (name, _)): (usize, &(&str, Type))| {
                let function = *self.hooks.get(&(class.info.0.id, index))?;
                let owner = self.find_method(class.info, name)?;
                Some((index, function, self.comparison_operand(owner, name).0.id))
            };
            ClassLayout { info: class.info, hooks: HOOKS.iter().enumerate().filter_map(hook).collect() }
        };
        self.classes.iter().map(layout).collect()
    }

    /// Reports code that was not checked, because nothing uses it.
    pub(super) fn class_warnings(&self) -> Vec<String> {
        let mut warnings = Vec::new();
        for class in self.classes.iter().filter(|class| class.pos.line != 0) {
            let name = &class.def.name;
            let family = self.family(class.info);
            if !family.iter().any(|class| self.classes[class.0.id].created) {
                warnings.push(format!(
                    "line {}: no object of class '{name}' is ever created, so its methods were not type-checked or compiled",
                    class.pos.line
                ));
                continue;
            }
            for stmt in &class.def.body {
                let ast::StmtKind::FunctionDef(method) = &stmt.kind else { continue };
                let key = format!("{name}.{}", method.name);
                let used = self.instances.iter().any(|instance| instance.name == key);
                let overridden = family.iter().any(|c| *c != class.info && self.find_method(*c, &method.name) == Some(*c));
                if !used && !overridden {
                    warnings.push(format!(
                        "line {}: method '{key}' is never called, so it was not type-checked or compiled",
                        stmt.pos.line
                    ));
                }
            }
        }
        warnings
    }
}
