//! Finds arithmetic that soon needs more than 64 bits.
//!
//! Integers are machine numbers, unless a value can be expected to grow beyond
//! them: what a loop multiplies again and again, Fibonacci numbers, and what a
//! function multiplies with the result of calling itself. If the same loop also
//! reduces the variable with `%` or `&`, it does not grow.

use crate::error::Pos;
use crate::parser::ast::{BinaryOp, Expr, ExprKind, FunctionDef, Stmt, StmtKind};
use std::collections::HashSet;

pub type Places = HashSet<(u32, u32)>;

/// The places of the operators whose results need [`super::Type::Big`].
pub fn find(module: &[Stmt]) -> Places {
    let mut places = Places::new();
    walk(module, None, None, &mut places);
    places
}

fn note(places: &mut Places, pos: Pos) {
    places.insert((pos.line, pos.col));
}

/// `around` is the body of the innermost loop.
fn walk(block: &[Stmt], function: Option<&str>, around: Option<&[Stmt]>, places: &mut Places) {
    for stmt in block {
        match &stmt.kind {
            StmtKind::FunctionDef(FunctionDef { name, body, .. }) => walk(body, Some(name), None, places),
            StmtKind::ClassDef(class) => walk(&class.body, None, None, places),
            StmtKind::While { body, else_body, .. } | StmtKind::For { body, else_body, .. } => {
                walk(body, function, Some(body), places);
                walk(else_body, function, around, places);
            }
            StmtKind::Return(Some(value)) => {
                if let Some(name) = function {
                    recursion(value, name, places);
                }
            }
            _ => {
                if let (Some(name), StmtKind::Assign { value, .. } | StmtKind::AssignIndex { value, .. }) = (function, &stmt.kind) {
                    recursion(value, name, places);
                }
                if let (Some(name), StmtKind::AssignIndex { value, .. }) = (function, &stmt.kind) {
                    // A function that remembers its results is used for large
                    // arguments: `memo[n] = f(n - 1) + f(n - 2)`.
                    if let ExprKind::Binary { left, op: BinaryOp::Add, right } = &value.kind {
                        if is_call(left, name) && is_call(right, name) {
                            note(places, value.pos);
                        }
                    }
                }
                if let Some(body) = around {
                    growth(stmt, body, places);
                }
                stmt.parts().1.into_iter().for_each(|block| walk(block, function, around, places));
            }
        }
    }
}

fn is_name(expr: &Expr, name: &str) -> bool {
    matches!(&expr.kind, ExprKind::Name(found) if found == name)
}

