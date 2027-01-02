//! `functools.singledispatch` and `singledispatchmethod`.
//!
//! The functions that are registered for classes are all in the program, so the
//! compiler writes a function that looks at its argument and calls one of them:
//!
//! ```text
//! def show(arg, /, *args, **kwargs):
//!     if show1_registered and isinstance(arg, int):
//!         return show1(arg, *args, **kwargs)
//!     return show0(arg, *args, **kwargs)
//! ```
//!
//! It is compiled for each type of argument, and then the answers are often known. The
//! variables are only there if something could call the function before all are registered.

use crate::error::{err, Pos, Result, VERSION_MARK};
use crate::imported;
use crate::made_classes::methods_of;
use crate::parser::ast::*;

/// None of these is a subclass of another one, except for `bool`.
const SIMPLE: &[&str] = &["bool", "int", "float", "complex", "str", "bytes", "list", "tuple", "dict", "set", "frozenset", "type(None)"];

/// Numbers that no other version of a function has.
const FIRST: usize = 9000;

struct Registered {
    class: String,
    function: String,
}

/// Replaces the functions at the top level of a file and in its classes.
pub fn expand(body: &mut Vec<Stmt>) -> Result<()> {
    let functions = imported::names(body, "functools", "singledispatch");
    let methods = imported::names(body, "functools", "singledispatchmethod");
    if !functions.is_empty() {
        scope(body, &functions, false)?;
    }
    if !methods.is_empty() {
        for stmt in body {
            if let StmtKind::ClassDef(def) = &mut stmt.kind {
                scope(&mut def.body, &methods, true)?;
            }
        }
    }
    Ok(())
}

/// Reports a use that [`expand`] did not replace.
pub fn check(name: &str, pos: Pos) -> Result<()> {
    match name {
        _ if pos.in_library() => Ok(()),
        "singledispatch¦functools" => err(pos, "singledispatch only works as the only decorator of a function at the top level"),
        "singledispatchmethod¦functools" => err(pos, "singledispatchmethod only works as the first decorator of a method, in a class at the top level"),
        _ => Ok(()),
    }
}

fn scope(body: &mut Vec<Stmt>, names: &[String], in_class: bool) -> Result<()> {
    let mut number = FIRST;
    let mut index = 0;
    while index < body.len() {
        let StmtKind::FunctionDef(def) = &mut body[index].kind else {
            index += 1;
            continue;
        };
        let is_it = |decorator: &Expr| decorator.dotted().is_some_and(|name| names.contains(&name));
        if !def.decorators.first().is_some_and(is_it) || !in_class && def.decorators.len() > 1 {
            index += 1;
            continue;
        }
        def.decorators.remove(0);
        let name = def.name.clone();
        // `@classmethod` and `@staticmethod` come after it, and are needed by all.
        let kind = def.decorators.first().and_then(|decorator| decorator.dotted());
        let first = format!("{name}{VERSION_MARK}{number}");
        number += 1;
        def.name = first.clone();
        let pos = body[index].pos;
        let has_flags = !in_class && runs_before_last(&body[index + 1..], &name);
        let found = registrations(body, index + 1, &name, &mut number, in_class, has_flags)?;
        let mut flags = String::new();
        if has_flags {
            for known in &found {
                flags += &format!("    {}_on = False\n", known.function);
            }
        }
        let (own, call) = match (in_class, kind.as_deref()) {
            (true, Some("staticmethod")) => return err(pos, "singledispatchmethod with staticmethod is not supported"),
            (true, Some("classmethod")) => ("cls, ", "cls."),
            (true, _) => ("self, ", "self."),
            (false, _) => ("", ""),
        };
        let mut text = flags;
        if own == "cls, " {
            text += "    @classmethod\n";
        }
        text += &format!("    def {name}({own}arg, /, *args, **kwargs):\n");
        for known in &found {
            let is = |class: &str| if class == "type(None)" { "arg is None".into() } else { format!("isinstance(arg, {class})") };
            let mut test = is(&known.class);
            if has_flags {
                // The types can decide the first part.
                test = format!("{test} and {}_on", known.function);
            }
            for other in found.iter().filter(|other| other.function != known.function && other.class != known.class) {
                let (a, b) = (other.class.as_str(), known.class.as_str());
                if (a, b) == ("bool", "int") {
                    // It comes earlier.
                } else if b == "object" {
                    test += &format!(" and not {}", is(a));
                } else if !(SIMPLE.contains(&a) && SIMPLE.contains(&b)) && a != "object" {
                    // The more special class decides.
                    test += &format!(" and not (issubclass({a}, {b}) and {})", is(a));
                }
            }
            text += &format!("        if {test}:\n            return {call}{}(arg, *args, **kwargs)\n", known.function);
        }
        text += &format!("        return {call}{first}(arg, *args, **kwargs)\n");
        let made = methods_of(&text, pos)?;
        index += 1;
        let count = made.len();
        body.splice(index..index, made);
        index += count;
    }
    Ok(())
}

