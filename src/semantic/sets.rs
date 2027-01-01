//! Sets. Most operations are methods of the typed tree that take a list or a
//! set and a number for what to do.

use super::*;

/// Added to the number of an operation if the other operand is a list.
const WITH_LIST: i64 = 8;

/// The number of an operator in the runtime, see `UNION` there.
pub(super) fn operation(op: BinaryOp) -> Option<i64> {
    match op {
        BinaryOp::BitOr => Some(0),
        BinaryOp::BitAnd => Some(1),
        BinaryOp::Sub => Some(2),
        BinaryOp::BitXor => Some(3),
        _ => None,
    }
}

/// Whether CPython's compiler sees a constant.
pub(super) fn is_constant(expr: &ast::Expr) -> bool {
    match &expr.kind {
        ast::ExprKind::Integer(_) | ast::ExprKind::BigInteger(_) | ast::ExprKind::Float(_) | ast::ExprKind::Imaginary(_) | ast::ExprKind::Str(_) | ast::ExprKind::Bytes(_) | ast::ExprKind::Bool(_) | ast::ExprKind::None => true,
        ast::ExprKind::Tuple(items) => items.iter().all(is_constant),
        ast::ExprKind::Unary { operand, .. } => is_constant(operand),
        ast::ExprKind::Binary { left, right, .. } => is_constant(left) && is_constant(right),
        _ => false,
    }
}

impl<'a> Analyzer<'a> {
    /// A set with the items of a list. For `source`, see `py_set_new`.
    pub(super) fn set_from(&mut self, cx: &Context, mut list: Expr, source: i64, pos: Pos) -> Result<Expr> {
        self.soften(&mut list);
        let item = list.ty.item();
        let mut result = Expr { kind: ExprKind::None, ty: Type::Unknown.set(), pos };
        self.item_type(cx, &mut result, item, list.pos)?;
        let source = Expr { kind: ExprKind::Int(source), ty: Type::Int, pos };
        let kind = ExprKind::Method { method: Method::SetNew, object: Box::new(list), args: vec![source] };
        Ok(Expr { kind, ty: item.set(), pos })
    }

    /// The same new set as a frozenset.
    pub(super) fn frozen(set: Expr) -> Expr {
        Expr { ty: if let Type::Set(item) = set.ty { item.frozen() } else { set.ty }, ..set }
    }

    /// What `in` and `discard` look for in a set. As in CPython, a set
    /// counts as a frozenset there. What it is made of stays a set, so its items
    /// get their type before, and only a variable gets the other type.
    pub(super) fn set_key(&mut self, cx: &Context, set: &Expr, mut key: Expr) -> Expr {
        let Type::Set(item) = key.ty.some() else { return key };
        let known = set.ty.item().mix(item.frozen()).map_or(Vec::new(), Type::members);
        if let Some(same) = known.iter().find(|ty| matches!(ty, Type::Frozen(_))) {
            self.refine(cx, &mut key, same.item().set());
        }
        let (ty, pos) = (key.ty, key.pos);
        let frozen = ty.some().item().frozen();
        let frozen = if ty.can_be_none() { frozen.or_none() } else { frozen };
        if let ExprKind::Load { .. } = key.kind {
            return Expr { ty: frozen, ..key };
        }
        let name = format!("key@{}:{}:{ty}", pos.line, pos.col);
        let var = self.hidden(cx.instance, name.clone(), ty);
        let load = Expr { kind: ExprKind::Load { var, name, checked: false }, ty: frozen, pos };
        Self::with_operands(vec![(var, key)], load)
    }

    /// `frozenset(...)`
    pub(super) fn frozenset_of(&mut self, cx: &mut Context, arg: &ast::Expr, pos: Pos) -> Result<Expr> {
        let set = self.set_of(cx, arg, pos)?;
        Ok(match set.kind {
            // It cannot change, so there is no need for a copy.
            ExprKind::Method { method: Method::SetCopy, object, .. } if matches!(object.ty, Type::Frozen(_)) => *object,
            _ => Self::frozen(set),
        })
    }

