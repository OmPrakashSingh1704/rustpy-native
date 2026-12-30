//! Complex numbers.

use super::*;

impl<'a> Analyzer<'a> {
    pub(super) fn new_complex(real: Expr, imag: Expr, pos: Pos) -> Expr {
        let float = |value: Expr| if value.ty == Type::Float { value } else { bigint::wrap(Builtin::Float, value, Type::Float) };
        Self::method_call(Method::ComplexNew, Expr { pos, ..float(real) }, vec![float(imag)], Type::Complex)
    }

    /// A literal such as `2j`.
    pub(super) fn imaginary(n: f64, pos: Pos) -> Expr {
        let float = |n| Expr { kind: ExprKind::Float(n), ty: Type::Float, pos };
        Self::new_complex(float(0.0), float(n), pos)
    }

    fn as_complex(value: Expr) -> Expr {
        let pos = value.pos;
        let zero = Expr { kind: ExprKind::Float(0.0), ty: Type::Float, pos };
        if value.ty == Type::Complex { value } else { Self::new_complex(value, zero, pos) }
    }

    /// Types an operator of which one operand is a complex number.
    pub(super) fn complex_binary(&mut self, mut left: Expr, op: BinaryOp, mut right: Expr, pos: Pos) -> Result<Expr> {
        let code = match op {
            BinaryOp::Add => 0,
            BinaryOp::Sub => 1,
            BinaryOp::Mul => 2,
            BinaryOp::Div => 3,
            BinaryOp::Pow => 4,
            _ => return err(pos, format!("unsupported operand types for {}: {} and {}", op.symbol(), left.ty, right.ty)),
        };
        let (a, b) = (left.ty.python_name(), right.ty.python_name());
        self.some(&mut left, optional::operand_error(op, false, "NoneType", &b));
        self.some(&mut right, optional::operand_error(op, false, &a, "NoneType"));
        if left.ty == Type::Unknown || right.ty == Type::Unknown {
            return Ok(Expr { kind: ExprKind::None, ty: Type::Unknown, pos });
        }
        for value in [&left, &right] {
            if !value.ty.is_numeric() && value.ty != Type::Complex {
                return err(pos, format!("unsupported operand types for {}: {} and {}", op.symbol(), left.ty, right.ty));
            }
        }
        let code = Expr { kind: ExprKind::Int(code), ty: Type::Int, pos };
        let object = Expr { pos, ..Self::as_complex(left) };
        Ok(Self::method_call(Method::ComplexOp, object, vec![Self::as_complex(right), code], Type::Complex))
    }

    pub(super) fn complex_part(value: Expr, part: i64) -> Expr {
        let part = Expr { kind: ExprKind::Int(part), ty: Type::Int, pos: value.pos };
        Self::method_call(Method::ComplexPart, value, vec![part], Type::Float)
    }

    /// `-z` or `z.conjugate()`
    pub(super) fn complex_neg(value: Expr, conjugate: bool) -> Expr {
        let conjugate = Expr { kind: ExprKind::Bool(conjugate), ty: Type::Bool, pos: value.pos };
        Self::method_call(Method::ComplexNeg, value, vec![conjugate], Type::Complex)
    }

    /// Types `complex(...)`.
    pub(super) fn complex_call(&mut self, mut args: Vec<Expr>, pos: Pos) -> Result<Expr> {
        let zero = Expr { kind: ExprKind::Float(0.0), ty: Type::Float, pos };
        for arg in &mut args {
            self.some(arg, "TypeError: complex() first argument must be a string or a number, not 'NoneType'");
        }
        if args.iter().any(|arg| arg.ty == Type::Unknown) {
            return Ok(Expr { kind: ExprKind::None, ty: Type::Complex, pos });
        }
        let is_number = |arg: &Expr| arg.ty.is_numeric() || arg.ty == Type::Complex;
        let mut args = args.into_iter();
        match (args.next(), args.next(), args.next()) {
            (None, ..) => Ok(Self::as_complex(zero)),
            (Some(text), None, _) if text.ty == Type::Str => Ok(Self::method_call(Method::StrToComplex, text, Vec::new(), Type::Complex)),
            (Some(value), None, _) if is_number(&value) => Ok(Self::as_complex(value)),
            (Some(real), Some(imag), None) if real.ty.is_numeric() && imag.ty.is_numeric() => Ok(Self::new_complex(real, imag, pos)),
            (Some(real), Some(imag), None) if is_number(&real) && is_number(&imag) => {
                let code = Expr { kind: ExprKind::Int(if real.ty == Type::Complex { 5 } else { 6 }), ty: Type::Int, pos };
                Ok(Self::method_call(Method::ComplexOp, Self::as_complex(real), vec![Self::as_complex(imag), code], Type::Complex))
            }
            _ => err(pos, "complex() takes up to two numbers, or one string"),
        }
    }
}