/// Whether a statement before the last registration could run other functions.
fn runs_before_last(body: &[Stmt], name: &str) -> bool {
    let is_register = |expr: &Expr| match &expr.kind {
        ExprKind::MethodCall { object, method, .. } => method == "register" && matches!(&object.kind, ExprKind::Name(known) if known == name),
        ExprKind::Attribute { object, name: attribute } => attribute == "register" && matches!(&object.kind, ExprKind::Name(known) if known == name),
        _ => false,
    };
    let registers = |stmt: &Stmt| match &stmt.kind {
        StmtKind::FunctionDef(def) => def.decorators.iter().any(is_register),
        StmtKind::Expr(expr) => is_register(expr),
        _ => false,
    };
    let Some(last) = body.iter().rposition(registers) else { return false };
    body[..last].iter().any(|stmt| match &stmt.kind {
        StmtKind::FunctionDef(def) => !def.decorators.iter().all(is_register),
        StmtKind::ClassDef(def) => !def.decorators.is_empty(),
        StmtKind::Pass | StmtKind::Import(_) | StmtKind::ImportFrom { .. } => false,
        StmtKind::Assign { value, .. } => !matches!(value.kind, ExprKind::Integer(_) | ExprKind::Str(_) | ExprKind::Float(_) | ExprKind::Bool(_) | ExprKind::None),
        StmtKind::Expr(expr) => !is_register(expr) && !matches!(expr.kind, ExprKind::Str(_)),
        _ => true,
    })
}

/// Takes the decorators `name.register` away from the functions that follow, and
/// returns these functions.
fn registrations(body: &mut Vec<Stmt>, start: usize, name: &str, number: &mut usize, in_class: bool, has_flags: bool) -> Result<Vec<Registered>> {
    let is_base = |expr: &Expr| matches!(&expr.kind, ExprKind::Name(known) if known == name);
    let count = |body: &[Stmt], wanted: &str| body.iter().filter(|stmt| matches!(&stmt.kind, StmtKind::FunctionDef(def) if def.name == wanted)).count();
    let mut found = Vec::new();
    let mut index = start;
    while index < body.len() {
        let pos = body[index].pos;
        let mut classes = Vec::new();
        let mut function = None;
        match &mut body[index].kind {
            StmtKind::FunctionDef(def) => {
                let mut rest = Vec::new();
                for decorator in std::mem::take(&mut def.decorators) {
                    match &decorator.kind {
                        ExprKind::MethodCall { object, method, args, keywords } if is_base(object) && method == "register" => match &args[..] {
                            [class] if keywords.is_empty() => classes.push(class_name(class)?),
                            _ => return err(decorator.pos, "register() takes one class here"),
                        },
                        ExprKind::Attribute { object, name } if is_base(object) && name == "register" => {
                            let param = def.params.get(in_class as usize).and_then(|param| param.annotation.as_ref());
                            let Some(annotation) = param else { return err(decorator.pos, "register needs a class, or a function with an annotation for its first parameter") };
                            annotated(annotation, decorator.pos, &mut classes)?;
                        }
                        _ => rest.push(decorator),
                    }
                }
                def.decorators = rest;
            }
            StmtKind::Expr(Expr { kind: ExprKind::MethodCall { object, method, args, keywords }, pos }) if is_base(object) && method == "register" => match &args[..] {
                [class, Expr { kind: ExprKind::Name(known), .. }] if keywords.is_empty() => {
                    classes.push(class_name(class)?);
                    function = Some(known.clone());
                }
                _ => return err(*pos, "register() takes a class and the name of a function here"),
            },
            _ => {}
        }
        index += 1;
        if classes.is_empty() {
            continue;
        }
        if function.is_some() {
            body[index - 1].kind = StmtKind::Pass;
        }
        let known = match function {
            Some(known) => known,
            None => {
                let StmtKind::FunctionDef(def) = &body[index - 1].kind else { unreachable!("only functions have decorators") };
                let old = def.name.clone();
                if old == "_" || old == name || count(body, &old) > 1 {
                    let StmtKind::FunctionDef(def) = &mut body[index - 1].kind else { unreachable!("just checked") };
                    def.name = format!("{old}{VERSION_MARK}{number}");
                    *number += 1;
                    def.name.clone()
                } else {
                    old
                }
            }
        };
        // The latest function for a class counts.
        found.retain(|other: &Registered| !classes.contains(&other.class));
        found.extend(classes.into_iter().map(|class| Registered { class, function: known.clone() }));
        if has_flags {
            // Calls before this statement do not find it yet.
            let flag = methods_of(&format!("    {known}_on = True\n"), pos)?;
            body.splice(index..index, flag);
            index += 1;
        }
    }
    // A bool is an int too.
    found.sort_by_key(|known| known.class != "bool");
    Ok(found)
}

fn class_name(class: &Expr) -> Result<String> {
    match (&class.kind, class.dotted()) {
        (ExprKind::None, _) => Ok("type(None)".into()),
        (ExprKind::Call { function, args, .. }, _) if function == "type" && matches!(args[..], [Expr { kind: ExprKind::None, .. }]) => Ok("type(None)".into()),
        (_, Some(name)) => Ok(name),
        _ => err(class.pos, "register() needs the name of a class here"),
    }
}

/// The classes that an annotation names.
fn annotated(annotation: &Annotation, pos: Pos, out: &mut Vec<String>) -> Result<()> {
    match annotation.name.as_str() {
        "None" => out.push("type(None)".into()),
        "Union" => annotation.args.iter().try_for_each(|part| annotated(part, pos, out))?,
        "Optional" => {
            annotation.args.iter().try_for_each(|part| annotated(part, pos, out))?;
            out.push("type(None)".into());
        }
        name if !name.is_empty() && annotation.args.is_empty() => out.push(name.into()),
        _ => return err(pos, "register needs a parameter with the name of a class as its annotation"),
    }
    Ok(())
}