    /// `set(...)`
    pub(super) fn set_of(&mut self, cx: &mut Context, arg: &ast::Expr, pos: Pos) -> Result<Expr> {
        let list = self.sequence(cx, arg)?;
        if list.ty == Type::Unknown {
            return Ok(Expr { kind: ExprKind::None, ty: Type::Unknown, pos });
        }
        let is_view = matches!(&arg.kind, ast::ExprKind::MethodCall { method, .. } if method == "keys" || method == "values");
        match list.kind {
            ExprKind::Method { method: Method::SetItems, object, .. } if !self.is_builtin_call(arg, "list") => {
                let ty = object.ty.item().set();
                Ok(Expr { kind: ExprKind::Method { method: Method::SetCopy, object, args: Vec::new() }, ty, pos })
            }
            ExprKind::Method { method: Method::DictKeys, .. } if !is_view && !self.is_builtin_call(arg, "list") => self.set_from(cx, list, 2, pos),
            _ => self.set_from(cx, list, 0, pos),
        }
    }

    /// Types the argument of a method that takes anything iterable. The number
    /// says whether it is a list.
    fn set_operand(&mut self, cx: &mut Context, arg: &ast::Expr) -> Result<(Expr, i64)> {
        let list = self.sequence(cx, arg)?;
        Ok(match list.kind {
            // The order can depend on whether there was a list.
            ExprKind::Method { method: Method::SetItems, object, .. } if !self.is_builtin_call(arg, "list") => (*object, 0),
            _ => (list, WITH_LIST),
        })
    }

    /// Combines a set with another one, or with a list if the code says so.
    fn set_with(&mut self, cx: &Context, method: Method, mut set: Expr, code: i64, mut other: Expr, pos: Pos) -> Result<Expr> {
        let item = other.ty.item();
        let Some(common) = set.ty.item().mix(item) else {
            return err(other.pos, format!("the items of these must have the same type, found {} and {}", set.ty, other.ty));
        };
        self.item_type(cx, &mut set, common, other.pos)?;
        self.refine_item(cx, &mut other, common);
        let ty = match method {
            Method::SetCombine => set.ty.set_of(common),
            Method::SetCompare => Type::Bool,
            _ => Type::None,
        };
        let code = Expr { kind: ExprKind::Int(code), ty: Type::Int, pos };
        Ok(Expr { kind: ExprKind::Method { method, object: Box::new(set), args: vec![other, code] }, ty, pos })
    }

