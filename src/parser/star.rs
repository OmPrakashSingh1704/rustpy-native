//! `except*`, which becomes other statements. This is what `try: A`,
//! `except* B as e: C` turns into:
//!
//! ```python
//! if True:
//!     left = None
//!     try:
//!         A
//!     except BaseException as error:
//!         star = _Star(error)
//!         if star.take(lambda e: isinstance(e, B)):
//!             try:
//!                 try:
//!                     raise star.match
//!                 except BaseException as e:
//!                     star.start(e)
//!                     C
//!             except BaseException as new:
//!                 star.add(new)
//!         left = star.finish()
//!     if left is not None:
//!         raise left
//! ```

use super::ast::*;
use crate::error::{err, Pos, Result};

/// The name of the library class, see `src/library/_groups.py`.
const STAR: &str = "_Star¦_groups";

fn name(name: &str, pos: Pos) -> Expr {
    Expr { kind: ExprKind::Name(name.into()), pos }
}

fn call(object: &str, method: &str, args: Vec<Expr>, pos: Pos) -> Expr {
    Expr { kind: ExprKind::MethodCall { object: Box::new(name(object, pos)), method: method.into(), args, keywords: Vec::new() }, pos }
}

fn assign(to: &str, value: Expr) -> Stmt {
    Stmt { pos: value.pos, kind: StmtKind::Assign { name: to.into(), annotation: None, value } }
}

/// `except BaseException as name`
fn catch_all(name: &str, body: Vec<Stmt>, pos: Pos) -> Vec<Handler> {
    let class = Expr { kind: ExprKind::Name("BaseException".into()), pos };
    vec![Handler { classes: Some(vec![class]), name: Some(name.into()), body, pos }]
}

/// Handlers cannot be left with these statements.
fn check(body: &[Stmt], in_loop: bool) -> Result<()> {
    for stmt in body {
        match &stmt.kind {
            StmtKind::FunctionDef(_) | StmtKind::ClassDef(_) => {}
            StmtKind::Return(_) => return err(stmt.pos, "'break', 'continue' and 'return' cannot appear in an except* block"),
            StmtKind::Break | StmtKind::Continue if !in_loop => {
                return err(stmt.pos, "'break', 'continue' and 'return' cannot appear in an except* block");
            }
            kind => {
                let in_loop = in_loop || matches!(kind, StmtKind::For { .. } | StmtKind::While { .. });
                stmt.parts().1.into_iter().try_for_each(|block| check(block, in_loop))?;
            }
        }
    }
    Ok(())
}

pub(super) fn expand(body: Vec<Stmt>, handlers: Vec<Handler>, else_body: Vec<Stmt>, finally_body: Vec<Stmt>, pos: Pos) -> Result<StmtKind> {
    // Names that no program can contain, and that differ for one in another.
    let own = |what: &str| format!("@{what}{}_{}", pos.line, pos.col);
    let (left, error, star, new) = (own("left"), own("error"), own("star"), own("new"));
    let nothing = Expr { kind: ExprKind::None, pos };
    let create = Expr { kind: ExprKind::Call { function: STAR.into(), args: vec![name(&error, pos)], keywords: Vec::new() }, pos };
    let mut steps = vec![assign(&star, create)];
    for handler in handlers {
        let pos = handler.pos;
        check(&handler.body, false)?;
        let classes = handler.classes.unwrap_or_default();
        if let Some(group) = classes.iter().find(|class| matches!(&class.kind, ExprKind::Name(name) if name == "ExceptionGroup" || name == "BaseExceptionGroup")) {
            return err(group.pos, "catching ExceptionGroup with except* is not allowed. Use except instead.");
        }
        let wanted = match <[Expr; 1]>::try_from(classes) {
            Ok([class]) => class,
            Err(classes) => Expr { kind: ExprKind::Tuple(classes), pos },
        };
        let args = vec![name("e", pos), wanted];
        let test = Expr { kind: ExprKind::Call { function: "isinstance".into(), args, keywords: Vec::new() }, pos };
        let param = Param { name: "e".into(), kind: ParamKind::Plain, annotation: None, default: None };
        let body = vec![Stmt { kind: StmtKind::Return(Some(test)), pos }];
        let def = FunctionDef { name: "<lambda>".into(), params: vec![param], body, decorators: Vec::new(), is_async: false };
        let test = Expr { kind: ExprKind::Lambda(Box::new(def)), pos };

        let caught = handler.name.unwrap_or_else(|| own("caught"));
        let mut inside = vec![Stmt { kind: StmtKind::Expr(call(&star, "start", vec![name(&caught, pos)], pos)), pos }];
        inside.extend(handler.body);
        let found = Expr { kind: ExprKind::Attribute { object: Box::new(name(&star, pos)), name: "match".into() }, pos };
        let raise = vec![Stmt { kind: StmtKind::Raise { value: Some(found), cause: None }, pos }];
        let run = StmtKind::Try { body: raise, handlers: catch_all(&caught, inside, pos), else_body: Vec::new(), finally_body: Vec::new() };
        let keep = vec![Stmt { kind: StmtKind::Expr(call(&star, "add", vec![name(&new, pos)], pos)), pos }];
        let guarded = StmtKind::Try {
            body: vec![Stmt { kind: run, pos }],
            handlers: catch_all(&new, keep, pos),
            else_body: Vec::new(),
            finally_body: Vec::new(),
        };
        let condition = call(&star, "take", vec![test], pos);
        steps.push(Stmt { kind: StmtKind::If { condition, body: vec![Stmt { kind: guarded, pos }], else_body: Vec::new() }, pos });
    }
    steps.push(assign(&left, call(&star, "finish", Vec::new(), pos)));
    let whole = StmtKind::Try { body, handlers: catch_all(&error, steps, pos), else_body, finally_body: Vec::new() };
    let is_left = ExprKind::Is { left: Box::new(name(&left, pos)), right: Box::new(nothing.clone()), negated: true };
    let raise = vec![Stmt { kind: StmtKind::Raise { value: Some(name(&left, pos)), cause: None }, pos }];
    let last = StmtKind::If { condition: Expr { kind: is_left, pos }, body: raise, else_body: Vec::new() };
    let all = vec![assign(&left, nothing), Stmt { kind: whole, pos }, Stmt { kind: last, pos }];
    Ok(if finally_body.is_empty() {
        StmtKind::If { condition: Expr { kind: ExprKind::Bool(true), pos }, body: all, else_body: Vec::new() }
    } else {
        StmtKind::Try { body: all, handlers: Vec::new(), else_body: Vec::new(), finally_body }
    })
}
