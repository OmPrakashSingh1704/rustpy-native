//! Generators, iterators, views of dicts, and `async` functions.
//!
//! The type of a call of a generator function is an iterator, see [`Steps`].
//! `enumerate(x)` and the like are compiled as part of a loop where that is
//! possible. As values, they become generators: `enumerate(x)` is then
//! `(pair for pair in enumerate(x))`.

use super::*;
use crate::parser::generators::{call_generator, outside, ADAPTERS};

/// Whether the program may create generators. Can be true for others.
pub(super) fn may_suspend(module: &ast::Module) -> bool {
    /// Whether something creates a generator as a value.
    fn value(e: &ast::Expr) -> bool {
        match &e.kind {
            ast::ExprKind::Lambda(def) if def.yields() => true,
            ast::ExprKind::Name(name) => name == "next" || name == "iter",
            ast::ExprKind::Call { function, .. }
                if matches!(function.as_str(), "next" | "iter") || ADAPTERS.contains(&function.as_str()) =>
            {
                function != "range"
            }
            ast::ExprKind::Call { function, args, .. } if SEQUENCE_BUILTINS.contains(&function.as_str()) => {
                args.iter().any(iterated)
            }
            ast::ExprKind::Comprehension { clauses, .. } | ast::ExprKind::Generator { clauses, .. } => {
                let iterables = || clauses.iter().map(|clause| &clause.iterable);
                iterables().any(iterated)
                    || e.children().into_iter().filter(|e| !iterables().any(|i| std::ptr::eq(i, *e))).any(value)
            }
            _ => e.children().into_iter().any(value),
        }
    }
    /// The same for something that is only iterated over.
    fn iterated(e: &ast::Expr) -> bool {
        match &e.kind {
            ast::ExprKind::Call { function, args, keywords } if ADAPTERS.contains(&function.as_str()) => {
                args.iter().chain(keywords.iter().map(|(_, e)| e)).any(iterated)
            }
            _ => value(e),
        }
    }
    exceptions::any_statement(&module.body, &|stmt| match &stmt.kind {
        ast::StmtKind::FunctionDef(def) => {
            def.is_async || def.yields() || def.params.iter().filter_map(|p| p.default.as_ref()).any(value)
        }
        ast::StmtKind::For { iterable, .. } => iterated(iterable),
        _ => stmt.parts().0.into_iter().any(value),
    })
}

/// `for target in iter(function, sentinel)` as a loop that calls the function
/// itself, without a generator. As in CPython, the function and the sentinel are
/// evaluated once, each value is compared as `sentinel == value`, and both the
/// sentinel and a `StopIteration` from the function end the loop, which runs its
/// `else` then. `stop` gives the name of the builtin `StopIteration`, which a
/// program can give to a class of its own.
pub(super) fn calls_until(
    target: &ast::Expr,
    iterable: &ast::Expr,
    body: &[ast::Stmt],
    else_body: &[ast::Stmt],
    stop: impl FnOnce() -> String,
    pos: Pos,
) -> Option<Vec<ast::Stmt>> {
    use ast::{ExprKind as E, StmtKind as S};
    let E::Call { function, args, keywords } = &iterable.kind else { return None };
    if *function != format!("_iter_call{MODULE_MARK}_builtins") || args.len() != 2 || !keywords.is_empty() {
        return None;
    }
    let expr = |kind| ast::Expr { kind, pos };
    let stmt = |kind| ast::Stmt { kind, pos };
    let hidden = |what: &str| format!("{what}@{}:{}", pos.line, pos.col);
    let (called, sentinel, value, ended) = (hidden("function"), hidden("sentinel"), hidden("value"), hidden("ended"));
    let name = |name: &String| expr(E::Name(name.clone()));
    let assign = |name: &String, value| stmt(S::Assign { name: name.clone(), annotation: None, value });
    // Without an `else`, leaving the loop is enough.
    let end = || match else_body.is_empty() {
        true => vec![stmt(S::Break)],
        false => vec![assign(&ended, expr(E::Bool(true))), stmt(S::Continue)],
    };
    let call = expr(E::CallValue { callee: Box::new(name(&called)), args: Vec::new(), keywords: Vec::new() });
    let stop = ast::Handler { classes: Some(vec![expr(E::Name(stop()))]), name: None, body: end(), pos };
    let is_sentinel = expr(E::Compare { first: Box::new(name(&sentinel)), rest: vec![(ast::CompareOp::Eq, name(&value))] });
    let bind = match &target.kind {
        E::Name(target) => assign(target, name(&value)),
        _ => stmt(S::Unpack { target: target.clone(), value: name(&value) }),
    };
    let mut steps = vec![
        stmt(S::Try { body: vec![assign(&value, call)], handlers: vec![stop], else_body: Vec::new(), finally_body: Vec::new() }),
        stmt(S::If { condition: is_sentinel, body: end(), else_body: Vec::new() }),
        bind,
    ];
    steps.extend(body.iter().cloned());
    let (condition, mut start) = match else_body.is_empty() {
        true => (expr(E::Bool(true)), Vec::new()),
        false => {
            let running = expr(E::Unary { op: ast::UnaryOp::Not, operand: Box::new(name(&ended)) });
            (running, vec![assign(&ended, expr(E::Bool(false)))])
        }
    };
    let mut out = vec![assign(&called, args[0].clone()), assign(&sentinel, args[1].clone())];
    out.append(&mut start);
    out.push(stmt(S::While { condition, body: steps, else_body: else_body.to_vec() }));
    Some(out)
}