    /// `left op right` or `left op= right` for sets.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn set_operation(
        &mut self,
        cx: &Context,
        method: Method,
        mut left: Expr,
        op: BinaryOp,
        code: i64,
        mut right: Expr,
        pos: Pos,
    ) -> Result<Expr> {
        if right.ty == Type::Unknown {
            let ty = if method == Method::SetCombine { left.ty } else { Type::None };
            return Ok(Expr { kind: ExprKind::None, ty, pos });
        }
        let message = optional::operand_error(op, method == Method::SetUpdate, &left.ty.python_name(), "{}");
        self.only(&mut right, |ty| ty.is_set(), message);
        if !right.ty.some().is_set() {
            return err(pos, format!("unsupported operand types for {}: {} and {}", op.symbol(), left.ty, right.ty));
        }
        let update = method == Method::SetUpdate;
        let (first, second) = (left.ty.python_name(), right.ty.python_name());
        self.some(&mut left, optional::operand_error(op, update, "NoneType", &second));
        self.some(&mut right, optional::operand_error(op, update, &first, "NoneType"));
        self.set_with(cx, method, left, code, right, pos)
    }

    pub(super) fn set_method(
        &mut self,
        cx: &mut Context,
        mut set: Box<Expr>,
        name: &str,
        args: &[ast::Expr],
        pos: Pos,
    ) -> Result<Expr> {
        if matches!(set.ty, Type::Frozen(_)) && (name == "clear" || name == "pop" || name.ends_with("update") || matches!(name, "add" | "discard" | "remove")) {
            return err(pos, format!("{} has no method '{name}'", set.ty));
        }
        let (method, code) = match name {
            "add" | "discard" | "remove" => {
                let [value] = args else { return err(pos, format!("{name}() takes exactly one argument, got {}", args.len())) };
                let mut value = self.expr(cx, value)?;
                if let ("remove", Type::Set(_)) = (name, value.ty.some()) {
                    // The error has the set itself, not a frozenset.
                    let given = Given::plain(vec![*set, value]);
                    return self.call_directly(cx, &format!("_remove_set{MODULE_MARK}_builtins"), None, Some(given), pos);
                }
                if name == "discard" {
                    value = self.set_key(cx, &set, value);
                }
                self.item_value(cx, &mut set, &mut value)?;
                if name == "remove" {
                    self.can_miss(set.ty.item(), pos)?;
                }
                let method = match name {
                    "add" => Method::SetAdd,
                    "discard" => Method::SetDiscard,
                    _ => Method::SetRemove,
                };
                return Ok(Expr { kind: ExprKind::Method { method, object: set, args: vec![value] }, ty: Type::None, pos });
            }
            "pop" | "clear" | "copy" => {
                if !args.is_empty() {
                    return err(pos, format!("{name}() takes no arguments"));
                }
                let (method, ty) = match name {
                    "pop" => (Method::SetPop, set.ty.item()),
                    "clear" => (Method::SetClear, Type::None),
                    _ => (Method::SetCopy, set.ty),
                };
                if let ("copy", Type::Frozen(_)) = (name, set.ty) {
                    return Ok(*set);
                }
                if name == "pop" {
                    self.known_items(&set)?;
                }
                return Ok(Expr { kind: ExprKind::Method { method, object: set, args: Vec::new() }, ty, pos });
            }
            "update" => (Method::SetUpdate, 0),
            "intersection_update" => (Method::SetUpdate, 1),
            "difference_update" => (Method::SetUpdate, 2),
            "symmetric_difference_update" => (Method::SetUpdate, 3),
            "union" => (Method::SetCombine, 0),
            "intersection" => (Method::SetCombine, 1),
            "difference" => (Method::SetCombine, 2),
            "symmetric_difference" => (Method::SetCombine, 3),
            "issubset" => (Method::SetCompare, 0),
            "issuperset" => (Method::SetCompare, 2),
            "isdisjoint" => (Method::SetCompare, 4),
            _ => return err(pos, format!("{} has no method '{name}'", set.ty)),
        };
        if method == Method::SetCombine && code != 3 {
            // One after the other.
            let mut result = *set;
            if args.is_empty() {
                let ty = result.ty;
                let kind = ExprKind::Method { method: Method::SetCopy, object: Box::new(result), args: Vec::new() };
                return Ok(Expr { kind, ty, pos });
            }
            for arg in args {
                let (other, list) = self.set_operand(cx, arg)?;
                result = self.set_with(cx, method, result, code | list, other, pos)?;
            }
            return Ok(result);
        }
        if method == Method::SetUpdate && code != 3 && args.len() != 1 {
            // Everything is evaluated before the set changes.
            let mut values = vec![*set];
            let mut lists = Vec::new();
            for arg in args {
                let (other, list) = self.set_operand(cx, arg)?;
                values.push(other);
                lists.push(list);
            }
            return self.shared(cx, values, pos, |s, set, others| {
                let mut steps = Vec::new();
                for (other, list) in others.into_iter().zip(lists) {
                    let set = mixed::again(&set).expect("kept in a variable");
                    steps.push(s.set_with(cx, method, set, code | list, other, pos)?);
                }
                steps.push(Expr { kind: ExprKind::None, ty: Type::None, pos });
                Ok(steps)
            });
        }
        let [arg] = args else {
            return err(pos, format!("{name}() takes exactly one argument, got {}", args.len()));
        };
        let (other, list) = self.set_operand(cx, arg)?;
        self.set_with(cx, method, *set, code | list, other, pos)
    }
}
