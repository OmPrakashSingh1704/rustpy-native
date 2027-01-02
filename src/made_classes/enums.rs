//! `class Color(Enum)`: each member becomes a class variable that holds an object.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Plain,
    /// `IntEnum`
    Int,
    /// `StrEnum`
    Text,
    /// `class Color(int, Enum)`, which shows its objects like a plain enum.
    MixedInt,
    MixedText,
    Flag,
    IntFlag,
}

impl Kind {
    fn is_int(self) -> bool {
        matches!(self, Kind::Int | Kind::MixedInt | Kind::IntFlag)
    }

    fn is_flag(self) -> bool {
        matches!(self, Kind::Flag | Kind::IntFlag)
    }

    fn is_text(self) -> bool {
        matches!(self, Kind::Text | Kind::MixedText)
    }
}

struct Member {
    name: String,
    value: Expr,
    pos: Pos,
}

/// A value that is known now.
#[derive(Debug, Clone, PartialEq)]
enum Constant {
    /// Also for bools and whole floats, which are equal to numbers.
    Int(i64),
    Other(ExprKind),
    Tuple(Vec<Constant>),
}

fn constant(expr: &Expr) -> Option<Constant> {
    Some(match &expr.kind {
        ExprKind::Integer(value) => Constant::Int(*value),
        ExprKind::Bool(value) => Constant::Int(*value as i64),
        ExprKind::Float(value) if value.fract() == 0.0 && value.abs() < 1e15 => Constant::Int(*value as i64),
        kind @ (ExprKind::Float(_) | ExprKind::Str(_) | ExprKind::Bytes(_) | ExprKind::None) => Constant::Other(kind.clone()),
        ExprKind::Unary { op: UnaryOp::Neg, operand } => match constant(operand)? {
            Constant::Int(value) => Constant::Int(value.checked_neg()?),
            Constant::Other(ExprKind::Float(value)) => Constant::Other(ExprKind::Float(-value)),
            _ => return None,
        },
        ExprKind::Tuple(items) => Constant::Tuple(items.iter().map(constant).collect::<Option<_>>()?),
        _ => return None,
    })
}

/// Works out numbers such as `1 << 2` and `READ | WRITE`.
fn number(expr: &Expr, members: &[Member]) -> Option<i64> {
    match &expr.kind {
        ExprKind::Integer(value) => Some(*value),
        ExprKind::Name(name) => match members.iter().find(|member| member.name == *name)?.value.kind {
            ExprKind::Integer(value) => Some(value),
            _ => None,
        },
        ExprKind::Unary { op: UnaryOp::Neg, operand } => number(operand, members)?.checked_neg(),
        ExprKind::Binary { op, left, right } => {
            let (left, right) = (number(left, members)?, number(right, members)?);
            match op {
                BinaryOp::Add => left.checked_add(right),
                BinaryOp::Sub => left.checked_sub(right),
                BinaryOp::Mul => left.checked_mul(right),
                BinaryOp::BitOr => Some(left | right),
                BinaryOp::BitAnd => Some(left & right),
                BinaryOp::BitXor => Some(left ^ right),
                BinaryOp::Shl if (0..62).contains(&right) && left >= 0 && left.leading_zeros() as i64 > right + 1 => Some(left << right),
                BinaryOp::Pow => left.checked_pow(u32::try_from(right).ok()?),
                _ => None,
            }
        }
        _ => None,
    }
}

/// A bool is not shown like the number that it is equal to.
fn is_plain_number(expr: &Expr) -> bool {
    matches!(expr.kind, ExprKind::Integer(_))
}