/// The dict of a view.
pub(super) fn viewed(view: Expr) -> Expr {
    Expr { ty: view.ty.viewed(), pos: view.pos, kind: ExprKind::Same(Box::new(view)) }
}

fn unknown(pos: Pos) -> Expr {
    Expr { kind: ExprKind::None, ty: Type::Unknown, pos }
}

impl<'a> Analyzer<'a> {
    // ---- Generator functions ----

    pub(super) fn function_kind(&self, instance: usize) -> FunctionKind {
        if instance == 0 { FunctionKind::Plain } else { self.functions[&self.instances[instance].name].kind }
    }

    /// The kind of a function, and how its generators are printed.
    pub(super) fn about(&self, key: &str) -> (FunctionKind, String) {
        let kind = self.functions.get(key).map_or(FunctionKind::Plain, |source| source.kind);
        let description = match kind {
            FunctionKind::Plain => String::new(),
            FunctionKind::Async => format!("coroutine object {}", self.qualified(key)),
            FunctionKind::Generator if self.functions[key].pos.in_library() && self.is_itertools(key) => {
                // `_product_2` is a part of `product`.
                let name = label(key);
                let whole = name.trim_start_matches('_').trim_end_matches(|c: char| c == '_' || c.is_ascii_digit());
                format!("itertools.{} object", if self.functions[key].parent.is_empty() { whole } else { name })
            }
            FunctionKind::Generator if ADAPTERS.contains(&label(key)) => format!("{} object", label(key)),
            FunctionKind::Generator => format!("generator object {}", self.qualified(key)),
        };
        (kind, description)
    }

    fn is_itertools(&self, key: &str) -> bool {
        let source = &self.functions[key];
        let outer = if source.parent.is_empty() { key } else { &source.parent };
        outer.split_once(MODULE_MARK).is_some_and(|(_, module)| module == "itertools")
    }

    /// The type of what `return` returns in an instance.
    pub(super) fn result_type(&self, instance: usize) -> Type {
        match (self.function_kind(instance), self.instances[instance].ret) {
            (FunctionKind::Generator, Type::Iterator(steps)) => steps.result,
            (FunctionKind::Async, Type::Coroutine(result)) => *result,
            (_, ret) => ret,
        }
    }

    /// The type of a call, if `return` returns something of the type `result`.
    pub(super) fn whole_type(&self, instance: usize, result: Type) -> Type {
        match self.function_kind(instance) {
            FunctionKind::Plain => result,
            FunctionKind::Generator => Type::iterator(Type::Unknown, Type::Unknown, result),
            FunctionKind::Async => Type::coroutine(result),
        }
    }

    pub(super) fn learn_result(&mut self, instance: usize, ty: Type) -> bool {
        let known = self.instances[instance].ret;
        let Some(merged) = known.mix(ty) else { return false };
        self.changed |= merged != known;
        self.instances[instance].ret = merged;
        true
    }

    /// Calls of these functions return at once, whatever the body does.
    pub(super) fn start_generator(&mut self, instance: usize) {
        if self.function_kind(instance) != FunctionKind::Plain {
            let ty = self.whole_type(instance, Type::Unknown);
            self.learn_result(instance, ty);
            self.instances[instance].returned = true;
        }
    }

