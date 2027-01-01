//! Integers of any size.
//!
//! [`Type::Int`] is a machine number, such as a length or the variable of a loop over
//! a range. Whatever could need more than 64 bits is [`Type::Big`], so that nothing
//! can overflow. This is almost as fast, see `small_ints` in `src/codegen`. Where both
//! meet, the result is big. Where only a machine number makes sense, such as an index,
//! a big one is converted, which fails if it does not fit.

use super::*;

/// The value of an expression that only consists of numbers.
fn constant(expr: &Expr) -> Option<i128> {
    match &expr.kind {
        ExprKind::Int(n) if expr.ty == Type::Int => Some(*n as i128),
        ExprKind::BigInt(digits) => match digits[..] {
            [low] => Some(low as i128),
            [low, high] => i128::try_from((high as u128) << 64 | low as u128).ok(),
            _ => None,
        },
        ExprKind::Neg(inner) => constant(inner).and_then(i128::checked_neg),
        ExprKind::Binary { left, op, right } if expr.ty == Type::Int => calculate(constant(left)?, *op, constant(right)?),
        _ => None,
    }
}

/// The result, unless it is far too large, or there is an error.
fn calculate(a: i128, op: BinaryOp, b: i128) -> Option<i128> {
    match op {
        BinaryOp::Add => a.checked_add(b),
        BinaryOp::Sub => a.checked_sub(b),
        BinaryOp::Mul => a.checked_mul(b),
        BinaryOp::Pow => a.checked_pow(u32::try_from(b).ok()?),
        BinaryOp::Shl => a.checked_mul(1i128.checked_shl(u32::try_from(b).ok().filter(|b| *b < 127)?)?),
        BinaryOp::FloorDiv if b > 0 => Some(a.div_euclid(b)),
        BinaryOp::Mod if b > 0 => Some(a.rem_euclid(b)),
        _ => None,
    }
}

/// The value of an operator between constants, if it is large. It is then not
/// calculated again and again.
pub(super) fn folded(left: &Expr, op: BinaryOp, right: &Expr, pos: Pos) -> Option<Expr> {
    let result = calculate(constant(left)?, op, constant(right)?).filter(|n| i64::try_from(*n).is_err())?;
    let size = result.unsigned_abs();
    let mut digits = vec![size as u64, (size >> 64) as u64];
    digits.retain(|digit| *digit != 0 || size >> 64 != 0);
    let number = Expr { kind: ExprKind::BigInt(digits), ty: Type::Big, pos };
    Some(if result < 0 { Expr { kind: ExprKind::Neg(Box::new(number)), ty: Type::Big, pos } } else { number })
}

/// `text` holds hexadecimal digits.
pub(super) fn literal(text: &str) -> Vec<u64> {
    let digits = text.as_bytes().rchunks(16);
    digits.map(|part| u64::from_str_radix(std::str::from_utf8(part).expect("digits"), 16).expect("digits")).collect()
}

pub(super) fn wrap(builtin: Builtin, value: Expr, ty: Type) -> Expr {
    Expr { pos: value.pos, kind: ExprKind::Builtin { builtin, arg: Box::new(value) }, ty }
}

pub(super) fn widen(value: Expr) -> Expr {
    if value.ty == Type::Big { value } else { wrap(Builtin::Big, value, Type::Big) }
}

impl<'a> Analyzer<'a> {
    /// The type of a result that would be an int.
    pub(super) fn grown(&self, left: &Expr, op: BinaryOp, right: &Expr) -> Type {
        use BinaryOp::*;
        let (first, second) = (left.ty.some(), right.ty.some());
        let is_mask = |e: &Expr| matches!(e.kind, ExprKind::Int(0..)) || e.ty == Type::Bool;
        match op {
            // Only powers of -1, 0 and 1 would fit into 64 bits.
            Pow if matches!(right.kind, ExprKind::Int(64..)) => return Type::Big,
            // The result is not larger than the smaller number.
            Mod if second != Type::Big => return Type::Int,
            BitAnd if is_mask(left) || is_mask(right) => return Type::Int,
            _ => {}
        }
        if first == Type::Big || second == Type::Big {
            return Type::Big;
        }
        if !matches!(op, Add | Sub | Mul | Pow | Shl) {
            return if op == FloorDiv && self.may_overflow(right) { Type::Big } else { Type::Int };
        }
        if let (Some(a), Some(b)) = (constant(left), constant(right)) {
            // Errors are left to the program.
            let fits = calculate(a, op, b).map_or(b < 0, |n| i64::try_from(n).is_ok());
            return if fits { Type::Int } else { Type::Big };
        }
        Type::Big
    }

    /// Whether dividing the smallest int by a number can overflow.
    pub(super) fn may_overflow(&self, divisor: &Expr) -> bool {
        !matches!(divisor.kind, ExprKind::Int(n) if n != -1)
    }

    /// Prepares a value for a use that needs a machine number.
    pub(super) fn whole(&self, value: &mut Expr) {
        self.fit(value, Builtin::Narrow);
    }

    /// Like [`Self::whole`], where larger numbers mean the same as the largest.
    pub(super) fn clamp(&self, value: &mut Expr) {
        self.fit(value, Builtin::Clamp);
    }

