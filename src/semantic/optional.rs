//! Values that can be `None`.
//!
//! Where `None` and another type meet, the result has the type
//! [`Type::Optional`]. Using such a value as the other type needs a check when
//! the program runs, [`ExprKind::Unwrap`], which fails like Python does.
//!
//! What conditions such as `x is not None` say about local variables is kept
//! with the variables that are certainly assigned, as `name?`. Reading such a
//! variable gives the type without `None`. The check stays, so a mistake here
//! could never do harm.

use super::*;

/// The message for an operator that got None. Knows the types' names in Python.
pub fn operand_error(op: BinaryOp, update: bool, left: &str, right: &str) -> String {
    let symbol = match (op, update) {
        (BinaryOp::Pow, false) => "** or pow()".to_string(),
        (op, false) => op.symbol().to_string(),
        (op, true) => format!("{}=", op.symbol()),
    };
    match (left, op) {
        ("list", BinaryOp::Add) if update => format!("TypeError: '{right}' object is not iterable"),
        ("str" | "list" | "tuple", BinaryOp::Add) => {
            format!("TypeError: can only concatenate {left} (not \"{right}\") to {left}")
        }
        ("str" | "list" | "tuple", BinaryOp::Mul) => format!("TypeError: can't multiply sequence by non-int of type '{right}'"),
        (_, BinaryOp::Mul) if matches!(right, "str" | "list" | "tuple") => {
            format!("TypeError: can't multiply sequence by non-int of type '{left}'")
        }
        _ => format!("TypeError: unsupported operand type(s) for {symbol}: '{left}' and '{right}'"),
    }
}

fn fact(name: &str) -> String {
    format!("{name}?")
}

/// Drops what is known about variables that statements or an expression may
/// assign.
pub(super) fn without_facts(flow: &mut Flow, names: &HashSet<String>) {
    if let Some(known) = flow {
        known.retain(|entry| match entry.split_once('?') {
            // Some variables have other names inside, such as `name@value`.
            Some((name, _)) => !names.contains(name.split('@').next().unwrap_or(name)),
            None => true,
        });
    }
}

pub(super) fn learn(flow: &mut Flow, facts: Vec<String>) {
    if let Some(known) = flow {
        for fact in facts {
            if let Some((name, _)) = fact.split_once("?+") {
                // This is more exact than what was known.
                known.retain(|entry| entry.strip_prefix(name).map_or(true, |rest| !rest.starts_with("?+")));
            }
            known.insert(fact);
        }
    }
}

impl<'a> Analyzer<'a> {
    /// Remembers whether a variable that is assigned now can be None.
    pub(super) fn note(&self, cx: &mut Context, name: &str, ty: Type) {
        self.note_types(cx, name, ty);
        let fact = fact(cx.scoped(name));
        if let Some(known) = &mut cx.flow {
            if matches!(ty, Type::Optional(_) | Type::None | Type::Unknown) {
                known.remove(&fact);
            } else {
                known.insert(fact);
            }
        }
    }

    /// Whether a variable that can be None is known not to be.
    pub(super) fn is_some(&self, cx: &Context, var: VarRef, name: &str) -> bool {
        // Any call could change the others.
        let VarRef::Local(index) = var else { return false };
        !self.instances[cx.instance].locals[index].cell
            && cx.flow.as_ref().is_some_and(|known| known.contains(&fact(cx.scoped(name))))
    }

    /// Uses what a condition says for the code that follows.
    pub(super) fn suppose(&self, cx: &mut Context, condition: &Expr, outcome: bool) {
        let facts = self.facts(cx, condition, outcome);
        learn(&mut cx.flow, facts);
    }

    /// Which variables are not None if a condition has the given outcome.
    pub(super) fn facts(&self, cx: &Context, condition: &Expr, outcome: bool) -> Vec<String> {
        let of = |value: &Expr| match &value.kind {
            ExprKind::Load { var: VarRef::Local(index), .. } | ExprKind::Keep { var: VarRef::Local(index), .. } => {
                let local = &self.instances[cx.instance].locals[*index];
                if local.cell { Vec::new() } else { vec![fact(&local.name)] }
            }
            _ => Vec::new(),
        };
        let compared = |a: &Expr, b: &Expr, same: bool| match (&a.kind, &b.kind) {
            (_, ExprKind::None) if !same => of(a),
            (ExprKind::None, _) if !same => of(b),
            _ => Vec::new(),
        };
        match &condition.kind {
            ExprKind::Not(e) => self.facts(cx, e, !outcome),
            ExprKind::Truthy(e) if outcome => of(e),
            ExprKind::IsInstance { object, .. } if outcome => of(object),
            ExprKind::IsType { value, types } => self.type_facts(cx, value, types, outcome),
            ExprKind::Is { left, right, negated } => compared(left, right, outcome != *negated),
            ExprKind::Compare { first, rest } => match &rest[..] {
                [(ast::CompareOp::Eq, right)] => compared(first, right, outcome),
                [(ast::CompareOp::Ne, right)] => compared(first, right, !outcome),
                _ => Vec::new(),
            },
            // Both sides were evaluated with the same result.
            ExprKind::And(a, b) if outcome => [self.facts(cx, a, true), self.facts(cx, b, true)].concat(),
            ExprKind::Or(a, b) if !outcome => [self.facts(cx, a, false), self.facts(cx, b, false)].concat(),
            _ => Vec::new(),
        }
    }

    /// Prepares a value for a use that None does not allow. `message` is the
    /// error if it is None when the program runs.
    pub(super) fn some(&self, value: &mut Expr, message: impl Into<String>) {
        self.soften(value);
        if let Type::Optional(inner) = value.ty {
            let pos = value.pos;
            let inside = std::mem::replace(value, Expr { kind: ExprKind::None, ty: *inner, pos });
            value.kind = ExprKind::Unwrap { value: Box::new(inside), message: message.into() };
        }
    }

    /// Like [`Self::some`], for the object of a method or attribute.
    pub(super) fn some_object(&self, value: &mut Expr, name: &str) {
        self.some(value, format!("AttributeError: 'NoneType' object has no attribute '{name}'"));
    }

    /// The operands of `left op= right`, if one of them can be None.
    pub(super) fn update_operands(&self, left: &mut Expr, op: BinaryOp, right: &mut Expr) {
        // The errors come after both are evaluated, so this is only for those
        // that do nothing else. The lowering handles the others.
        let simple = |e: &Expr| {
            matches!(e.kind, ExprKind::Load { .. } | ExprKind::Item | ExprKind::Int(_) | ExprKind::BigInt(_) | ExprKind::Float(_) | ExprKind::Str(_))
        };
        if simple(left) && simple(right) && !left.ty.is_mixed() && !right.ty.is_mixed() {
            let (a, b) = (left.ty.python_name(), right.ty.python_name());
            self.some(left, operand_error(op, true, "NoneType", &b));
            self.some(right, operand_error(op, true, &a, "NoneType"));
        }
    }
}