    /// Once all code is known, what never happens is None.
    pub(super) fn finish_generator(&mut self, instance: usize) {
        if !self.settled || self.function_kind(instance) == FunctionKind::Plain {
            return;
        }
        if self.result_type(instance) == Type::Unknown {
            let ty = self.whole_type(instance, Type::None);
            self.learn_result(instance, ty);
        }
        if matches!(self.instances[instance].ret, Type::Iterator(steps) if steps.sent == Type::Unknown) {
            self.learn_result(instance, Type::iterator(Type::Unknown, Type::None, Type::Unknown));
        }
    }

    fn steps(&self, cx: &Context, pos: Pos) -> Result<Steps> {
        match self.instances[cx.instance].ret {
            Type::Iterator(steps) if self.function_kind(cx.instance) == FunctionKind::Generator => Ok(*steps),
            _ => err(pos, "'yield' is not supported here"),
        }
    }

    pub(super) fn yield_value(&mut self, cx: &mut Context, value: Option<&ast::Expr>, pos: Pos) -> Result<Expr> {
        let mut value = match value {
            Some(value) => self.expr(cx, value)?,
            None => Expr { kind: ExprKind::None, ty: Type::None, pos },
        };
        let known = self.steps(cx, pos)?.item;
        if !self.learn_result(cx.instance, Type::yields(value.ty)) {
            return err(pos, format!("this generator yields {} here but {known} elsewhere", value.ty));
        }
        let steps = self.steps(cx, pos)?;
        self.refine(cx, &mut value, steps.item);
        Ok(Expr { kind: ExprKind::Yield { value: Box::new(value), used: true }, ty: steps.sent, pos })
    }

    pub(super) fn yield_from(&mut self, cx: &mut Context, value: &ast::Expr, pos: Pos) -> Result<Expr> {
        let (iterable, ty) = self.iterable(cx, value)?;
        let known = self.steps(cx, pos)?.item;
        if !self.learn_result(cx.instance, Type::yields(ty)) {
            return err(pos, format!("this generator yields {ty} here but {known} elsewhere"));
        }
        let steps = self.steps(cx, pos)?;
        if let Iterable::Iterator(mut iterator) = iterable {
            // What is sent goes to the inner one.
            let inner = iterator.ty;
            if let Type::Iterator(inner) = inner {
                if !self.learn_result(cx.instance, Type::iterator(Type::Unknown, inner.sent, Type::Unknown)) {
                    return err(pos, format!("{} is sent to this generator, but {} is sent on", steps.sent, inner.sent));
                }
            }
            let steps = self.steps(cx, pos)?;
            self.refine(cx, &mut iterator, Type::iterator(steps.item, steps.sent, Type::Unknown));
            let Type::Iterator(inner) = iterator.ty else { unreachable!("refining keeps the form") };
            let ty = self.known_result(inner.result);
            return Ok(Expr { kind: ExprKind::Delegate(Box::new(iterator)), ty, pos });
        }
        let (clause, item) = self.each(cx, iterable, steps.item, pos)?;
        Ok(Expr { kind: ExprKind::YieldEach { clause: Box::new(clause), item: Box::new(item) }, ty: Type::None, pos })
    }

    /// In the last round, the result of something that never returns.
    fn known_result(&self, ty: Type) -> Type {
        if self.strict && ty == Type::Unknown { Type::None } else { ty }
    }

    pub(super) fn await_value(&mut self, cx: &mut Context, value: &ast::Expr, pos: Pos) -> Result<Expr> {
        let mut value = self.expr(cx, value)?;
        self.soften(&mut value);
        let ty = match value.ty {
            Type::Coroutine(result) | Type::Task(result) => self.known_result(*result),
            Type::Unknown => Type::Unknown,
            ty => return err(pos, format!("cannot await {ty}")),
        };
        Ok(Expr { kind: ExprKind::Delegate(Box::new(value)), ty, pos })
    }

