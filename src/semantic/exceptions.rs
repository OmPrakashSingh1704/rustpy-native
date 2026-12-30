//! Exceptions: the builtin classes, and the statements that raise and handle
//! them.
//!
//! Exceptions are ordinary objects. Their classes are put in front of programs
//! that use them, at line 0, as if they were written there. The runtime finds
//! them by name when an operation fails.

use super::*;

/// The builtin classes with their base classes, which come first.
const CLASSES: &[(&str, Option<&str>)] = &[
    ("BaseException", None),
    ("SystemExit", Some("BaseException")),
    ("KeyboardInterrupt", Some("BaseException")),
    ("GeneratorExit", Some("BaseException")),
    ("Exception", Some("BaseException")),
    ("ArithmeticError", Some("Exception")),
    ("FloatingPointError", Some("ArithmeticError")),
    ("OverflowError", Some("ArithmeticError")),
    ("ZeroDivisionError", Some("ArithmeticError")),
    ("AssertionError", Some("Exception")),
    ("AttributeError", Some("Exception")),
    ("EOFError", Some("Exception")),
    ("ImportError", Some("Exception")),
    ("ModuleNotFoundError", Some("ImportError")),
    ("LookupError", Some("Exception")),
    ("IndexError", Some("LookupError")),
    ("KeyError", Some("LookupError")),
    ("MemoryError", Some("Exception")),
    ("NameError", Some("Exception")),
    ("UnboundLocalError", Some("NameError")),
    ("OSError", Some("Exception")),
    ("ConnectionError", Some("OSError")),
    ("FileExistsError", Some("OSError")),
    ("FileNotFoundError", Some("OSError")),
    ("IsADirectoryError", Some("OSError")),
    ("NotADirectoryError", Some("OSError")),
    ("PermissionError", Some("OSError")),
    ("TimeoutError", Some("OSError")),
    ("RuntimeError", Some("Exception")),
    ("NotImplementedError", Some("RuntimeError")),
    ("RecursionError", Some("RuntimeError")),
    ("StopIteration", Some("Exception")),
    ("TypeError", Some("Exception")),
    ("ValueError", Some("Exception")),
    ("UnicodeError", Some("ValueError")),
    ("UnicodeDecodeError", Some("UnicodeError")),
    ("UnicodeEncodeError", Some("UnicodeError")),
    // `return NotImplemented` raises this. No program can contain the name.
    ("@NotImplemented", Some("BaseException")),
];

/// What `__exit__` gets as its first argument. No program can contain the name.
const TYPE_CLASS: &str = "@type";

/// The attributes that every object of a builtin class has, in the order that
/// the runtime expects.
pub(super) fn hidden_fields(name: &str) -> &'static [(&'static str, Type)] {
    match name.trim_start_matches('@') {
        // What `str` gives, the arguments as `repr` shows them, and the line
        // where the exception was raised, or 0.
        "BaseException" => &[("@text", Type::Str), ("@args", Type::Str), ("@line", Type::Int)],
        "type" => &[("__name__", Type::Str), ("@text", Type::Str)],
        _ => &[],
    }
}

/// The variable for `as name` of an `except` block at `pos`.
pub(super) fn hidden_name(name: &str, pos: Pos) -> String {
    format!("{name}@{}:{}", pos.line, pos.col)
}

/// Whether any of the statements, or those inside them, satisfies `test`.
pub(super) fn any_statement(body: &[ast::Stmt], test: &impl Fn(&ast::Stmt) -> bool) -> bool {
    body.iter().any(|stmt| {
        let inner = match &stmt.kind {
            ast::StmtKind::FunctionDef(def) => any_statement(&def.body, test),
            ast::StmtKind::ClassDef(def) => any_statement(&def.body, test),
            _ => stmt.parts().1.into_iter().any(|block| any_statement(block, test)),
        };
        inner || test(stmt)
    })
}

/// Whether errors can be caught anywhere in the program. If not, a runtime
/// error can end it on the spot, and compiled code need not check for errors.
pub(super) fn catches(module: &ast::Module) -> bool {
    any_statement(&module.body, &|stmt| match &stmt.kind {
        ast::StmtKind::Try { .. } | ast::StmtKind::With { .. } => true,
        ast::StmtKind::ClassDef(def) => is_iterated(def),
        ast::StmtKind::Return(Some(value)) => gives_not_implemented(value),
        _ => false,
    })
}