    pub(super) fn fit(&self, value: &mut Expr, builtin: Builtin) {
        if value.ty != Type::Big {
            return;
        }
        if let ExprKind::Binary { left, op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul, right } = &value.kind {
            if [left, right].iter().all(|e| matches!(e.ty, Type::Int | Type::Bool)) && builtin != Builtin::Clamp {
                // Not worth a big number in between.
                value.ty = Type::Int;
                return;
            }
        }
        let inside = std::mem::replace(value, Expr { kind: ExprKind::None, ty: Type::None, pos: value.pos });
        *value = wrap(builtin, inside, Type::Int);
    }

    /// Types a method of an integer. `None` if there is no such method.
    pub(super) fn int_method(
        &mut self,
        cx: &mut Context,
        object: Expr,
        name: &str,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Option<Expr>> {
        let flag = |on| Expr { kind: ExprKind::Bool(on), ty: Type::Bool, pos };
        Ok(Some(match (name, args, keywords) {
            ("as_integer_ratio", [], []) => {
                let object = if object.ty == Type::Bool { wrap(Builtin::Int, object, Type::Int) } else { object };
                let ty = Type::tuple(vec![object.ty, Type::Int]);
                Expr { kind: ExprKind::Tuple(vec![object, Expr { kind: ExprKind::Int(1), ty: Type::Int, pos }]), ty, pos }
            }
            ("bit_length" | "bit_count", [], []) => {
                Self::method_call(Method::BigBits, widen(object), vec![flag(name == "bit_count")], Type::Int)
            }
            ("conjugate", [], []) => {
                let ty = if object.ty == Type::Big { Type::Big } else { Type::Int };
                wrap(if ty == Type::Big { Builtin::Big } else { Builtin::Int }, object, ty)
            }
            ("is_integer", [], []) => flag(true),
            ("to_bytes", ..) => {
                let len = Expr { kind: ExprKind::Int(1), ty: Type::Int, pos };
                let [len, order, signed] = self.byte_options(cx, args, keywords, Some(len), pos)?;
                Self::method_call(Method::BigToBytes, widen(object), vec![len, order, signed], Type::Bytes)
            }
            _ => return Ok(None),
        }))
    }

    /// Types `is_integer()`, `as_integer_ratio()` or `conjugate()` of a float.
    pub(super) fn float_method(&mut self, cx: &Context, object: Expr, name: &str, pos: Pos) -> Expr {
        match name {
            "is_integer" => Self::method_call(Method::FloatIsInteger, object, Vec::new(), Type::Bool),
            "as_integer_ratio" => {
                let (operands, mut parts) = self.keep(cx.instance, vec![object], pos);
                let first = parts.remove(0);
                let again = mixed::again(&first).expect("kept in a variable, or simple");
                let part = |object, second| {
                    let second = Expr { kind: ExprKind::Bool(second), ty: Type::Bool, pos };
                    Self::method_call(Method::FloatRatio, object, vec![second], Type::Big)
                };
                let ty = Type::tuple(vec![Type::Big; 2]);
                let pair = Expr { kind: ExprKind::Tuple(vec![part(first, false), part(again, true)]), ty, pos };
                Self::with_operands(operands, pair)
            }
            _ => object,
        }
    }

    /// `int.from_bytes(...)`
    pub(super) fn int_from_bytes(
        &mut self,
        cx: &mut Context,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Expr> {
        let Some((data, rest)) = args.split_first() else { return err(pos, "from_bytes() needs the bytes") };
        let data = self.new_bytes(cx, std::slice::from_ref(data), &[], pos)?;
        // As if there were a length.
        let mut all = vec![ast::Expr { kind: ast::ExprKind::Integer(0), pos }];
        all.extend(rest.iter().cloned());
        let [_, order, signed] = self.byte_options(cx, &all, keywords, None, pos)?;
        Ok(Self::method_call(Method::BigFromBytes, data, vec![order, signed], Type::Big))
    }

    /// The options `length`, `byteorder` and `signed`.
    fn byte_options(
        &mut self,
        cx: &mut Context,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        len: Option<Expr>,
        pos: Pos,
    ) -> Result<[Expr; 3]> {
        let zero = Expr { kind: ExprKind::Int(0), ty: Type::Int, pos };
        let mut options = [
            len.unwrap_or(zero),
            Expr { kind: ExprKind::Str("big".into()), ty: Type::Str, pos },
            Expr { kind: ExprKind::Bool(false), ty: Type::Bool, pos },
        ];
        if args.len() > 2 {
            return err(pos, "too many positional arguments");
        }
        let named = keywords.iter().map(|(name, value)| (["length", "byteorder", "signed"].iter().position(|n| n == name), value));
        for (at, value) in args.iter().enumerate().map(|(i, value)| (Some(i), value)).chain(named) {
            let Some(at) = at else { return err(value.pos, "there is no such option") };
            options[at] = match at {
                0 => self.index(cx, value)?,
                1 => {
                    let order = self.expr(cx, value)?;
                    if !matches!(order.ty, Type::Str | Type::Unknown) {
                        return err(value.pos, format!("byteorder must be str, not {}", order.ty));
                    }
                    order
                }
                _ => self.condition(cx, value)?,
            };
        }
        Ok(options)
    }
}