    /// Continues [`Self::refine`] for expressions that belong to iterators.
    pub(super) fn refine_step(&mut self, cx: &Context, expr: &mut Expr, ty: Type) {
        match &mut expr.kind {
            ExprKind::Next { iterator, default } => {
                let optional = matches!(iterator.ty, Type::Iterator(steps) if matches!(steps.item, Type::Optional(_)));
                self.refine(cx, iterator, Type::yields(if optional || default.is_none() { ty } else { ty.some() }));
                if let Some(default) = default {
                    self.refine(cx, default, ty);
                }
            }
            ExprKind::Send { iterator, .. } | ExprKind::Throw { iterator, .. } => self.refine(cx, iterator, Type::yields(ty)),
            ExprKind::Yield { .. } => {
                self.learn_result(cx.instance, Type::iterator(Type::Unknown, ty, Type::Unknown));
            }
            ExprKind::Delegate(value) => {
                let whole = match value.ty {
                    Type::Iterator(_) => Type::iterator(Type::Unknown, Type::Unknown, ty),
                    Type::Coroutine(_) => Type::coroutine(ty),
                    _ => Type::task(ty),
                };
                self.refine(cx, value, whole);
            }
            ExprKind::Same(value) => {
                let whole = match (value.ty, ty) {
                    (Type::View(view, ..), _) => Type::view(view, ty),
                    _ => ty.viewed(),
                };
                self.refine(cx, value, whole);
            }
            ExprKind::Async { operation, arg } => {
                let whole = match (operation, ty) {
                    (AsyncOp::Run, _) => Type::coroutine(ty),
                    (AsyncOp::CreateTask, Type::Task(result)) => Type::coroutine(*result),
                    (AsyncOp::Gather, Type::Task(results)) => Type::task(results.item()).list(),
                    (AsyncOp::Result, _) => Type::task(ty),
                    _ => return,
                };
                self.refine(cx, arg, whole);
            }
            _ => {}
        }
    }

    // ---- Using iterators ----

    /// A loop over something, and the item in it.
    fn each(&mut self, cx: &mut Context, mut iterable: Iterable, ty: Type, pos: Pos) -> Result<(Clause, Expr)> {
        let flow = cx.flow.clone();
        let name = format!("each@{}:{}", pos.line, pos.col);
        let var = self.assign(cx, &name, ty, pos)?;
        let ty = self.variable(cx, var).ty;
        self.refine_iterable(cx, &mut iterable, ty)?;
        let item = self.load(cx, &name, pos)?;
        cx.flow = flow;
        Ok((Clause { pattern: Pattern::Var(var), iterable, conditions: Vec::new() }, item))
    }

    /// A new list of what an iterator or view yields.
    pub(super) fn collect(&mut self, cx: &mut Context, value: Expr) -> Result<Expr> {
        let pos = value.pos;
        let (iterable, ty) = match value.ty {
            Type::Iterator(steps) => (Iterable::Iterator(value), steps.item),
            Type::View(View::Keys, key, _) => {
                let kind = ExprKind::Method { method: Method::DictKeys, object: Box::new(viewed(value)), args: Vec::new() };
                return Ok(Expr { kind, ty: key.list(), pos });
            }
            Type::View(View::Values, _, item) => {
                let kind = ExprKind::Method { method: Method::DictValues, object: Box::new(viewed(value)), args: Vec::new() };
                return Ok(Expr { kind, ty: item.list(), pos });
            }
            Type::View(View::Items, key, item) => {
                (Iterable::Dict { dict: viewed(value), keys: true, values: true }, Type::tuple(vec![*key, *item]))
            }
            _ => return Ok(value),
        };
        let (clause, item) = self.each(cx, iterable, ty, pos)?;
        let ty = item.ty.list();
        Ok(Expr { kind: ExprKind::Comprehension { element: Box::new(item), value: None, clauses: vec![clause] }, ty, pos })
    }

