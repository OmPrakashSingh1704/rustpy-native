//! What patterns need to know about types.
//!
//! `parser/matching.rs` turns `match` into `if` statements, whose conditions call
//! the functions here, such as `match@sequence(subject)`.

use super::*;

/// Builtin types for which `int(pattern)` looks at the whole value.
const WHOLE: &[&str] = &["bool", "bytes", "dict", "float", "frozenset", "int", "list", "set", "str", "tuple"];

/// Classes of the library that are sequences, and those that are mappings.
const SEQUENCES: &[&str] = &["deque¦collections", RANGE, MEMORYVIEW];
const MAPPINGS: &[&str] = &["ChainMap¦collections", "mappingproxy¦_mappingproxy"];

/// The result of a condition as far as the types decide it. Unlike for
/// [`calls::known`], evaluating it can still do something.
pub(super) fn decided(condition: &Expr) -> Option<bool> {
    match &condition.kind {
        ExprKind::Bool(result) => Some(*result),
        ExprKind::And(a, b) if condition.ty == Type::Bool => match (decided(a), decided(b)) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (Some(true), Some(true)) => Some(true),
            _ => None,
        },
        ExprKind::Or(a, b) if condition.ty == Type::Bool => match (decided(a), decided(b)) {
            (Some(true), _) | (_, Some(true)) => Some(true),
            (Some(false), Some(false)) => Some(false),
            _ => None,
        },
        _ => calls::known(condition),
    }
}

/// The variable and the value of a condition that only assigns it.
fn bound(condition: &Expr) -> Option<(VarRef, &Expr)> {
    let ExprKind::Or(left, right) = &condition.kind else { return None };
    match (&left.kind, &right.kind) {
        (ExprKind::IsInstance { object, .. }, ExprKind::Bool(true)) => match &object.kind {
            ExprKind::Keep { var, value } => Some((*var, value)),
            _ => None,
        },
        _ => None,
    }
}

impl<'a> Analyzer<'a> {
    /// What holds about variables after a condition of a pattern, if it is one of
    /// those that [`optional`] does not know.
    pub(super) fn pattern_facts(&self, cx: &Context, condition: &Expr, outcome: bool) -> Option<Vec<String>> {
        if let Some((VarRef::Local(index), value)) = bound(condition) {
            let local = &self.instances[cx.instance].locals[index];
            if !outcome {
                return Some(Vec::new());
            }
            let mut facts = vec![local.name.clone()];
            if !local.cell && value.ty != Type::Unknown {
                facts.push(self.fact_of_value(&local.name, value.ty));
                if !value.ty.can_be_none() {
                    facts.push(format!("{}?", local.name));
                }
            }
            return Some(facts);
        }
        match &condition.kind {
            // One of them was true.
            ExprKind::Or(a, b) if outcome => {
                let learnt = |side: &Expr| {
                    let mut flow = Some(HashSet::new());
                    optional::learn(&mut flow, self.facts(cx, side, true));
                    flow
                };
                join(learnt(a), learnt(b)).map(|known| known.into_iter().collect())
            }
            // The other one was false.
            ExprKind::And(a, b) if !outcome && decided(b) == Some(true) => Some(self.facts(cx, a, false)),
            ExprKind::And(a, b) if !outcome && decided(a) == Some(true) => Some(self.facts(cx, b, false)),
            _ => None,
        }
    }

