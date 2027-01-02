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
        ("bytes", BinaryOp::Add) => format!("TypeError: can't concat {right} to bytes"),
        ("str" | "bytes" | "list" | "tuple", BinaryOp::Mul) => format!("TypeError: can't multiply sequence by non-int of type '{right}'"),
        (_, BinaryOp::Mul) if matches!(right, "str" | "bytes" | "list" | "tuple") => {
            format!("TypeError: can't multiply sequence by non-int of type '{left}'")
        }
        _ => format!("TypeError: unsupported operand type(s) for {symbol}: '{left}' and '{right}'"),
    }
}

pub(super) fn fact(name: &str) -> String {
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

/// The fact that a variable with one type is not of that type here. Then it is
/// None, or the code never runs.
fn unlike(name: &str) -> String {
    format!("{name}?!")
}

impl<'a> Analyzer<'a> {
    /// A variable in the expressions of a statement that can only be None here,
    /// if the statement ever runs.
    pub(super) fn unlikely(&self, cx: &Context, exprs: &[&ast::Expr]) -> Option<String> {
        fn find(e: &ast::Expr, is: &dyn Fn(&str) -> bool) -> Option<String> {
            match &e.kind {
                ast::ExprKind::Name(name) if is(name) => Some(name.clone()),
                _ => e.children().into_iter().find_map(|child| find(child, is)),
            }
        }
        let flow = cx.flow.as_ref()?;
        if !flow.iter().any(|fact| fact.ends_with("?!")) {
            return None;
        }
        let is = |name: &str| flow.contains(&unlike(cx.scoped(name)));
        exprs.iter().find_map(|e| find(e, &is))
    }

    /// Types an expression that may not be evaluated. If only None could get
    /// there and it does not work for that, it becomes the error, with a type
    /// that is not known.
    pub(super) fn branch(&mut self, cx: &mut Context, expr: &ast::Expr, is_condition: bool) -> Result<Expr> {
        let unlikely = self.unlikely(cx, &[expr]);
        let before = unlikely.as_ref().map(|_| cx.flow.clone());
        let result = if is_condition { self.condition(cx, expr) } else { self.expr(cx, expr) };
        match (result, unlikely) {
            (Err(_), Some(name)) => {
                cx.flow = before.unwrap();
                let ty = if is_condition { Type::Bool } else { Type::Unknown };
                Ok(Expr { ty, ..self.none_failure(cx, vec![expr], false, expr.pos, &name) })
            }
            (result, _) => result,
        }
    }

    /// The error that some expressions give because a variable is None.
    pub(super) fn none_failure(&mut self, cx: &mut Context, mut waiting: Vec<&ast::Expr>, is_loop: bool, pos: Pos, name: &str) -> Expr {
        let mut found = (pos, String::from("TypeError: this does not work for 'NoneType'"));
        if let (true, Some(ast::ExprKind::Name(n))) = (is_loop, waiting.first().map(|e| &e.kind)) {
            if n == name {
                found.1 = "TypeError: 'NoneType' object is not iterable".into();
            }
        }
        while let Some(e) = waiting.pop() {
            let is = |e: &ast::Expr| matches!(&e.kind, ast::ExprKind::Name(n) if n == name);
            let message = match &e.kind {
                ast::ExprKind::Attribute { object, name } | ast::ExprKind::MethodCall { object, method: name, .. } if is(object) => {
                    Some(format!("AttributeError: 'NoneType' object has no attribute '{name}'"))
                }
                ast::ExprKind::Index { base, .. } if is(base) => Some("TypeError: 'NoneType' object is not subscriptable".into()),
                ast::ExprKind::Binary { left, op, right } if is(left) || is(right) => {
                    let mut ty = |e: &ast::Expr| if is(e) { "NoneType".into() } else { self.type_of(cx, e).map_or("object".into(), |ty| ty.python_name()) };
                    let (a, b) = (ty(left), ty(right));
                    Some(operand_error(*op, false, &a, &b))
                }
                ast::ExprKind::Call { function, args, .. } if function == "len" && args.iter().any(is) => {
                    Some("TypeError: object of type 'NoneType' has no len()".into())
                }
                _ => None,
            };
            if let Some(message) = message {
                found = (e.pos, message);
                break;
            }
            waiting.extend(e.children());
        }
        Expr { kind: ExprKind::Fail(found.1), ty: Type::None, pos: found.0 }
    }

    /// Remembers whether a variable that is assigned now can be None.
    pub(super) fn note(&self, cx: &mut Context, name: &str, ty: Type) {
        self.note_types(cx, name, ty);
        let fact = fact(cx.scoped(name));
        let unlike = unlike(cx.scoped(name));
        if let Some(known) = &mut cx.flow {
            known.remove(&unlike);
            // The type of an object includes None.
            if ty.can_be_none() || ty == Type::Unknown {
                known.remove(&fact);
            } else {
                known.insert(fact);
            }
        }
    }

    /// Whether an object is known not to be None, which its type does not say.
    pub(super) fn is_certain(&self, cx: &Context, value: &Expr) -> bool {
        match &value.kind {
            ExprKind::New { .. } => true,
            ExprKind::Load { var, name, .. } => value.ty.is_nullable() && self.is_some(cx, *var, name),
            ExprKind::Cast { value, .. } | ExprKind::Unwrap { value, .. } => self.is_certain(cx, value),
            _ => false,
        }
    }

    /// Remembers that a variable that was assigned now is not None.
    pub(super) fn note_certain(&self, cx: &mut Context, name: &str) {
        let fact = fact(cx.scoped(name));
        if let Some(known) = &mut cx.flow {
            known.insert(fact);
        }
    }

    /// The same for all variables that one value was assigned to.
    pub(super) fn note_certain_target(&self, cx: &mut Context, target: &ast::Expr) {
        match &target.kind {
            ast::ExprKind::Name(name) => self.note_certain(cx, name),
            ast::ExprKind::Chain(targets) => targets.iter().for_each(|target| self.note_certain_target(cx, target)),
            _ => {}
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
        if let Some(facts) = self.pattern_facts(cx, condition, outcome) {
            return facts;
        }
        match &condition.kind {
            ExprKind::Not(e) => self.facts(cx, e, !outcome),
            ExprKind::Truthy(e) if e.ty == Type::Bool => self.facts(cx, e, outcome),
            ExprKind::Truthy(e) if outcome => of(e),
            ExprKind::IsInstance { object, classes, otherwise } => {
                let whole = match object.ty.some() {
                    Type::Class(class) => {
                        let mut family = self.family(class).into_iter();
                        if outcome { !family.any(|c| classes.contains(&c.0.id)) } else { family.all(|c| classes.contains(&c.0.id)) }
                    }
                    Type::Unknown => false,
                    _ => *otherwise != outcome,
                };
                let mut facts = if outcome { of(object) } else { Vec::new() };
                if whole {
                    facts.extend(of(object).into_iter().map(|fact| format!("{fact}!")));
                }
                facts
            }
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

    /// Whether this is a function and certainly not None.
    pub(super) fn is_function(&self, cx: &Context, value: &Expr) -> bool {
        matches!(value.ty, Type::Function(_))
            && match &value.kind {
                ExprKind::Function { .. } => true,
                ExprKind::Load { var, name, checked: false } => self.is_some(cx, *var, name),
                _ => false,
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