    /// Types `sum`, `any` or `all` as a loop, or returns the list that it is of.
    pub(super) fn fold(
        &mut self,
        cx: &mut Context,
        name: &str,
        arg: &ast::Expr,
        pos: Pos,
    ) -> Result<std::result::Result<Expr, Expr>> {
        let is_lazy = ["range", "enumerate", "zip", "map", "filter"].iter().any(|name| self.is_builtin_call(arg, name));
        let list = match &arg.kind {
            // With a type for the items, unlike an iterator over nothing.
            ast::ExprKind::Generator { .. } => self.expr(cx, arg)?,
            _ if is_lazy => self.sequence(cx, arg)?,
            _ => {
                let typed = self.list_or(cx, arg)?;
                match typed.ty {
                    Type::Iterator(_) => self.collect(cx, typed)?,
                    _ => return Ok(Err(self.sequence(cx, arg)?)),
                }
            }
        };
        let item = list.ty.item();
        let (fold, ty) = match name {
            "any" => (Fold::Any, Type::Bool),
            "all" => (Fold::All, Type::Bool),
            // The sum of floats is more exact than one addition after the other.
            _ if !matches!(item, Type::Int | Type::Big | Type::Bool) => return Ok(Err(list)),
            _ => (Fold::Sum, Type::Big),
        };
        match list.kind {
            ExprKind::Comprehension { mut element, value: None, clauses } => {
                if fold != Fold::Sum && item != Type::Bool {
                    let pos = element.pos;
                    *element = Expr { kind: ExprKind::Truthy(Box::new(*element)), ty: Type::Bool, pos };
                }
                Ok(Ok(Expr { kind: ExprKind::Fold { fold, element, clauses }, ty, pos }))
            }
            kind => Ok(Err(Expr { kind, ..list })),
        }
    }

    /// Types something iterable as a generator that is called `name`.
    fn lazily(&mut self, cx: &mut Context, name: &str, iterable: &ast::Expr, pos: Pos) -> Result<Expr> {
        let mut iterable = iterable.clone();
        let args = {
            let probe = |name: &str| {
                let kind = ast::ExprKind::Call { function: name.into(), args: Vec::new(), keywords: Vec::new() };
                self.is_builtin_call(&ast::Expr { kind, pos }, name)
            };
            outside(&mut iterable, &probe)
        };
        let item = || ast::Expr { kind: ast::ExprKind::Name(".item".into()), pos };
        let clause = ast::Clause { target: item(), iterable, conditions: Vec::new() };
        let call = call_generator(name, item(), vec![clause], args, pos);
        let ast::ExprKind::CallValue { callee, args, keywords } = call.kind else { unreachable!("made above") };
        let ast::ExprKind::Lambda(def) = callee.kind else { unreachable!("made above") };
        let key = scopes::nested_key(name, pos);
        if !self.functions.contains_key(&key) {
            self.functions.insert(key.clone(), Source::new(Box::leak(def), pos)?);
        }
        let callee = self.function_value(cx, &key, pos)?;
        self.call_with(cx, callee, &args, &keywords, pos)
    }