    /// Types a call of one of the functions that only patterns call.
    pub(super) fn pattern_call(&mut self, cx: &mut Context, name: &str, args: &[ast::Expr], pos: Pos) -> Result<Expr> {
        let boolean = |kind| Expr { kind, ty: Type::Bool, pos };
        match name {
            "bind" => {
                let object = Box::new(self.expr(cx, &args[0])?);
                let assigned = boolean(ExprKind::IsInstance { object, classes: Vec::new(), otherwise: false });
                Ok(boolean(ExprKind::Or(Box::new(assigned), Box::new(boolean(ExprKind::Bool(true))))))
            }
            "exists" => {
                let ast::ExprKind::Str(name) = &args[1].kind else { unreachable!("only made with a name") };
                let object = self.expr(cx, &args[0])?;
                self.attribute_exists(cx, object, name, pos)
            }
            "unsure" => {
                let ast::ExprKind::Str(name) = &args[1].kind else { unreachable!("only made with a name") };
                let object = self.expr(cx, &args[0])?;
                let unsure = self.attribute_unsure(&object, name);
                Ok(boolean(ExprKind::Bool(unsure)))
            }
            "never" => Ok(boolean(ExprKind::Bool(false))),
            "class" => self.is_instance(cx, args, pos),
            "equals" => {
                let (subject, value) = (self.type_of(cx, &args[0])?, self.type_of(cx, &args[1])?);
                // Until it is known what the value is, the case waits for the next round.
                let waits = !self.strict && value == Type::Unknown && subject != Type::Unknown;
                if waits || self.never_equal(subject, value) {
                    return Ok(boolean(ExprKind::Bool(false)));
                }
                let kind = ast::ExprKind::Compare { first: Box::new(args[0].clone()), rest: vec![(ast::CompareOp::Eq, args[1].clone())] };
                self.expr(cx, &ast::Expr { kind, pos })
            }
            "bool" => self.is_kind(cx, &args[0], |_| false, |ty| ty == Type::Bool, pos),
            "sequence" => {
                let is = |class: &ClassData| class.info.0.is_named_tuple || Self::derives(class.info, SEQUENCES);
                self.is_kind(cx, &args[0], is, |ty| matches!(ty, Type::List(_)) || ty.is_tuple(), pos)
            }
            "mapping" => {
                let is = |class: &ClassData| Type::Class(class.info).is_dict_object() || Self::derives(class.info, MAPPINGS);
                self.is_kind(cx, &args[0], is, |ty| matches!(ty, Type::Dict(..)), pos)
            }
            "len" => {
                let typed = vec![self.expr(cx, &args[0])?];
                self.builtin(cx, "len", args, typed, &[], pos)
            }
            "fits" => self.can_fit(cx, &args[0], &args[1], &args[2], pos),
            "has_key" => self.has_key(cx, &args[0], &args[1], pos),
            "others" => self.other_items(cx, &args[0], &args[1..], pos),
            "rest" => self.rest_of(cx, args, pos),
            "has" => {
                let Some(name) = self.pattern_attribute(cx, &args[1], &args[2..], pos)? else { return Ok(boolean(ExprKind::Bool(true))) };
                let object = self.expr(cx, &args[0])?;
                self.class_has_attribute(object, &name, pos)
            }
            "get" => match self.pattern_attribute(cx, &args[1], &args[2..], pos)? {
                Some(name) => self.attribute(cx, &args[0], &name, pos),
                None => self.expr(cx, &args[0]),
            },
            _ => unreachable!("the parser makes no other calls"),
        }
    }

    fn derives(class: Class, from: &[&str]) -> bool {
        class.ancestors().any(|class| {
            let name = &class.0.name[..];
            from.contains(&crate::copies::original(name).unwrap_or(name))
        })
    }

    /// Whether a value is of a kind, given by classes and by builtin types.
    fn is_kind(&mut self, cx: &mut Context, value: &ast::Expr, class: impl Fn(&ClassData) -> bool, is: impl Fn(Type) -> bool, pos: Pos) -> Result<Expr> {
        let value = self.expr(cx, value)?;
        let mut classes: Vec<usize> = self.classes.iter().filter(|data| class(data)).map(|data| data.info.0.id).collect();
        if value.ty.is_mixed() {
            return self.mixed_is_instance(cx, value, classes, is, pos);
        }
        let otherwise = is(value.ty.some());
        if let Type::Class(class) = value.ty.some() {
            let family = self.family(class);
            classes.retain(|id| family.iter().any(|class| class.0.id == *id));
        }
        Ok(Expr { kind: ExprKind::IsInstance { object: Box::new(value), classes, otherwise }, ty: Type::Bool, pos })
    }

    /// The name of the attribute that a part of a class pattern looks at: either it
    /// is given, or the number of the part. After that comes how many have numbers. `None` stands for
    /// the value itself, as in `int(n)`.
    fn pattern_attribute(&self, cx: &Context, class: &ast::Expr, place: &[ast::Expr], pos: Pos) -> Result<Option<String>> {
        let (index, count) = match [&place[0].kind, &place[1].kind] {
            [ast::ExprKind::Str(name), ast::ExprKind::Integer(count)] => {
                let class = if *count > 0 { self.class_ref(cx, class) } else { None };
                let places = class.map_or(Ok(None), |class| self.match_args(class))?.unwrap_or_default();
                if places.iter().take(*count as usize).any(|place| place == name) {
                    return err(pos, format!("TypeError: {}() got multiple sub-patterns for attribute '{name}'", plain(&class.expect("it has places").0.name)));
                }
                return Ok(Some(name.clone()));
            }
            [ast::ExprKind::Integer(index), ast::ExprKind::Integer(count)] => (*index as usize, *count as usize),
            _ => unreachable!("the parser makes no others"),
        };
        let found = self.class_ref(cx, class);
        let title = match (&found, &class.kind) {
            (Some(class), _) => plain(&class.0.name),
            (None, ast::ExprKind::Name(name)) => name.clone(),
            _ => return err(class.pos, "a class pattern with positions needs the name of a class"),
        };
        let names = match found {
            Some(class) => match self.match_args(class)? {
                Some(names) => names,
                None => {
                    let whole = Type::Class(class).is_dict_object() || class.0.value.is_some() || Self::derives(class, &[BYTEARRAY]);
                    return if whole { self.only_one(&title, count, pos) } else { self.too_many(&title, 0, count, pos) };
                }
            },
            None if WHOLE.contains(&title.as_str()) => return self.only_one(&title, count, pos),
            None if self.resolve_only(cx, &title) => return err(class.pos, "a class pattern with positions needs the name of a class"),
            None => return self.too_many(&title, 0, count, pos),
        };
        match names.get(index) {
            Some(_) if count > names.len() => self.too_many(&title, names.len(), count, pos),
            Some(name) if names[..index].contains(name) => err(pos, format!("TypeError: {title}() got multiple sub-patterns for attribute '{name}'")),
            Some(name) => Ok(Some(name.clone())),
            None => self.too_many(&title, names.len(), count, pos),
        }
    }