impl Walker<'_> {
    pub(super) fn enumeration(&self, def: &mut ClassDef, info: &mut Info, place: &Place) -> Result<()> {
        let mut kind = None;
        for base in &info.bases {
            kind = kind.or(match base.as_str() {
                "Enum¦enum" => Some(Kind::Plain),
                "IntEnum¦enum" => Some(Kind::Int),
                "StrEnum¦enum" => Some(Kind::Text),
                "Flag¦enum" => Some(Kind::Flag),
                "IntFlag¦enum" => Some(Kind::IntFlag),
                _ => {
                    let base = self.info(base);
                    if base.is_some_and(|base| base.has_members) {
                        return err(place.pos, format!("TypeError: <enum '{}'> cannot extend an enum that has members", def.name));
                    }
                    base.and_then(|base| base.enumeration)
                }
            });
        }
        let Some(mut kind) = kind else { return Ok(()) };
        // Types such as in `class Color(str, Enum)`.
        let mixed = |name: &str| self.resolve(name).is_none() && ["int", "str", "float", "bytes", "tuple"].contains(&name);
        if let Some(at) = def.bases.iter().position(|(name, _)| mixed(name)) {
            kind = match (def.bases[at].0.as_str(), kind) {
                ("int", Kind::Plain | Kind::MixedInt) => Kind::MixedInt,
                ("str", Kind::Plain | Kind::MixedText) => Kind::MixedText,
                ("int", Kind::Int | Kind::IntFlag) | ("str", Kind::Text) => kind,
                (name, _) => return err(def.bases[at].1, format!("an enum that is also a {name} is not supported yet")),
            };
            def.bases.remove(at);
        }
        info.enumeration = Some(kind);
        for name in ["__new__", "_generate_next_value_"] {
            if info.methods.contains(name) {
                return err(place.pos, format!("'{name}' in an enum is not supported yet"));
            }
        }

        let members = self.members(def, kind)?;
        if members.is_empty() {
            return Ok(());
        }
        info.has_members = true;
        self.complete(def, info, place, kind, members)
    }

    /// Takes the members out of the body.
    fn members(&self, def: &mut ClassDef, kind: Kind) -> Result<Vec<Member>> {
        let mut members: Vec<Member> = Vec::new();
        let mut rest = Vec::new();
        for stmt in std::mem::take(&mut def.body) {
            let pos = stmt.pos;
            let (name, value) = match stmt.kind {
                StmtKind::Assign { name, value, .. } if !name.starts_with('_') && !matches!(value.kind, ExprKind::Lambda(_)) => (name, value),
                StmtKind::Unpack { .. } => return err(pos, "each member of an enum needs a statement of its own"),
                StmtKind::Assign { ref name, .. } if name == "_ignore_" || name == "_order_" => {
                    return err(pos, format!("'{name}' in an enum is not supported yet"));
                }
                _ => {
                    rest.push(stmt);
                    continue;
                }
            };
            if members.iter().any(|member| member.name == name) {
                return err(pos, format!("TypeError: '{name}' already defined"));
            }
            if name == "name" || name == "value" {
                return err(pos, format!("a member of an enum called '{name}' is not supported"));
            }
            let is_auto = self.call(&value).is_some_and(|(function, args, _)| function == "auto¦enum" && args.is_empty());
            let is_simple = matches!(value.kind, ExprKind::Binary { .. } | ExprKind::Name(_) | ExprKind::Unary { .. });
            let value = if is_auto {
                Expr { kind: next_value(&name, &members, kind, pos)?, pos: value.pos }
            } else if let (true, Some(number)) = (is_simple, number(&value, &members)) {
                Expr { kind: ExprKind::Integer(number), pos: value.pos }
            } else if mentions(&value, &|name| members.iter().any(|member| member.name == name)) {
                return err(value.pos, "the value of a member of an enum can only use other members in calculations with whole numbers");
            } else {
                value
            };
            let wrong = match kind {
                Kind::Int | Kind::MixedInt | Kind::Flag | Kind::IntFlag => constant(&value).is_some() && !is_plain_number(&value),
                Kind::Text | Kind::MixedText => constant(&value).is_some() && !matches!(value.kind, ExprKind::Str(_)),
                Kind::Plain => false,
            };
            if wrong {
                return err(value.pos, "a value of another type in such an enum is not supported");
            }
            members.push(Member { name, value, pos });
        }
        def.body = rest;
        Ok(members)
    }

    fn complete(&self, def: &mut ClassDef, info: &mut Info, place: &Place, kind: Kind, members: Vec<Member>) -> Result<()> {
        let path = &place.path;
        // Members with the value of an earlier one are other names for that.
        let constants: Vec<Option<Constant>> = members.iter().map(|member| constant(&member.value)).collect();
        let original = |i: usize| {
            let first = constants[i].as_ref().and_then(|value| constants[..i].iter().position(|other| other.as_ref() == Some(value)));
            first.unwrap_or(i)
        };
        let unknown = constants.iter().filter(|value| value.is_none()).count();
        let single = |member: &Member| matches!(member.value.kind, ExprKind::Integer(value) if value > 0 && value & (value - 1) == 0);
        let listed: Vec<&Member> = members
            .iter()
            .enumerate()
            .filter(|(i, member)| original(*i) == *i && (!kind.is_flag() || single(member)))
            .map(|(_, member)| member)
            .collect();

        let mut text = String::new();
        let own_init = info.methods.contains("__init__");
        let tuples = members.iter().filter(|member| matches!(member.value.kind, ExprKind::Tuple(_))).count();
        if own_init {
            if tuples != 0 && tuples != members.len() {
                return err(place.pos, "the values of an enum with __init__ must all be tuples here, or none");
            }
            for stmt in &mut def.body {
                if let StmtKind::FunctionDef(method) = &mut stmt.kind {
                    if method.name == "__init__" {
                        method.name = "_enum_init".into();
                    }
                }
            }
            info.methods.remove("__init__");
            let star = if tuples == 0 { "" } else { "*" };
            text += &format!("    def __init__(self, name, value):\n        self.name = name\n        self.value = value\n        self._enum_init({star}value)\n");
        } else {
            text += "    def __init__(self, name, value):\n        self.name = name\n        self.value = value\n";
        }
        text += "    @property\n    def _name_(self):\n        return self.name\n    @property\n    def _value_(self):\n        return self.value\n";
        let list = |members: &[&Member]| members.iter().map(|member| format!("{path}.{}", member.name)).collect::<Vec<_>>().join(", ");
        text += &format!("    @staticmethod\n    def {MEMBERS}():\n        return [{}]\n", list(&listed));
        text += &format!("    @staticmethod\n    def {NAMED}(name):\n");
        for member in &members {
            text += &format!("        if name == '{0}':\n            return {path}.{0}\n", member.name);
        }
        text += "        raise KeyError(name)\n";
        text += &format!(
            "    @staticmethod\n    def {DICT}():\n        return {{{}}}\n",
            members.iter().map(|member| format!("'{0}': {path}.{0}, ", member.name)).collect::<String>()
        );
        let every: Vec<&Member> = (0..members.len()).filter(|i| original(*i) == *i).map(|i| &members[i]).collect();
        text += &format!(
            "    @staticmethod\n    def {HAS}(value):\n        if isinstance(value, {path}):\n            return True\n        for member in [{}]:\n            if member.value == value:\n                return True\n        return {}\n",
            list(&every),
            if kind == Kind::IntFlag { "isinstance(value, int)" } else { "False" }
        );
        text += &format!(
            "    @staticmethod\n    def {FIND}(value):\n        if isinstance(value, {path}):\n            return value\n        for member in [{}]:\n            if member.value == value:\n                return member\n",
            list(&every)
        );
        if info.methods.contains("_missing_") {
            text += &format!("        found = {path}._missing_(value)\n        if found is not None:\n            return found\n");
        }
        let error = format!("raise ValueError(f\"{{value!r}} is not a valid {}\")\n", place.title);
        if kind.is_flag() {
            let all = members.iter().map(|member| if let ExprKind::Integer(value) = member.value.kind { value } else { 0 }).fold(0, |all, value| all | value);
            if kind == Kind::IntFlag {
                // Bits that no member has are kept.
                let bits = if all == 0 { 0 } else { u64::MAX >> (all as u64).leading_zeros() };
                text += &format!("        if isinstance(value, int):\n            if value < 0:\n                return {path}.{FIND}(max({}, 1 << value.bit_length()) + value)\n", bits + 1);
                text += &format!("            other = value & ~{all}\n            if other:\n                names = [member.name for member in [{}] if member.value and member.value & value == member.value]\n", list(&every));
                text += &format!("                return {path}(\"|\".join(names + [str(other)]) if names else \"\", value, LIB_new_IN_enum=1)\n");
            }
            text += &format!(
                "        if isinstance(value, int) and value & ~{all} == 0:\n            names = [member.name for member in {path}.{MEMBERS}() if member.value & value]\n            return {path}(\"|\".join(names), value, LIB_new_IN_enum=1)\n        {error}"
            );
            for (name, symbol) in [("or", "|"), ("and", "&"), ("xor", "^")] {
                if kind == Kind::Flag {
                    text += &format!("    def __{name}__(self, other):\n        return {path}.{FIND}(self.value {symbol} other.value)\n");
                    continue;
                }
                for reflected in ["", "r"] {
                    text += &format!("    def __{reflected}{name}__(self, other):\n        if isinstance(other, {path}):\n            return {path}.{FIND}(self.value {symbol} other.value)\n        return {path}.{FIND}(self.value {symbol} int(other))\n");
                }
            }
            text += &format!("    def __invert__(self):\n        return {path}.{FIND}({all} & ~self.value)\n");
            text += "    def __contains__(self, other):\n        return self.value & other.value == other.value\n";
            text += "    def __bool__(self):\n        return self.value != 0\n";
            text += &format!("    def __iter__(self):\n        return iter([member for member in {path}.{MEMBERS}() if member.value & self.value])\n");
            text += "    def __len__(self):\n        return self.value.bit_count()\n";
            if kind == Kind::Flag {
                // Combinations are new objects each time.
                text += &format!("    def __eq__(self, other):\n        if isinstance(other, {path}):\n            return self.value == other.value\n        return NotImplemented\n");
                text += "    def __hash__(self):\n        return hash(self.value)\n";
            }
            text += "    def __repr__(self):\n        if self.name:\n            return f\"<{type(self).__name__}.{self.name}: {self.value!r}>\"\n        return f\"<{type(self).__name__}: {self.value!r}>\"\n";
            if kind == Kind::Flag {
                text += "    def __str__(self):\n        if self.name:\n            return f\"{type(self).__name__}.{self.name}\"\n        return f\"{type(self).__name__}({self.value!r})\"\n";
            }
        } else {
            text += &format!("        {error}");
            text += "    def __repr__(self):\n        return f\"<{type(self).__name__}.{self.name}: {self.value!r}>\"\n";
        }
        match kind {
            Kind::Int | Kind::IntFlag => text += "    def __str__(self):\n        return str(self.value)\n    def __format__(self, spec):\n        return format(self.value, spec)\n",
            Kind::Text => text += "    def __str__(self):\n        return self.value\n    def __format__(self, spec):\n        return format(self.value, spec)\n",
            Kind::Flag => {}
            _ => {
                if kind == Kind::Plain {
                    // Comparing them with something else is false.
                    text += &format!("    def __eq__(self, other):\n        if isinstance(other, {path}):\n            return self is other\n        return NotImplemented\n");
                    text += "    def __hash__(self):\n        return hash(self.name)\n";
                }
                text += "    def __str__(self):\n        return f\"{type(self).__name__}.{self.name}\"\n";
            }
        }
        if !matches!(kind, Kind::Int | Kind::Text | Kind::IntFlag) {
            text += "    def __format__(self, spec):\n        return format(str(self), spec)\n";
        }
        if (kind.is_int() || kind.is_text()) && !info.methods.contains("__eq__") && !info.methods.contains("__hash__") {
            let name = if kind.is_int() { INT_VALUE } else { TEXT_VALUE };
            text += &format!("    @staticmethod\n    def {name}(member):\n        return member.value\n");
            text += &format!(
                "    @staticmethod\n    def {SAME}(value):\n        for member in [{}]:\n            if member.value == value:\n                return member\n        return None\n",
                list(&every)
            );
        }
        if kind.is_int() || kind.is_text() {
            for (name, symbol) in [("lt", "<"), ("le", "<="), ("gt", ">"), ("ge", ">="), ("eq", "==")] {
                text += &format!("    def __{name}__(self, other):\n        return self.value {symbol} other\n");
            }
            text += "    def __hash__(self):\n        return hash(self.value)\n";
        }
        if kind.is_int() {
            let operators = [
                ("add", "+"), ("sub", "-"), ("mul", "*"), ("truediv", "/"), ("floordiv", "//"), ("mod", "%"), ("lshift", "<<"),
                ("rshift", ">>"), ("pow", "**"), ("and", "&"), ("or", "|"), ("xor", "^"),
            ];
            // A flag has its own for the last three.
            for (name, symbol) in &operators[..operators.len() - if kind.is_flag() { 3 } else { 0 }] {
                text += &format!("    def __{name}__(self, other):\n        return self.value {symbol} other\n");
                text += &format!("    def __r{name}__(self, other):\n        return other {symbol} self.value\n");
            }
            text += "    def __int__(self):\n        return self.value\n    def __index__(self):\n        return self.value\n";
            text += "    def __float__(self):\n        return float(self.value)\n    def __neg__(self):\n        return -self.value\n    def __abs__(self):\n        return abs(self.value)\n";
            if !kind.is_flag() {
                text += "    def __bool__(self):\n        return self.value != 0\n    def __invert__(self):\n        return ~self.value\n";
            }
        }
        if kind.is_text() {
            text += "    def __add__(self, other):\n        return self.value + other\n    def __radd__(self, other):\n        return other + self.value\n";
            text += "    def __len__(self):\n        return len(self.value)\n    def __contains__(self, other):\n        return other in self.value\n";
        }
        self.add(def, info, &text, place)?;
        for stmt in &mut def.body {
            if stmt.pos == place.pos {
                mark_calls(stmt);
            }
        }

        // The members come first: other class variables can use them.
        let class = |name: &str, value: Expr, pos: Pos| {
            let args = vec![Expr { kind: ExprKind::Str(name.into()), pos }, value];
            let keywords = vec![(NEW.into(), Expr { kind: ExprKind::Integer(1), pos })];
            let kind = match path.rsplit_once('.') {
                None => ExprKind::Call { function: path.clone(), args, keywords },
                Some((outer, method)) => ExprKind::MethodCall { object: Box::new(dotted_expr(outer, pos)), method: method.into(), args, keywords },
            };
            Expr { kind, pos }
        };
        let mut made = Vec::new();
        for (i, member) in members.iter().enumerate() {
            let value = if original(i) == i {
                class(&member.name, member.value.clone(), member.pos)
            } else {
                dotted_expr(&format!("{path}.{}", members[original(i)].name), member.pos)
            };
            made.push(Stmt { kind: StmtKind::Assign { name: member.name.clone(), annotation: None, value }, pos: member.pos });
        }
        if unknown > 0 && members.len() > 1 {
            // Two of them could be equal, which only shows when the program runs.
            let names: Vec<&Member> = every.clone();
            let text = format!("    _enum_checked = LIB__different_IN_enum([{}])\n", names.iter().map(|member| format!("{path}.{}.value", member.name)).collect::<Vec<_>>().join(", "));
            made.extend(methods_of(&text, place.pos)?);
        }
        made.append(&mut def.body);
        def.body = made;
        Ok(())
    }

    /// `@unique`
    pub(super) fn unique(&self, def: &ClassDef, info: &Info, place: &Place) -> Result<()> {
        if info.enumeration.is_none() {
            return err(place.pos, "unique only works as a decorator of an enum");
        }
        for stmt in &def.body {
            if let StmtKind::Assign { name, value: Expr { kind: ExprKind::Attribute { name: other, .. }, .. }, .. } = &stmt.kind {
                if !name.starts_with('_') {
                    return err(place.pos, format!("ValueError: duplicate values found in <enum '{}'>: {name} -> {other}", def.name));
                }
            }
        }
        Ok(())
    }
}

