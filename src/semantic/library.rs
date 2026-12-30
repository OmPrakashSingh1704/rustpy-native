//! String methods, and builtins that are one call to the runtime.

use super::*;

/// The codes of `py_str_is` in the runtime.
const QUESTIONS: &[&str] = &[
    "isdigit", "isdecimal", "isnumeric", "isalpha", "isalnum", "isspace", "isupper", "islower", "istitle", "isascii",
];

/// The codes of `py_str_case` in the runtime.
const CASES: &[&str] = &["title", "capitalize", "swapcase"];

impl<'a> Analyzer<'a> {
    pub(super) fn string_method(
        &mut self,
        cx: &mut Context,
        object: Box<Expr>,
        name: &str,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Expr> {
        // The parameters that can be given by name.
        let names: &[&str] = match name {
            "split" | "rsplit" => &["sep", "maxsplit"],
            "splitlines" => &["keepends"],
            "replace" => &["", "", "count"],
            _ => &[],
        };
        let mut given: Vec<Option<&ast::Expr>> = args.iter().map(Some).collect();
        for (keyword, value) in keywords {
            let Some(at) = names.iter().position(|name| name == keyword) else {
                return err(value.pos, format!("'{name}' has no option '{keyword}' here"));
            };
            if at < args.len() {
                return err(value.pos, format!("'{keyword}' is given twice"));
            }
            given.resize(given.len().max(at + 1), None);
            given[at] = Some(value);
        }

        let int = |n| Expr { kind: ExprKind::Int(n), ty: Type::Int, pos };
        let bool = |b| Expr { kind: ExprKind::Bool(b), ty: Type::Bool, pos };
        let from_right = bool(name.starts_with('r'));
        let sides = match name {
            "lstrip" | "rjust" => 1,
            "rstrip" | "ljust" => 2,
            _ => 3,
        };
        let is_none = |arg: &ast::Expr| matches!(arg.kind, ast::ExprKind::None);
        let (method, args, ty) = match (name, &given[..]) {
            ("upper", []) => (Method::StrUpper, vec![], Type::Str),
            ("lower", []) => (Method::StrLower, vec![], Type::Str),
            ("strip" | "lstrip" | "rstrip", []) => (Method::StrStrip, vec![int(sides)], Type::Str),
            ("strip" | "lstrip" | "rstrip", [Some(chars)]) => {
                (Method::StrStripOf, vec![self.argument(cx, chars, Type::Str)?, int(sides)], Type::Str)
            }
            ("split" | "rsplit", [] | [_] | [_, _]) => {
                let separator = given.first().copied().flatten().filter(|arg| !is_none(arg));
                let separator = separator.map(|arg| self.argument(cx, arg, Type::Str)).transpose()?;
                let most = given.get(1).copied().flatten().map_or(Ok(int(-1)), |arg| self.index(cx, arg))?;
                match separator {
                    Some(separator) => (Method::StrSplitOn, vec![separator, most, from_right], Type::Str.list()),
                    None => (Method::StrSplit, vec![most, from_right], Type::Str.list()),
                }
            }
            ("splitlines", []) => (Method::StrLines, vec![bool(false)], Type::Str.list()),
            ("splitlines", [Some(keep)]) => (Method::StrLines, vec![self.condition(cx, keep)?], Type::Str.list()),
            ("partition" | "rpartition", [Some(separator)]) => {
                let separator = self.argument(cx, separator, Type::Str)?;
                (Method::StrPartition, vec![separator, from_right], Type::tuple(vec![Type::Str; 3]))
            }
            ("join", [Some(parts)]) => {
                let mut parts = self.sequence(cx, parts)?;
                if parts.ty.merge(Type::Str.list()).is_none() {
                    return err(parts.pos, format!("join() needs strings, not {}", parts.ty));
                }
                self.refine(cx, &mut parts, Type::Str.list());
                (Method::StrJoin, vec![parts], Type::Str)
            }
            ("replace", [Some(old), Some(new)] | [Some(old), Some(new), Some(_)]) => {
                let (old, new) = (self.argument(cx, old, Type::Str)?, self.argument(cx, new, Type::Str)?);
                let most = given.get(2).copied().flatten().map_or(Ok(int(-1)), |arg| self.index(cx, arg))?;
                (Method::StrReplace, vec![old, new, most], Type::Str)
            }
            ("startswith", [Some(part)]) => {
                (Method::StrStartsWith, vec![self.argument(cx, part, Type::Str)?], Type::Bool)
            }
            ("endswith", [Some(part)]) => (Method::StrEndsWith, vec![self.argument(cx, part, Type::Str)?], Type::Bool),
            ("removeprefix" | "removesuffix", [Some(part)]) => {
                let part = self.argument(cx, part, Type::Str)?;
                (Method::StrRemove, vec![part, bool(name == "removesuffix")], Type::Str)
            }
            ("find" | "rfind" | "index" | "rindex" | "count", [Some(part), bounds @ ..]) if bounds.len() <= 2 => {
                let mut args = vec![self.argument(cx, part, Type::Str)?];
                for (i, default) in [0, i64::MAX].into_iter().enumerate() {
                    let bound = bounds.get(i).copied().flatten().filter(|arg| !is_none(arg));
                    args.push(bound.map_or(Ok(int(default)), |arg| self.index(cx, arg))?);
                }
                if name == "count" {
                    (Method::StrCount, args, Type::Int)
                } else {
                    args.push(int(name.starts_with('r') as i64 + 2 * name.ends_with("index") as i64));
                    (Method::StrFind, args, Type::Int)
                }
            }
            ("center" | "ljust" | "rjust", [Some(width)] | [Some(width), Some(_)]) => {
                let width = self.index(cx, width)?;
                let fill = match given.get(1).copied().flatten() {
                    Some(fill) => self.argument(cx, fill, Type::Str)?,
                    None => Expr { kind: ExprKind::Str(" ".into()), ty: Type::Str, pos },
                };
                (Method::StrPad, vec![width, fill, int(sides)], Type::Str)
            }
            ("zfill", [Some(width)]) => (Method::StrZeros, vec![self.index(cx, width)?], Type::Str),
            (_, []) if CASES.contains(&name) => {
                let which = CASES.iter().position(|case| *case == name).expect("checked");
                (Method::StrCase, vec![int(which as i64)], Type::Str)
            }
            (_, []) if QUESTIONS.contains(&name) => {
                let which = QUESTIONS.iter().position(|question| *question == name).expect("checked");
                (Method::StrIs, vec![int(which as i64)], Type::Bool)
            }
            _ => {
                let count = given.len();
                return err(pos, format!("method '{name}' of str with {count} argument(s) is not supported yet"));
            }
        };
        Ok(Expr { kind: ExprKind::Method { method, object, args }, ty, pos })
    }

    /// Types the call of a builtin that takes numbers or text. Gives the
    /// arguments back if it is another builtin.
    pub(super) fn library_call(
        &mut self,
        cx: &mut Context,
        name: &str,
        mut args: Vec<Expr>,
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<std::result::Result<Expr, Vec<Expr>>> {
        if !matches!((name, args.len()), ("int", 1 | 2) | ("float", 1) | ("input" | "round" | "ord" | "chr" | "divmod" | "pow", _)) {
            return Ok(Err(args));
        }
        for (keyword, value) in keywords {
            // Both are the second parameter.
            if args.len() != 1 || !matches!((name, keyword.as_str()), ("round", "ndigits") | ("int", "base")) {
                return err(value.pos, format!("{name}() has no option '{keyword}' here"));
            }
            args.push(self.expr(cx, value)?);
        }
        if name != "input" {
            args.iter_mut().for_each(|arg| self.soften(arg));
        }
        let types: Vec<Type> = args.iter().map(|arg| arg.ty).collect();
        let whole = |ty: &Type| matches!(ty, Type::Int | Type::Bool);
        let (method, ty) = match (name, &types[..]) {
            ("int" | "float", [ty]) if *ty != Type::Str => return Ok(Err(args)),
            ("int", [Type::Str]) => {
                args.push(Expr { kind: ExprKind::Int(10), ty: Type::Int, pos });
                (Method::StrToInt, Type::Int)
            }
            ("int", [Type::Str, base]) if whole(base) => (Method::StrToInt, Type::Int),
            ("float", [Type::Str]) => (Method::StrToFloat, Type::Float),
            ("input", [] | [_]) => {
                let prompt = match args.pop() {
                    Some(prompt) if prompt.ty == Type::Str => prompt,
                    Some(prompt) => {
                        let pos = prompt.pos;
                        Expr { kind: ExprKind::Builtin { builtin: Builtin::Str, arg: Box::new(prompt) }, ty: Type::Str, pos }
                    }
                    None => Expr { kind: ExprKind::Str(String::new()), ty: Type::Str, pos },
                };
                args.push(prompt);
                (Method::Input, Type::Str)
            }
            ("ord", [Type::Str]) => (Method::Ord, Type::Int),
            ("chr", [code]) if whole(code) => (Method::Chr, Type::Str),
            ("round", [Type::Float]) => (Method::RoundFloat, Type::Int),
            ("round", [Type::Float, digits]) if whole(digits) => (Method::RoundFloatTo, Type::Float),
            ("round", [number]) if whole(number) => {
                let arg = Box::new(args.remove(0));
                return Ok(Ok(Expr { kind: ExprKind::Builtin { builtin: Builtin::Int, arg }, ty: Type::Int, pos }));
            }
            ("round", [number, digits]) if whole(number) && whole(digits) => (Method::RoundInt, Type::Int),
            ("pow", [a, b, c]) if whole(a) && whole(b) && whole(c) => (Method::PowMod, Type::Int),
            ("divmod", [a, b]) if a.is_numeric() && b.is_numeric() => {
                let part = if types.contains(&Type::Float) { Type::Float } else { Type::Int };
                let (right, left) = (Box::new(args.remove(1)), Box::new(args.remove(0)));
                let ty = Type::tuple(vec![part, part]);
                return Ok(Ok(Expr { kind: ExprKind::DivMod { left, right }, ty, pos }));
            }
            _ if types.contains(&Type::Unknown) => {
                let ty = match (name, types.len()) {
                    ("int" | "ord", _) | ("round", 1) | ("pow", 3) => Type::Int,
                    ("chr", _) => Type::Str,
                    _ => Type::Unknown,
                };
                return Ok(Ok(Expr { kind: ExprKind::None, ty, pos }));
            }
            _ => {
                let types: Vec<String> = types.iter().map(Type::to_string).collect();
                return err(pos, format!("{name}() does not support these arguments: ({})", types.join(", ")));
            }
        };
        let object = Box::new(args.remove(0));
        Ok(Ok(Expr { kind: ExprKind::Method { method, object, args }, ty, pos }))
    }
}