/// Whether a returned expression can be `NotImplemented`.
pub(super) fn gives_not_implemented(value: &ast::Expr) -> bool {
    match &value.kind {
        ast::ExprKind::Name(name) => name == "NotImplemented",
        ast::ExprKind::Conditional { then_value, else_value, .. } => {
            gives_not_implemented(then_value) || gives_not_implemented(else_value)
        }
        _ => false,
    }
}

fn returns_not_implemented(body: &[ast::Stmt]) -> bool {
    any_statement(body, &|stmt| matches!(&stmt.kind, ast::StmtKind::Return(Some(value)) if gives_not_implemented(value)))
}

/// Whether loops can go through objects of a class until it raises an
/// exception.
fn is_iterated(def: &ast::ClassDef) -> bool {
    let has = |name: &str| def.body.iter().any(|stmt| matches!(&stmt.kind, ast::StmtKind::FunctionDef(def) if def.name == name));
    has("__next__") || (has("__getitem__") && !has("__iter__"))
}

/// Puts the builtin classes in front of a program that needs them.
pub(super) fn with_builtin_classes(module: &ast::Module) -> Option<ast::Module> {
    let is_builtin = |name: &str| name == "NotImplemented" || CLASSES.iter().any(|(known, _)| *known == name);
    fn mentions(expr: &ast::Expr, is_builtin: &impl Fn(&str) -> bool) -> bool {
        let named = match &expr.kind {
            ast::ExprKind::Name(name) | ast::ExprKind::Call { function: name, .. } => is_builtin(name),
            _ => false,
        };
        named || expr.children().into_iter().any(|child| mentions(child, is_builtin))
    }
    let needed = any_statement(&module.body, &|stmt| match &stmt.kind {
        ast::StmtKind::Raise { .. } | ast::StmtKind::Assert { .. } => true,
        ast::StmtKind::Try { .. } | ast::StmtKind::With { .. } => true,
        ast::StmtKind::ClassDef(def) => {
            let mut decorators = def.decorators.iter();
            is_iterated(def)
                || def.bases.iter().any(|(name, _)| is_builtin(name))
                || decorators.any(|expr| mentions(expr, &is_builtin))
        }
        ast::StmtKind::FunctionDef(def) => {
            let defaults = def.params.iter().filter_map(|param| param.default.as_ref());
            defaults.chain(&def.decorators).any(|expr| mentions(expr, &is_builtin))
        }
        _ => stmt.parts().0.into_iter().any(|expr| mentions(expr, &is_builtin)),
    }) || generators::may_suspend(module);
    if !needed {
        return None;
    }

    // A program can use the names for something else. The builtin class then
    // still exists, under a name that cannot be written.
    let mut taken = HashSet::new();
    assigned_names(&module.body, &mut taken);
    for stmt in &module.body {
        match &stmt.kind {
            ast::StmtKind::FunctionDef(def) => {
                taken.insert(def.name.clone());
                global_names(&def.body, &mut taken);
            }
            ast::StmtKind::ClassDef(def) => {
                taken.insert(def.name.clone());
            }
            _ => {}
        }
    }
    let name = |name: &str| if taken.contains(name) { format!("@{name}") } else { name.to_string() };
    let class = |(class, base): &(&str, Option<&str>)| ast::Stmt {
        kind: ast::StmtKind::ClassDef(ast::ClassDef {
            name: name(class),
            bases: base.iter().map(|base| (name(base), Pos::default())).collect(),
            made_base: None,
            body: Vec::new(),
            decorators: Vec::new(),
        }),
        pos: Pos::default(),
    };
    let mut body: Vec<_> = CLASSES.iter().chain([&(TYPE_CLASS, None)]).map(class).collect();
    body.extend(module.body.iter().cloned());
    Some(ast::Module { body })
}

/// Whether an `__exit__` method with this body never returns anything true.
fn never_suppresses(body: &[ast::Stmt]) -> bool {
    !any_statement(body, &|stmt| match &stmt.kind {
        ast::StmtKind::Return(Some(value)) => {
            !matches!(value.kind, ast::ExprKind::None | ast::ExprKind::Bool(false))
        }
        _ => false,
    })
}

