//! What the compiler has to know about regular expressions.
//!
//! `re.findall` returns texts, or tuples if the pattern has more than one group.
//! `re.split` can return `None` for a group that is not in each match. To know
//! the types, the compiler looks at patterns that are constants, and calls
//! variants of the functions in `library/re.py`. These check at run time that
//! they fit, so a wrong guess cannot give wrong results.

use crate::parser::ast::*;
use std::collections::HashMap;

#[allow(dead_code)]
mod engine {
    // Only matching needs these to be exact.
    fn is_decimal(c: char) -> bool {
        c.is_numeric()
    }
    fn is_space(c: char) -> bool {
        c.is_whitespace()
    }
    fn is_word(c: char) -> bool {
        c.is_alphanumeric()
    }
    include!("runtime/regex.rs");
}
use engine::regex::{self, VERBOSE};

/// The functions that have variants, with the number of the argument `flags`.
const VARIANTS: &[(&str, usize)] = &[("compile¦re", 1), ("findall¦re", 2), ("split¦re", 3)];

/// The values that a scope assigns to its variables, as far as they can be
/// constant texts. None means that a variable has other values too.
pub type Texts = HashMap<String, Option<Vec<Expr>>>;

/// Collects the assignments in the statements of a scope.
pub fn collect(body: &[Stmt], texts: &mut Texts) {
    for stmt in body {
        if let StmtKind::Assign { name, value, .. } = &stmt.kind {
            let known = texts.entry(name.clone()).or_insert_with(|| Some(Vec::new()));
            if !can_be_text(value) {
                *known = None;
            } else if let Some(known) = known {
                known.push(value.clone());
            }
        }
        stmt.parts().1.into_iter().for_each(|block| collect(block, texts));
    }
}

fn can_be_text(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Str(_) | ExprKind::Name(_) | ExprKind::Attribute { .. } => true,
        ExprKind::FString(parts) => parts.iter().all(|part| match part {
            FStringPart::Text(_) => true,
            FStringPart::Value { value, conversion, spec } => conversion.is_none() && spec.is_empty() && can_be_text(value),
        }),
        ExprKind::Binary { op: BinaryOp::Add, left, right } => can_be_text(left) && can_be_text(right),
        _ => false,
    }
}

/// The text of an expression if it is constant. `find` looks up names.
pub fn constant(expr: &Expr, find: &mut dyn FnMut(&Expr) -> Option<String>) -> Option<String> {
    match &expr.kind {
        ExprKind::Str(text) => Some(text.clone()),
        ExprKind::Name(_) | ExprKind::Attribute { .. } => find(expr),
        ExprKind::FString(parts) if can_be_text(expr) => {
            let text = |part: &FStringPart| match part {
                FStringPart::Text(text) => Some(text.clone()),
                FStringPart::Value { value, .. } => constant(value, find),
            };
            parts.iter().map(text).collect()
        }
        ExprKind::Binary { op: BinaryOp::Add, left, right } => Some(constant(left, find)? + &constant(right, find)?),
        _ => None,
    }
}

/// The flags that matter for groups, if they are written out.
fn flags(expr: &Expr) -> Option<i64> {
    match &expr.kind {
        ExprKind::Integer(value) => Some(*value as i64 & VERBOSE),
        ExprKind::Name(name) | ExprKind::Attribute { name, .. } => match name.as_str() {
            "X" | "VERBOSE" => Some(VERBOSE),
            "A" | "ASCII" | "I" | "IGNORECASE" | "M" | "MULTILINE" | "S" | "DOTALL" | "U" | "UNICODE" | "NOFLAG" => Some(0),
            _ => None,
        },
        ExprKind::Binary { op: BinaryOp::BitOr, left, right } => Some(flags(left)? | flags(right)?),
        _ => None,
    }
}

pub fn has_variants(function: &str) -> bool {
    VARIANTS.iter().any(|(name, _)| *name == function)
}

/// Replaces the name of a function such as `findall¦re` by that of the variant
/// for its pattern.
pub fn choose(function: &mut String, args: &[Expr], keywords: &[(String, Expr)], find: &mut dyn FnMut(&Expr) -> Option<String>) {
    let Some((_, place)) = VARIANTS.iter().find(|(name, _)| name == function) else { return };
    let argument = |place: usize, wanted: &str| {
        args.get(place).or_else(|| keywords.iter().find(|(name, _)| name == wanted).map(|(_, value)| value))
    };
    let Some(pattern) = argument(0, "pattern").and_then(|pattern| constant(pattern, find)) else { return };
    let shape = match argument(*place, "flags").map_or(Some(0), flags) {
        Some(flags) => regex::shape(&pattern, flags),
        None => Some(regex::shape(&pattern, 0)).filter(|shape| *shape == regex::shape(&pattern, VERBOSE)).flatten(),
    };
    let Some((groups, gaps)) = shape else { return };
    let (name, module) = function.split_once('¦').expect("a library function");
    let tuples = if groups > 1 && name != "split" { "_tuples" } else { "" };
    let gaps = if gaps && name != "findall" { "_gaps" } else { "" };
    if !tuples.is_empty() || !gaps.is_empty() {
        *function = format!("_{name}{tuples}{gaps}¦{module}");
    }
}