    /// Types `iter`, `next`, and those builtins that return iterators.
    pub(super) fn iterator_builtin(
        &mut self,
        cx: &mut Context,
        name: &str,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Option<Expr>> {
        if self.functions.contains_key(name) || name == "range" {
            return Ok(None);
        }
        if ADAPTERS.contains(&name) {
            let kind = ast::ExprKind::Call { function: name.into(), args: args.to_vec(), keywords: keywords.to_vec() };
            return self.lazily(cx, name, &ast::Expr { kind, pos }, pos).map(Some);
        }
        match (name, args) {
            ("iter", [arg]) if keywords.is_empty() => {
                if self.is_builtin_call(arg, "range") {
                    return self.lazily(cx, "iterator", arg, pos).map(Some);
                }
                let mut typed = self.expr(cx, arg)?;
                self.soften(&mut typed);
                match typed.ty {
                    Type::Iterator(_) | Type::Unknown => Ok(Some(typed)),
                    Type::Class(_) => Ok(self.object_builtin(cx, name, vec![typed], pos)?.ok()),
                    _ => self.lazily(cx, "iterator", arg, pos).map(Some),
                }
            }
            ("next", [iterator] | [iterator, _]) if keywords.is_empty() => {
                let mut iterator = self.expr(cx, iterator)?;
                self.soften(&mut iterator);
                let default = args.get(1).map(|default| self.expr(cx, default)).transpose()?;
                if let Type::Class(_) = iterator.ty {
                    let given = [iterator].into_iter().chain(default).collect();
                    return Ok(self.object_builtin(cx, name, given, pos)?.ok());
                }
                self.next(cx, iterator, default, pos).map(Some)
            }
            ("iter", _) => err(pos, "iter() takes an iterable, or a function and a sentinel"),
            ("next", _) => err(pos, "next() takes an iterator and an optional default"),
            _ => Ok(None),
        }
    }

    fn next(&mut self, cx: &mut Context, mut iterator: Expr, default: Option<Expr>, pos: Pos) -> Result<Expr> {
        let mut ty = match iterator.ty {
            Type::Iterator(steps) => steps.item,
            Type::Unknown => return Ok(unknown(pos)),
            ty => return err(iterator.pos, format!("next() needs an iterator, not {ty}; use iter() to get one")),
        };
        if let Some(default) = &default {
            ty = match ty.mix(default.ty) {
                Some(ty) => ty,
                None => {
                    let found = default.ty;
                    return err(default.pos, format!("the default must have the type of the items, which is {ty}, not {found}"));
                }
            };
        }
        // The items can only be None if the generator yields None.
        let Type::Iterator(steps) = iterator.ty else { unreachable!("checked above") };
        let optional = matches!(steps.item, Type::Optional(_));
        self.refine(cx, &mut iterator, Type::yields(steps.item.shaped(if optional { ty } else { ty.some() })));
        if self.strict && ty.has_unknown() {
            return err(pos, "cannot infer the type of the items of this iterator");
        }
        let mut default = default.map(Box::new);
        if let Some(default) = &mut default {
            self.refine(cx, default, ty);
        }
        Ok(Expr { kind: ExprKind::Next { iterator: Box::new(iterator), default }, ty, pos })
    }

    /// Types a method of an iterator, a coroutine or a task.
    pub(super) fn iterator_method(
        &mut self,
        cx: &mut Context,
        mut object: Box<Expr>,
        name: &str,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Expr> {
        let ty = object.ty;
        if !keywords.is_empty() {
            return err(pos, format!("'{name}' takes no keyword arguments here"));
        }
        Ok(match (ty, name, args) {
            (Type::Iterator(_), "__next__", []) => self.next(cx, *object, None, pos)?,
            (Type::Iterator(_), "__iter__", []) => *object,
            (Type::Iterator(_) | Type::Coroutine(_), "close", []) => {
                Expr { kind: ExprKind::Close(object), ty: Type::None, pos }
            }
            (Type::Iterator(steps), "send", [value]) => {
                let mut value = self.expr(cx, value)?;
                if value.ty == Type::None {
                    return self.next(cx, *object, None, pos);
                }
                let Some(sent) = steps.sent.mix(value.ty) else {
                    return err(pos, format!("{} is sent here, but {} elsewhere; or it is no generator", value.ty, steps.sent));
                };
                self.refine(cx, &mut object, Type::iterator(Type::Unknown, sent.or_none(), Type::Unknown));
                let Type::Iterator(steps) = object.ty else { unreachable!("refining keeps the form") };
                self.refine(cx, &mut value, steps.sent);
                Expr { kind: ExprKind::Send { iterator: object, value: Box::new(value) }, ty: steps.item, pos }
            }
            (Type::Iterator(steps), "throw", [exception]) => {
                let Stmt::Raise { value: Some(exception), .. } = ({
                    let flow = cx.flow.clone();
                    let raise = self.raise(cx, Some(exception), None, pos)?;
                    cx.flow = flow;
                    raise
                }) else {
                    unreachable!("there is a value")
                };
                Expr { kind: ExprKind::Throw { iterator: object, exception: Box::new(exception) }, ty: steps.item, pos }
            }
            (Type::Task(_), "done", []) => {
                Expr { kind: ExprKind::Async { operation: AsyncOp::Done, arg: object }, ty: Type::Bool, pos }
            }
            (Type::Task(result), "result", []) => {
                let ty = self.known_result(*result);
                Expr { kind: ExprKind::Async { operation: AsyncOp::Result, arg: object }, ty, pos }
            }
            _ => return err(pos, format!("method '{name}' of {ty} with {} argument(s) is not supported yet", args.len())),
        })
    }

    // ---- asyncio ----

    /// Types a call such as `asyncio.run(...)`. `None` if it is something else.
    pub(super) fn asyncio_call(
        &mut self,
        cx: &mut Context,
        module: &ast::Expr,
        name: &str,
        args: &[ast::Expr],
        keywords: &[(String, ast::Expr)],
        pos: Pos,
    ) -> Result<Option<Expr>> {
        let is_module = matches!(&module.kind, ast::ExprKind::Name(name) if name == "asyncio" && cx.scoped(name) == name);
        if !self.has_asyncio || !is_module || self.is_local(cx, "asyncio") || self.module_names.contains("asyncio") {
            return Ok(None);
        }
        if let Some((option, _)) = keywords.first() {
            return err(pos, format!("asyncio.{name}() has no option '{option}' here"));
        }
        let wrap = |operation, arg, ty| Expr { kind: ExprKind::Async { operation, arg: Box::new(arg) }, ty, pos };
        Ok(Some(match (name, args) {
            ("run" | "create_task", [coroutine]) => {
                let mut coroutine = self.expr(cx, coroutine)?;
                self.soften(&mut coroutine);
                match coroutine.ty {
                    Type::Unknown => unknown(pos),
                    Type::Coroutine(result) if name == "run" => {
                        let ty = self.known_result(*result);
                        wrap(AsyncOp::Run, coroutine, ty)
                    }
                    Type::Coroutine(result) => wrap(AsyncOp::CreateTask, coroutine, Type::Task(result)),
                    ty => return err(pos, format!("asyncio.{name}() needs a coroutine, not {ty}")),
                }
            }
            ("sleep", [seconds]) => {
                let mut seconds = self.expr(cx, seconds)?;
                self.soften(&mut seconds);
                if !seconds.ty.is_numeric() && seconds.ty != Type::Unknown {
                    return err(seconds.pos, format!("asyncio.sleep() needs a number, not {}", seconds.ty));
                }
                let at = seconds.pos;
                let kind = ExprKind::Builtin { builtin: Builtin::Float, arg: Box::new(seconds) };
                wrap(AsyncOp::Sleep, Expr { kind, ty: Type::Float, pos: at }, Type::task(Type::None))
            }
            ("gather", _) => {
                let tasks = self.tasks(cx, args, pos)?;
                match tasks.ty.item() {
                    Type::Task(result) => {
                        let ty = Type::task(result.list());
                        wrap(AsyncOp::Gather, tasks, ty)
                    }
                    _ => unknown(pos),
                }
            }
            ("run" | "create_task" | "sleep", _) => {
                return err(pos, format!("asyncio.{name}() with {} argument(s) is not supported yet", args.len()));
            }
            _ => return err(pos, format!("'asyncio.{name}' is not supported yet; there are run, create_task, gather and sleep")),
        }))
    }

    /// The type of the task that something awaitable gets.
    fn task_type(&self, value: &Expr) -> Result<Type> {
        match value.ty {
            Type::Coroutine(result) => Ok(Type::Task(result)),
            Type::Task(_) | Type::Unknown => Ok(value.ty),
            ty => err(value.pos, format!("asyncio.gather() needs coroutines and tasks, not {ty}")),
        }
    }

    /// Starts all coroutines among the arguments of `gather`.
    fn tasks(&mut self, cx: &mut Context, args: &[ast::Expr], pos: Pos) -> Result<Expr> {
        let start = |value: Expr, ty| match value.ty {
            Type::Coroutine(_) => {
                let pos = value.pos;
                Expr { kind: ExprKind::Async { operation: AsyncOp::CreateTask, arg: Box::new(value) }, ty, pos }
            }
            _ => value,
        };
        if let [ast::Expr { kind: ast::ExprKind::Starred(list), .. }] = args {
            let list = self.sequence(cx, list)?;
            if list.ty == Type::Unknown {
                return Ok(list);
            }
            let ty = list.ty.item();
            let (clause, item) = self.each(cx, Iterable::Sequence(list), ty, pos)?;
            let ty = self.task_type(&item)?;
            let element = Box::new(start(item, ty));
            return Ok(Expr { kind: ExprKind::Comprehension { element, value: None, clauses: vec![clause] }, ty: ty.list(), pos });
        }
        let mut tasks = Vec::new();
        let mut ty = Type::Unknown;
        for arg in args {
            let value = self.expr(cx, arg)?;
            let task = self.task_type(&value)?;
            let Some(merged) = ty.mix(task) else {
                return err(arg.pos, "the results of asyncio.gather() must have the same type; await tasks one by one instead");
            };
            ty = merged;
            tasks.push(start(value, task));
        }
        for task in &mut tasks {
            self.refine(cx, task, ty);
        }
        Ok(Expr { kind: ExprKind::List(tasks), ty: ty.list(), pos })
    }
}