fn dotted_expr(path: &str, pos: Pos) -> Expr {
    let mut parts = path.split('.');
    let first = Expr { kind: ExprKind::Name(parts.next().expect("never empty").into()), pos };
    parts.fold(first, |object, name| Expr { kind: ExprKind::Attribute { object: Box::new(object), name: name.into() }, pos })
}

/// Marks the calls in generated methods that create objects.
fn mark_calls(stmt: &mut Stmt) {
    if let StmtKind::FunctionDef(method) = &mut stmt.kind {
        method.body.iter_mut().for_each(mark_calls);
    }
    stmt.kind.blocks_mut().into_iter().flatten().for_each(mark_calls);
    if let StmtKind::Return(Some(Expr { kind: ExprKind::Call { keywords, .. } | ExprKind::MethodCall { keywords, .. }, .. })) = &mut stmt.kind {
        for (name, _) in keywords {
            if name.starts_with("new¦") {
                *name = NEW.into();
            }
        }
    }
}

/// The value of `auto()`.
fn next_value(name: &str, members: &[Member], kind: Kind, pos: Pos) -> Result<ExprKind> {
    if kind == Kind::Text {
        return Ok(ExprKind::Str(name.to_lowercase()));
    }
    let mut most = 0;
    for (i, member) in members.iter().enumerate() {
        let ExprKind::Integer(value) = member.value.kind else {
            return err(pos, "auto() after a member whose value is not a whole number is not supported");
        };
        most = if i == 0 { value } else { value.max(most) };
    }
    Ok(ExprKind::Integer(match kind {
        Kind::Flag | Kind::IntFlag if most <= 0 => 1,
        Kind::Flag | Kind::IntFlag => 1 << (64 - most.leading_zeros()),
        _ if members.is_empty() => 1,
        _ => most + 1,
    }))
}