    fn only_one(&self, title: &str, count: usize, pos: Pos) -> Result<Option<String>> {
        if count == 1 { Ok(None) } else { self.too_many(title, 1, count, pos) }
    }

    fn too_many(&self, title: &str, accepted: usize, count: usize, pos: Pos) -> Result<Option<String>> {
        let s = if accepted == 1 { "" } else { "s" };
        err(pos, format!("TypeError: {title}() accepts {accepted} positional sub-pattern{s} ({count} given)"))
    }

    /// `__match_args__` of a class.
    fn match_args(&self, class: Class) -> Result<Option<Vec<String>>> {
        for class in class.ancestors() {
            let data = &self.classes[class.0.id];
            let own = |wanted: &str| {
                data.def.body.iter().rev().find_map(|stmt| match &stmt.kind {
                    ast::StmtKind::Assign { name, value, .. } if name == wanted => Some(value),
                    _ => None,
                })
            };
            let given = own("__match_args__").or_else(|| if class.0.is_named_tuple { own("_fields") } else { None });
            let made = data.methods.get(made_classes::MATCH_ARGS).and_then(|member| match self.functions[&member.key].def.body.first().map(|stmt| &stmt.kind) {
                Some(ast::StmtKind::Return(value)) => value.as_ref(),
                _ => None,
            });
            let Some(value) = given.or(made) else {
                if data.variables.contains("__match_args__") {
                    return err(data.pos, "'__match_args__' must be assigned directly in the class, as a tuple of texts");
                }
                continue;
            };
            let names = match &value.kind {
                ast::ExprKind::Tuple(items) => items.iter().map(|item| match &item.kind {
                    ast::ExprKind::Str(name) => Some(name.clone()),
                    _ => None,
                }).collect(),
                _ => None,
            };
            return match names {
                Some(names) => Ok(Some(names)),
                None => err(value.pos, "'__match_args__' must be a tuple of texts that are written out"),
            };
        }
        Ok(None)
    }

    /// Whether an object has an attribute, as far as that depends on its class.
    pub(super) fn class_has_attribute(&mut self, object: Expr, name: &str, pos: Pos) -> Result<Expr> {
        let boolean = |kind| Expr { kind, ty: Type::Bool, pos };
        let has = |s: &Self, class: Class| s.has_own(class, name);
        let any = |s: &Self, class: Class| s.family(class).into_iter().any(|class| has(s, class));
        match object.ty.some() {
            Type::Unknown => Ok(Expr { kind: ExprKind::None, ty: Type::Unknown, pos }),
            Type::Class(class) => {
                let family = self.family(class);
                let classes: Vec<usize> = family.iter().filter(|class| has(self, **class)).map(|class| class.0.id).collect();
                if classes.is_empty() && !self.strict && self.assigned_attributes.contains(name) {
                    // Code that follows can show that the objects have it.
                    return Ok(Expr { kind: ExprKind::None, ty: Type::Unknown, pos });
                }
                Ok(boolean(match classes.len() {
                    0 => ExprKind::Bool(false),
                    count if count == family.len() => ExprKind::Bool(true),
                    _ => ExprKind::IsInstance { object: Box::new(object), classes, otherwise: false },
                }))
            }
            ty if ty.is_mixed() => {
                let types: Vec<Type> = ty.members().into_iter().filter(|ty| match ty {
                    Type::Class(class) => any(self, *class),
                    ty => mixed::has_member(*ty, name),
                }).collect();
                Ok(boolean(ExprKind::IsType { value: Box::new(object), types }))
            }
            ty => Ok(boolean(ExprKind::Bool(mixed::has_member(ty, name)))),
        }
    }

