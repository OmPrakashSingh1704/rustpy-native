//! `operator.attrgetter` and `operator.methodcaller`. The compiler has to know the names
//! of attributes, so it puts a function in place of the call. Also builtins in
//! `functools.partial`, which are no functions with parameters here.

use crate::error::{err, Pos, Result};
use crate::parser::ast::*;

/// What a call of one of the two becomes. All names are resolved already.
pub fn replace(function: &str, args: &[Expr], keywords: &[(String, Expr)], pos: Pos) -> Result<Option<ExprKind>> {
    let new = |kind| Expr { kind, pos };
    let name = |name: &str| new(ExprKind::Name(name.into()));
    let text = |arg: &Expr| match &arg.kind {
        ExprKind::Str(text) if !text.is_empty() && text.split('.').all(|part| part.chars().all(|c| c.is_alphanumeric() || c == '_') && !part.is_empty()) => Ok(text.clone()),
        ExprKind::Str(text) => err(arg.pos, format!("{text:?} is not the name of an attribute")),
        _ => err(arg.pos, "the name must be written out as a text here"),
    };
    let lambda = |params: Vec<String>, value: Expr| {
        let params = params.into_iter().map(|name| Param { name, kind: ParamKind::PositionalOnly, annotation: None, default: None }).collect();
        let body = vec![Stmt { pos, kind: StmtKind::Return(Some(value)) }];
        ExprKind::Lambda(Box::new(FunctionDef { name: "<lambda>".into(), params, body, is_async: false, decorators: Vec::new() }))
    };
    const OBJECT: &str = "obj@getter";
    match function {
        "attrgetter¦operator" if !args.is_empty() && keywords.is_empty() => {
            let mut values = Vec::new();
            for arg in args {
                let get = |object, name: &str| new(ExprKind::Attribute { object: Box::new(object), name: name.into() });
                values.push(text(arg)?.split('.').fold(name(OBJECT), get));
            }
            let value = if values.len() == 1 { values.remove(0) } else { new(ExprKind::Tuple(values)) };
            Ok(Some(lambda(vec![OBJECT.into()], value)))
        }
        "methodcaller¦operator" if !args.is_empty() => {
            let method = text(&args[0])?;
            if method.contains('.') {
                return err(args[0].pos, "the name of a method has no dots");
            }
            if let Some(arg) = args.iter().find(|arg| matches!(arg.kind, ExprKind::Starred(_))) {
                return err(arg.pos, "methodcaller() needs every argument written out");
            }
            // The arguments are evaluated once, before the function is called.
            let given: Vec<String> = (0..args.len() - 1 + keywords.len()).map(|i| format!("arg@{i}")).collect();
            let (first, second) = given.split_at(args.len() - 1);
            let call = ExprKind::MethodCall {
                object: Box::new(name(OBJECT)),
                method,
                args: first.iter().map(|arg| name(arg)).collect(),
                keywords: keywords.iter().zip(second).map(|((keyword, _), arg)| (keyword.clone(), name(arg))).collect(),
            };
            let caller = lambda(vec![OBJECT.into()], new(call));
            if given.is_empty() {
                return Ok(Some(caller));
            }
            // Functions are told apart by where they are.
            let caller = Expr { kind: caller, pos: args[0].pos };
            let args = args[1..].iter().chain(keywords.iter().map(|(_, e)| e)).cloned().collect();
            Ok(Some(ExprKind::CallValue { callee: Box::new(new(lambda(given, caller))), args, keywords: Vec::new() }))
        }
        _ => Ok(None),
    }
}

/// Builtins with the number of arguments that they usually get. `print` takes any.
const BUILTINS: &[(&str, usize)] = &[
    ("bytes", 1), ("dict", 1), ("divmod", 2), ("filter", 2), ("float", 1), ("format", 2), ("int", 1), ("isinstance", 2), ("list", 1),
    ("map", 2), ("max", 2), ("min", 2), ("pow", 2), ("print", 0), ("round", 1), ("set", 1), ("sorted", 1), ("str", 1), ("sum", 1),
    ("tuple", 1),
];

/// Changes `partial(int, base=2)` to `partial(lambda base, x: int(x, base=base), 2)`.
pub fn bind(args: &mut Vec<Expr>, keywords: &mut Vec<(String, Expr)>, pos: Pos) {
    let ExprKind::Name(function) = args[0].kind.clone() else { return };
    let Some((_, count)) = BUILTINS.iter().find(|(name, _)| *name == function) else { return };
    if args.iter().any(|arg| matches!(arg.kind, ExprKind::Starred(_))) || keywords.iter().any(|(name, _)| name == "**") {
        return;
    }
    let new = |name: &str| Expr { kind: ExprKind::Name(name.into()), pos };
    let given = args.len() - 1;
    let mut names: Vec<String> = (0..keywords.len()).map(|i| format!("keyword@{i}")).collect();
    let options = keywords.iter().zip(&names).map(|((name, _), param)| (name.clone(), new(param))).collect();
    names.extend((0..given.max(if function == "print" { given } else { *count })).map(|i| format!("arg@{i}")));
    let mut passed: Vec<Expr> = names[keywords.len()..].iter().map(|name| new(name)).collect();
    let mut params: Vec<Param> = names.into_iter().map(|name| Param { name, kind: ParamKind::PositionalOnly, annotation: None, default: None }).collect();
    if function == "print" {
        params.push(Param { name: "rest@".into(), kind: ParamKind::Rest, annotation: None, default: None });
        passed.push(Expr { kind: ExprKind::Starred(Box::new(new("rest@"))), pos });
    }
    let value = Expr { kind: ExprKind::Call { function, args: passed, keywords: options }, pos };
    let body = vec![Stmt { pos, kind: StmtKind::Return(Some(value)) }];
    args[0].kind = ExprKind::Lambda(Box::new(FunctionDef { name: "<lambda>".into(), params, body, is_async: false, decorators: Vec::new() }));
    let first: Vec<Expr> = keywords.drain(..).map(|(_, value)| value).collect();
    args.splice(1..1, first);
}