fn growth(stmt: &Stmt, body: &[Stmt], places: &mut Places) {
    match &stmt.kind {
        StmtKind::AugAssign { name, op: BinaryOp::Mul | BinaryOp::Pow | BinaryOp::Shl, value } => {
            if !is_sign(value) && !is_reduced(body, name) {
                note(places, stmt.pos);
            }
        }
        StmtKind::Assign { name, value, .. } => {
            let mut found = Vec::new();
            if product(value, &|e| is_name(e, name), &mut found) && !is_reduced(body, name) {
                found.into_iter().for_each(|pos| note(places, pos));
            }
            // `c = a + b` with `a = b` and `b = c`
            if let ExprKind::Binary { left, op: BinaryOp::Add, right } = &value.kind {
                if let (ExprKind::Name(a), ExprKind::Name(b)) = (&left.kind, &right.kind) {
                    let moves = |to: &str, from: &str| any(body, &|stmt| {
                        matches!(&stmt.kind, StmtKind::Assign { name, value, .. } if name == to && is_name(value, from))
                    });
                    let fibonacci = moves(a, b) && moves(b, name) || moves(b, a) && moves(a, name);
                    if a != b && fibonacci && ![a, b, name].iter().any(|name| is_reduced(body, name)) {
                        note(places, value.pos);
                    }
                }
            }
        }
        StmtKind::Unpack { target, value } => {
            let (ExprKind::Tuple(targets), ExprKind::Tuple(values)) = (&target.kind, &value.kind) else { return };
            let own = |e: &Expr| matches!(&e.kind, ExprKind::Name(name)
                if targets.iter().any(|target| is_name(target, name)) && !is_reduced(body, name));
            // `a, b = b, a + b`
            let swaps = targets.iter().zip(values).any(|(target, value)| own(value) && target.kind != value.kind);
            for (target, value) in targets.iter().zip(values) {
                match &value.kind {
                    ExprKind::Binary { left, op: BinaryOp::Add, right } if swaps && own(left) && own(right) => {
                        note(places, value.pos);
                    }
                    _ => {
                        let ExprKind::Name(name) = &target.kind else { continue };
                        let mut found = Vec::new();
                        if product(value, &|e| is_name(e, name), &mut found) && !is_reduced(body, name) {
                            found.into_iter().for_each(|pos| note(places, pos));
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn is_call(expr: &Expr, function: &str) -> bool {
    match &expr.kind {
        ExprKind::Call { function: name, .. } | ExprKind::MethodCall { method: name, .. } => name == function,
        _ => false,
    }
}

/// `return n * f(n - 1)`
fn recursion(value: &Expr, function: &str, places: &mut Places) {
    if let ExprKind::Conditional { then_value, else_value, .. } = &value.kind {
        recursion(then_value, function, places);
        return recursion(else_value, function, places);
    }
    let mut found = Vec::new();
    if product(value, &|e| is_call(e, function), &mut found) {
        found.into_iter().for_each(|pos| note(places, pos));
    }
}

/// Whether an expression is a product with a certain factor. Collects the places
/// of its operators.
fn product(expr: &Expr, is_factor: &dyn Fn(&Expr) -> bool, found: &mut Vec<Pos>) -> bool {
    fn contains(expr: &Expr, is_factor: &dyn Fn(&Expr) -> bool) -> bool {
        is_factor(expr) || match &expr.kind {
            ExprKind::Binary { left, op: BinaryOp::Mul, right } => contains(left, is_factor) || contains(right, is_factor),
            ExprKind::Binary { left, op: BinaryOp::FloorDiv | BinaryOp::Pow | BinaryOp::Shl, .. } => contains(left, is_factor),
            _ => false,
        }
    }
    match &expr.kind {
        ExprKind::Call { function, args, .. } if function == "abs" && args.len() == 1 => product(&args[0], is_factor, found),
        ExprKind::Binary { left, op: BinaryOp::FloorDiv, .. } => product(left, is_factor, found),
        ExprKind::Binary { left, op: BinaryOp::Mul | BinaryOp::Pow | BinaryOp::Shl, right } => {
            if is_sign(right) || is_sign(left) || !contains(expr, is_factor) {
                return false;
            }
            found.push(expr.pos);
            product(left, is_factor, found);
            product(right, is_factor, found);
            true
        }
        _ => false,
    }
}

/// Whether multiplying with this changes nothing but the sign.
fn is_sign(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Integer(-1..=1) => true,
        ExprKind::Unary { operand, .. } => is_sign(operand),
        _ => false,
    }
}

fn any(block: &[Stmt], test: &dyn Fn(&Stmt) -> bool) -> bool {
    block.iter().any(|stmt| test(stmt) || stmt.parts().1.into_iter().any(|block| any(block, test)))
}

/// Whether a loop keeps a variable small.
fn is_reduced(body: &[Stmt], variable: &str) -> bool {
    fn mentions(expr: &Expr, variable: &str) -> bool {
        is_name(expr, variable) || expr.children().into_iter().any(|child| mentions(child, variable))
    }
    any(body, &|stmt| match &stmt.kind {
        StmtKind::AugAssign { name, op: BinaryOp::Mod | BinaryOp::BitAnd, .. } => name == variable,
        StmtKind::Assign { name, value, .. } => {
            name == variable
                && matches!(&value.kind, ExprKind::Binary { op: BinaryOp::Mod | BinaryOp::BitAnd, .. })
                && mentions(value, variable)
        }
        _ => false,
    })
}