    /// Whether the types allow the length that a sequence needs, or at least that
    /// length. A tuple with another one has no such items.
    fn can_fit(&mut self, cx: &mut Context, value: &ast::Expr, length: &ast::Expr, exact: &ast::Expr, pos: Pos) -> Result<Expr> {
        let ast::ExprKind::Integer(length) = length.kind else { unreachable!("the parser makes no others") };
        let exact = exact.kind == ast::ExprKind::Bool(true);
        let value = self.expr(cx, value)?;
        let fits = |ty: &Type| {
            let count = match ty {
                Type::Tuple(items) => items.len() as i64,
                Type::Class(class) if class.0.is_named_tuple => self.tuple_fields(*class).len() as i64,
                _ => return true,
            };
            if exact { count == length } else { count >= length }
        };
        let kind = match value.ty.members() {
            members if value.ty.is_mixed() && !members.iter().all(fits) => {
                ExprKind::IsType { value: Box::new(value), types: members.into_iter().filter(fits).collect() }
            }
            _ => ExprKind::Bool(fits(&value.ty.some())),
        };
        Ok(Expr { kind, ty: Type::Bool, pos })
    }

    /// Whether a mapping has a key. What cannot be equal to any key is not in it.
    fn has_key(&mut self, cx: &mut Context, mapping: &ast::Expr, key: &ast::Expr, pos: Pos) -> Result<Expr> {
        let (known, ty) = (self.type_of(cx, mapping)?.some(), self.type_of(cx, key)?);
        if matches!(known, Type::Dict(own, _) if own.is_unlike(ty)) {
            return Ok(Expr { kind: ExprKind::Bool(false), ty: Type::Bool, pos });
        }
        let kind = ast::ExprKind::Contains { item: Box::new(key.clone()), container: Box::new(mapping.clone()), negated: false };
        self.expr(cx, &ast::Expr { kind, pos })
    }

    /// A dict with the items of a mapping whose keys are not in the pattern.
    fn other_items(&mut self, cx: &mut Context, mapping: &ast::Expr, keys: &[ast::Expr], pos: Pos) -> Result<Expr> {
        let expr = |kind| ast::Expr { kind, pos };
        let name = |name: &str| expr(ast::ExprKind::Name(format!("{name}{MODULE_MARK}")));
        let known = self.type_of(cx, mapping)?.some();
        let mut conditions = Vec::new();
        for key in keys {
            let ty = self.type_of(cx, key)?;
            if matches!(known, Type::Dict(own, _) if own.is_unlike(ty)) {
                continue;
            }
            let compare = ast::ExprKind::Compare { first: Box::new(name("key")), rest: vec![(ast::CompareOp::Ne, key.clone())] };
            conditions.push(expr(compare));
        }
        let items = ast::ExprKind::MethodCall { object: Box::new(mapping.clone()), method: "items".into(), args: Vec::new(), keywords: Vec::new() };
        let target = expr(ast::ExprKind::Tuple(vec![name("key"), name("value")]));
        let clause = ast::Clause { target, iterable: expr(items), conditions };
        self.comprehension(cx, &name("key"), Some(&name("value")), &[clause], pos)
    }

    /// `[*subject][before:-after]`, which is what a name with a star gets.
    fn rest_of(&mut self, cx: &mut Context, args: &[ast::Expr], pos: Pos) -> Result<Expr> {
        let [subject, before, ast::Expr { kind: ast::ExprKind::Integer(after), .. }] = args else { unreachable!("the parser makes no others") };
        let lower = Some(Box::new(before.clone()));
        let upper = (*after > 0).then(|| Box::new(ast::Expr { kind: ast::ExprKind::Integer(-after), pos }));
        let value = self.expr(cx, subject)?;
        let value = self.tuple_in(cx, value)?;
        let ty = value.ty.some();
        if ty.is_tuple() {
            let tuple = self.slice_of(cx, value, [&lower, &upper, &None], pos)?;
            return self.tuple_to_list(cx, tuple);
        }
        let list = if matches!(ty, Type::List(_) | Type::Unknown) {
            value
        } else {
            let item = ast::Expr { kind: ast::ExprKind::Name(format!("item{MODULE_MARK}")), pos };
            let clause = ast::Clause { target: item.clone(), iterable: subject.clone(), conditions: Vec::new() };
            self.comprehension(cx, &item, None, &[clause], pos)?
        };
        self.slice_of(cx, list, [&lower, &upper, &None], pos)
    }
}