impl Analyzer<'_> {
    pub(super) fn builtin_class(&self, name: &str) -> Class {
        let same = |known: &str| known.trim_start_matches('@') == name.trim_start_matches('@');
        let class = self.classes.iter().find(|class| class.pos.line == 0 && same(&class.info.0.name));
        class.expect("programs that need exceptions have the builtin classes").info
    }

    /// Exceptions show their arguments, so the number of them must be known.
    pub(super) fn known_arguments(&self, given: &Given, pos: Pos) -> Result<()> {
        if given.unpacks_list() {
            return err(pos, "cannot unpack a list into the arguments of an exception; unpack a tuple, or write them out");
        }
        Ok(())
    }

    /// Checks the arguments that the constructor of a builtin exception gets.
    pub(super) fn exception_arguments(&self, class: Class, given: &Given, pos: Pos) -> Result<()> {
        self.known_arguments(given, pos)?;
        if !given.named.is_empty() || given.unpacked.is_some() {
            return err(pos, format!("'{}' takes no arguments with names", class.0.name));
        }
        if given.values.len() > 1 && class.is_a(self.builtin_class("OSError")) {
            return err(pos, "an OSError with several arguments is not supported yet");
        }
        Ok(())
    }

    /// Types a call of the builtin constructor for an existing object.
    pub(super) fn init_exception(&self, class: Class, object: Expr, given: Option<Given>, pos: Pos) -> Result<Expr> {
        let Some(given) = given else {
            return Ok(Expr { kind: ExprKind::None, ty: Type::Unknown, pos });
        };
        self.exception_arguments(class, &given, pos)?;
        let kind = ExprKind::InitException { object: Box::new(object), args: given.values };
        Ok(Expr { kind, ty: Type::None, pos })
    }

    pub(super) fn raise(
        &mut self,
        cx: &mut Context,
        value: Option<&ast::Expr>,
        cause: Option<&ast::Expr>,
        pos: Pos,
    ) -> Result<Stmt> {
        let Some(value) = value else {
            if cx.handlers == 0 {
                return err(pos, "'raise' without an exception can only be used in an 'except' block");
            }
            cx.flow = None;
            return Ok(Stmt::Raise(None, pos));
        };
        let class = self.class_ref(cx, value);
        let mut value = match class {
            Some(class) => self.construct(cx, class, &[], &[], value.pos)?,
            None => self.expr(cx, value)?,
        };
        self.soften(&mut value);
        match value.ty {
            Type::Class(class) if class.0.is_exception => {}
            Type::Unknown => {}
            ty => return err(value.pos, format!("only exceptions can be raised, not {ty}")),
        }
        match cause.map(|cause| (&cause.kind, cause)) {
            None | Some((ast::ExprKind::None, _)) => {}
            // Tracebacks would show the cause, but there are none.
            Some((ast::ExprKind::Name(name), cause)) => {
                if self.class_named(cx, name).is_none() {
                    self.load(cx, name, cause.pos)?;
                }
            }
            Some((_, cause)) => return err(cause.pos, "only a name or None can follow 'from'"),
        }
        cx.flow = None;
        Ok(Stmt::Raise(Some(value), pos))
    }

    /// Types `return NotImplemented`. The operator that called the method catches
    /// the exception, see `with_fallback`.
    pub(super) fn decline(&mut self, cx: &mut Context, value: &ast::Expr, pos: Pos) -> Result<Stmt> {
        if let ast::ExprKind::Conditional { condition, then_value, else_value } = &value.kind {
            let give = |value: &ast::Expr| vec![ast::Stmt { kind: ast::StmtKind::Return(Some(value.clone())), pos }];
            let (body, else_body) = (give(then_value), give(else_value));
            let choice = ast::Stmt { kind: ast::StmtKind::If { condition: (**condition).clone(), body, else_body }, pos };
            let body = self.block(cx, &[choice])?;
            let condition = Expr { kind: ExprKind::Bool(true), ty: Type::Bool, pos };
            return Ok(Stmt::If { condition, body, else_body: Vec::new() });
        }
        let key = self.owner_key(cx.instance).to_string();
        let name = key.rsplit('.').next().unwrap_or_default();
        let source = self.functions.get(&key).filter(|source| source.class.is_some());
        let Some(source) = source.filter(|_| classes::can_decline(name)) else {
            return err(value.pos, "NotImplemented can only be returned by the methods for operators and comparisons");
        };
        let guards = |stmt: &ast::Stmt| match &stmt.kind {
            ast::StmtKind::Try { body, else_body, .. } => returns_not_implemented(body) || returns_not_implemented(else_body),
            ast::StmtKind::With { body, .. } => returns_not_implemented(body),
            _ => false,
        };
        if any_statement(&source.def.body, &guards) {
            return err(value.pos, "'return NotImplemented' in a 'try' or 'with' block is not supported yet");
        }
        self.instances[cx.instance].declines = true;
        let class = self.builtin_class("NotImplemented");
        let exception = ExprKind::New { class: class.0.id, init: None, args: Vec::new(), positional: 0, captures: Vec::new() };
        cx.flow = None;
        Ok(Stmt::Raise(Some(Expr { kind: exception, ty: Type::Class(class), pos }), pos))
    }

    /// `assert` is an `if` around a `raise`.
    pub(super) fn assert(
        &mut self,
        cx: &mut Context,
        condition: &ast::Expr,
        message: Option<&ast::Expr>,
        pos: Pos,
    ) -> Result<Stmt> {
        let condition = self.condition(cx, condition)?;
        let class = self.builtin_class("AssertionError");
        let error = self.construct(cx, class, message.map_or(&[], std::slice::from_ref), &[], pos)?;
        let condition = Expr { kind: ExprKind::Not(Box::new(condition)), ty: Type::Bool, pos };
        Ok(Stmt::If { condition, body: vec![Stmt::Raise(Some(error), pos)], else_body: Vec::new() })
    }

    pub(super) fn try_statement(
        &mut self,
        cx: &mut Context,
        body: &[ast::Stmt],
        handlers: &[ast::Handler],
        else_body: &[ast::Stmt],
        finally_body: &[ast::Stmt],
    ) -> Result<Stmt> {
        // An error can strike before the body has assigned anything.
        let before = cx.flow.clone();
        let (body_source, else_source) = (body, else_body);
        let body = self.nested_block(cx, body)?;
        let else_body = self.nested_block(cx, else_body)?;
        let mut after = cx.flow.take();
        let mut typed = Vec::new();
        // The last statements can also have deleted something.
        let before = without_deleted(before, body_source);
        let mut before_finally = without_deleted(before.clone(), else_source);
        for handler in handlers {
            before_finally = without_deleted(before_finally, &handler.body);
            cx.flow = before.clone();
            typed.push(self.handler(cx, handler)?);
            after = join(after, cx.flow.take());
        }
        cx.flow = before_finally;
        let after = without_deleted(after, finally_body);
        let finally_body = self.nested_block(cx, finally_body)?;
        cx.flow = match (after, cx.flow.take()) {
            (Some(after), Some(finally)) => Some(after.into_iter().chain(finally).collect()),
            _ => None,
        };
        Ok(Stmt::Try { body, handlers: typed, else_body, finally_body })
    }

    fn handler(&mut self, cx: &mut Context, handler: &ast::Handler) -> Result<Handler> {
        let mut ty = Type::Unknown;
        let classes = handler.classes.as_ref().map(|names| {
            let class = |(name, pos): &(String, Pos)| match self.class_named(cx, name) {
                Some(class) if cx.instance == 0 && !cx.defined.contains(&class.0.name) => {
                    err(*pos, format!("'{name}' is used before it is defined"))
                }
                Some(class) if class.0.is_exception => {
                    ty = ty.merge(Type::Class(class)).expect("exceptions have a common base class");
                    Ok(class.0.id)
                }
                _ => err(*pos, format!("'{name}' is not an exception class")),
            };
            names.iter().map(class).collect::<Result<Vec<_>>>()
        });
        let classes = classes.transpose()?;
        let scopes = cx.scopes.len();
        let mut var = None;
        if let Some(name) = &handler.name {
            // Every handler has a variable of its own, so that the variables
            // can have different types. In Python it is gone after the handler.
            let hidden = hidden_name(name, handler.pos);
            var = Some(self.assign(cx, &hidden, ty, handler.pos)?);
            cx.scopes.push((name.clone(), hidden));
        }
        cx.handlers += 1;
        let body = self.nested_block(cx, &handler.body)?;
        cx.handlers -= 1;
        cx.scopes.truncate(scopes);
        Ok(Handler { classes, var, body })
    }

    pub(super) fn with_statement(
        &mut self,
        cx: &mut Context,
        manager: &ast::Expr,
        target: Option<&ast::Expr>,
        body: &[ast::Stmt],
        pos: Pos,
    ) -> Result<Stmt> {
        let at = manager.pos;
        let mut manager = self.expr(cx, manager)?;
        self.soften(&mut manager);
        let class = match manager.ty {
            Type::Class(class) => Some(class),
            Type::Unknown => None,
            ty => return err(at, format!("'with' needs an object with __enter__ and __exit__, not {ty}")),
        };
        let hidden = |what: &str| format!("{what}@{}:{}", at.line, at.col);
        let (object, kind, error) = (hidden("with"), hidden("type"), hidden("error"));
        let var = self.assign_value(cx, &object, &mut manager, pos)?;
        let mut enter = vec![Stmt::Assign { var, value: manager }];
        let types = [self.builtin_class(TYPE_CLASS), self.builtin_class("BaseException")];
        let mut clear = |s: &mut Self, name: &str, class| {
            let var = s.assign(cx, name, Type::Class(class), pos)?;
            enter.push(Stmt::Assign { var, value: Expr { kind: ExprKind::None, ty: Type::None, pos } });
            Ok(var)
        };
        let (kind_var, error_var) = (clear(self, &kind, types[0])?, clear(self, &error, types[1])?);
        let nothing = |ty| Expr { kind: ExprKind::None, ty, pos };

        let mut value = nothing(Type::Unknown);
        if class.is_some() {
            let object = self.load(cx, &object, at)?;
            value = self.invoke(cx, object, "__enter__", Given::plain(Vec::new()), 0, at)?;
        }
        enter.push(match target {
            Some(target) => {
                let pattern = self.bind(cx, target, value.ty, None)?;
                let ty = self.pattern_type(cx, &pattern, value.ty);
                self.refine(cx, &mut value, ty);
                Stmt::Unpack { pattern, value }
            }
            None => Stmt::Expr(value),
        });

        let before = without_deleted(cx.flow.clone(), body);
        let body = self.nested_block(cx, body)?;
        let after = std::mem::replace(&mut cx.flow, before.clone());
        let mut exit = nothing(Type::Unknown);
        let mut suppresses = false;
        if let Some(class) = class {
            let object = self.load(cx, &object, at)?;
            let args = vec![self.load(cx, &kind, at)?, self.load(cx, &error, at)?, nothing(Type::None)];
            exit = self.invoke(cx, object, "__exit__", Given::plain(args), 0, at)?;
            suppresses = !self.methods_named(class, "__exit__").all(|def| never_suppresses(&def.body));
        }
        cx.flow = if suppresses { join(after, before) } else { after };
        let exit = Expr { kind: ExprKind::Truthy(Box::new(exit)), ty: Type::Bool, pos: at };
        Ok(Stmt::With { enter, body, exit, kind: kind_var, error: error_var })
    }

    /// Types `type(x).__name__`.
    pub(super) fn type_name(&mut self, cx: &mut Context, object: &ast::Expr, name: &str, pos: Pos) -> Result<Option<Expr>> {
        let ast::ExprKind::Call { function, args, keywords } = &object.kind else { return Ok(None) };
        let ([arg], true, true) = (&args[..], keywords.is_empty(), name == "__name__" && function == "type") else {
            return Ok(None);
        };
        if self.functions.contains_key("type") || self.module_names.contains("type") || self.class_named(cx, "type").is_some() {
            return Ok(None);
        }
        let arg = Box::new(self.expr(cx, arg)?);
        Ok(Some(Expr { kind: ExprKind::Builtin { builtin: Builtin::TypeName, arg }, ty: Type::Str, pos }))
    }
}
