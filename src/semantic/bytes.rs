//! Types `bytes`. Most of its methods are those of `str`, for a text in which
//! every byte is one character.

use super::*;

/// Whether this is a `bytearray` or `memoryview`, which most uses of bytes take too.
fn is_bytearray(ty: Type) -> bool {
    matches!(ty, Type::Class(class) if [BYTEARRAY, MEMORYVIEW].contains(&&class.0.name[..]))
}

impl<'a> Analyzer<'a> {
    pub(super) fn method_call(method: Method, object: Expr, args: Vec<Expr>, ty: Type) -> Expr {
        let pos = object.pos;
        Expr { kind: ExprKind::Method { method, object: Box::new(object), args }, ty, pos }
    }

    /// The text that stands for bytes.
    pub(super) fn as_text(data: Expr) -> Expr {
        let lines = Expr { kind: ExprKind::Bool(false), ty: Type::Bool, pos: data.pos };
        Self::method_call(Method::BytesToText, data, vec![lines], Type::Str)
    }

    /// The reverse, also for lists and tuples of text.
    pub(super) fn as_bytes(text: Expr) -> Expr {
        match text.ty {
            Type::Str => Self::method_call(Method::BytesFromText, text, Vec::new(), Type::Bytes),
            Type::List(Type::Str) => Self::method_call(Method::BytesList, text, Vec::new(), Type::Bytes.list()),
            Type::List(Type::Bytes) => Self::method_call(Method::BytesList, text, Vec::new(), Type::Str.list()),
            Type::Tuple(items) if items.contains(&Type::Str) => {
                let ty = Type::tuple(vec![Type::Bytes; items.len()]);
                Self::method_call(Method::BytesTuple, text, Vec::new(), ty)
            }
            _ => text,
        }
    }

    /// Makes bytes of a bytearray, for a use that takes both.
    pub(super) fn frozen_bytes(&mut self, cx: &Context, value: &mut Expr) -> Result<()> {
        if is_bytearray(value.ty) {
            let pos = value.pos;
            let object = std::mem::replace(value, Expr { kind: ExprKind::None, ty: Type::None, pos });
            *value = self.invoke(cx, object, "__bytes__", Given::plain(Vec::new()), 0, pos)?;
        }
        Ok(())
    }

    /// Types `data % values`.
    pub(super) fn bytes_percent(&mut self, cx: &Context, format: Expr, mut values: Expr, pos: Pos) -> Result<Expr> {
        match &mut values.kind {
            ExprKind::Tuple(items) => {
                for item in &mut *items {
                    self.frozen_bytes(cx, item)?;
                }
                values.ty = Type::tuple(items.iter().map(|item| item.ty).collect());
            }
            _ => self.frozen_bytes(cx, &mut values)?,
        }
        let is_object = |ty: &Type| matches!(ty.some(), Type::Class(_));
        if matches!(values.ty, Type::Optional(_)) || is_object(&values.ty) || matches!(values.ty, Type::Tuple(items) if items.iter().any(is_object)) {
            return err(pos, format!("cannot format {} here", values.ty));
        }
        let result = percent(Method::BytesPercent, Self::as_text(format), values, pos);
        Ok(Expr { pos, ..Self::as_bytes(result) })
    }

    /// Types an argument of a method that `str` and `bytes` share, as text.
    pub(super) fn part(&mut self, cx: &mut Context, arg: &ast::Expr, of: Type, number: bool) -> Result<Expr> {
        if of == Type::Str {
            return self.argument(cx, arg, Type::Str);
        }
        let mut value = self.expr(cx, arg)?;
        self.some(&mut value, "TypeError: a bytes-like object is required, not 'NoneType'");
        self.frozen_bytes(cx, &mut value)?;
        match value.ty {
            Type::Bytes => Ok(Self::as_text(value)),
            Type::Int | Type::Bool if number => Ok(Self::method_call(Method::BytesOfInt, value, Vec::new(), Type::Str)),
            Type::Unknown => Ok(Expr { ty: Type::Str, ..value }),
            ty => err(value.pos, format!("expected bytes here, found {ty}")),
        }
    }

    pub(super) fn bytes_method(
        &mut self,
        cx: &mut Context,
        object: Box<Expr>,
        name: &str,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Expr> {
        match (name, args) {
            ("decode", _) => return self.recode(cx, *object, name, args, keywords),
            ("hex", []) => return Ok(Self::method_call(Method::BytesHex, *object, Vec::new(), Type::Str)),
            ("isascii", []) => return Ok(Self::method_call(Method::BytesIsAscii, *object, Vec::new(), Type::Bool)),
            ("isdecimal" | "isnumeric" | "isidentifier" | "isprintable" | "casefold" | "encode" | "format" | "format_map", _) => {
                return err(pos, format!("'bytes' object has no attribute '{name}'"));
            }
            _ => {}
        }
        if let ("join", [parts]) = (name, args) {
            // Every item of `b"".join(items)` can be a bytearray instead. This is
            // `b"".join([part if isinstance(part, bytes) else bytes(part) for part in items])`.
            let ty = self.type_of(cx, parts)?;
            let items = match ty {
                Type::Tuple(items) => items.to_vec(),
                _ => ty.item().members(),
            };
            if items.iter().any(|ty| is_bytearray(*ty)) && items.iter().all(|ty| is_bytearray(*ty) || *ty == Type::Bytes) {
                let name = |name: &str| ast::Expr { kind: ast::ExprKind::Name(name.into()), pos };
                let call = |function: &str, args| {
                    let kind = ast::ExprKind::Call { function: function.into(), args, keywords: Vec::new() };
                    Box::new(ast::Expr { kind, pos })
                };
                let item = ast::ExprKind::Conditional {
                    condition: call("isinstance", vec![name("part"), name("bytes")]),
                    then_value: Box::new(name("part")),
                    else_value: call("bytes", vec![name("part")]),
                };
                let clause = ast::Clause { target: name("part"), iterable: parts.clone(), conditions: Vec::new() };
                let list = self.comprehension(cx, &ast::Expr { kind: item, pos }, None, &[clause], pos)?;
                let args = vec![Self::as_bytes(list)];
                let joined = Self::method_call(Method::StrJoin, Self::as_text(*object), args, Type::Str);
                return Ok(Self::as_bytes(joined));
            }
        }
        let mut text = Self::as_text(*object);
        if let (ExprKind::Method { args, .. }, "splitlines") = (&mut text.kind, name) {
            args[0].kind = ExprKind::Bool(true);
        }
        let result = self.text_method(cx, Box::new(text), name, args, keywords, Type::Bytes, pos)?;
        Ok(Self::as_bytes(result))
    }

    /// `text.encode()` and `data.decode()`, also as `bytes(text, "utf-8")` and
    /// `str(data, "utf-8")`.
    pub(super) fn recode(
        &mut self,
        cx: &mut Context,
        object: Expr,
        name: &str,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
    ) -> Result<Expr> {
        let pos = object.pos;
        let mut given = [args.first(), args.get(1)];
        if let Some(more) = args.get(2) {
            return err(more.pos, format!("{name}() takes at most two arguments"));
        }
        for (keyword, value) in keywords {
            match keyword.as_str() {
                "encoding" if given[0].is_none() => given[0] = Some(value),
                "errors" if given[1].is_none() => given[1] = Some(value),
                _ => return err(value.pos, format!("'{name}' does not accept '{keyword}' here")),
            }
        }
        let mut options = Vec::new();
        for (value, default) in given.into_iter().zip(["utf-8", "strict"]) {
            options.push(match value {
                Some(value) => self.argument(cx, value, Type::Str)?,
                None => Expr { kind: ExprKind::Str(default.into()), ty: Type::Str, pos },
            });
        }
        Ok(match object.ty {
            Type::Bytes => Self::method_call(Method::BytesDecode, object, options, Type::Str),
            _ => Self::method_call(Method::StrEncode, object, options, Type::Bytes),
        })
    }

    /// Types `bytes(...)`.
    pub(super) fn new_bytes(
        &mut self,
        cx: &mut Context,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Expr> {
        let Some((source, options)) = args.split_first() else {
            return Ok(Self::as_bytes(Expr { kind: ExprKind::Str(String::new()), ty: Type::Str, pos }));
        };
        let is_range = self.is_builtin_call(source, "range");
        let mut value = if is_range { self.sequence(cx, source)? } else { self.list_or(cx, source)? };
        self.some(&mut value, "TypeError: cannot convert 'NoneType' object to bytes");
        if let (Type::Class(class), []) = (value.ty, options) {
            if self.has_method(class, "__bytes__") {
                let data = self.invoke(cx, value, "__bytes__", Given::plain(Vec::new()), 0, pos)?;
                if !matches!(data.ty, Type::Bytes | Type::Unknown) {
                    return err(pos, format!("'__bytes__' must return bytes, not {}", data.ty));
                }
                return Ok(data);
            }
            self.as_index(cx, &mut value)?;
        }
        match value.ty {
            Type::Str if options.is_empty() && keywords.is_empty() => {
                return err(pos, "string argument without an encoding");
            }
            Type::Str => return self.recode(cx, value, "bytes", options, keywords),
            _ if !options.is_empty() || !keywords.is_empty() => {
                return err(pos, "an encoding only works with a string argument");
            }
            Type::Bytes => return Ok(value),
            Type::Int | Type::Big | Type::Bool => {
                self.fit(&mut value, Builtin::Narrow);
                return Ok(Self::method_call(Method::BytesZeros, value, Vec::new(), Type::Bytes));
            }
            Type::Unknown => return Ok(Expr { kind: ExprKind::None, ty: Type::Bytes, pos }),
            _ => {}
        }
        let mut list = if is_range { value } else { self.sequence(cx, source)? };
        if list.ty == Type::Bool.list() {
            return Ok(Self::method_call(Method::BytesOfList, list, Vec::new(), Type::Bytes));
        }
        if !list.ty.suits(Type::Int.list()) {
            return err(list.pos, format!("bytes() needs integers, not {}", list.ty));
        }
        self.refine(cx, &mut list, Type::Int.list());
        Ok(Self::method_call(Method::BytesOfList, list, Vec::new(), Type::Bytes))
    }

    /// Types `bytes.fromhex(...)`.
    pub(super) fn bytes_function(
        &mut self,
        cx: &mut Context,
        object: &ast::Expr,
        name: &str,
        args: &[ast::Expr],
    ) -> Result<Option<Expr>> {
        match (self.builtin_type(cx, object), name, args) {
            (Some("bytes"), "fromhex", [text]) => {
                let text = self.argument(cx, text, Type::Str)?;
                Ok(Some(Self::method_call(Method::BytesFromHex, text, Vec::new(), Type::Bytes)))
            }
            _ => Ok(None),
        }
    }

    /// Types an operator with bytes as the first operand, or the second one of
    /// `*`. `None` if it has none.
    pub(super) fn bytes_binary(&mut self, left: &Expr, op: BinaryOp, right: &Expr) -> Option<Type> {
        let whole = |ty| matches!(ty, Type::Int | Type::Bool);
        match (left.ty.some(), op, right.ty.some()) {
            (Type::Bytes, BinaryOp::Add, Type::Bytes) => Some(Type::Bytes),
            (Type::Bytes, BinaryOp::Mul, other) | (other, BinaryOp::Mul, Type::Bytes) if whole(other) => Some(Type::Bytes),
            _ => None,
        }
    }
}
