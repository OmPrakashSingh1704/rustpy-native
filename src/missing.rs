//! Imports that fail, as in `try: import numpy` with `except ImportError`.
//!
//! What exists is known when a program is compiled. So an import of something else
//! becomes a `raise`, if the program catches that, and what follows it in the block
//! is left out. Names that only those statements would have given have no value and
//! no type. Code that uses one of them raises a NameError instead.

use crate::error::{Pos, Result, MODULE_MARK};
use crate::parser::ast::*;
use crate::semantic::{assigned_names, global_names, target_names};
use std::collections::HashSet;

/// Why an import fails.
pub struct Failure {
    /// The names before the missing one, which are imported.
    pub before: Option<StmtKind>,
    /// Whether it is a whole module, and not a name in one.
    pub is_module: bool,
    pub message: String,
    /// The names that the statement does not give.
    pub names: Vec<String>,
}

type Probe<'a> = dyn FnMut(&Stmt) -> Result<Option<Failure>> + 'a;

/// Which errors a `try` or `with` around catches.
#[derive(Clone, Copy, Default)]
struct Caught {
    import: bool,
    module: bool,
}

/// Keeps only one block of an `if` that depends on the version of Python or on the
/// system, such as `if sys.version_info >= (3, 11):`, as the other one often imports
/// something that does not exist.
pub fn choose_blocks(body: &mut Vec<Stmt>) {
    let mut index = 0;
    while index < body.len() {
        if let StmtKind::If { condition, body: then_body, else_body } = &mut body[index].kind {
            if let Some(Known::Truth(found)) = constant(condition) {
                let mut chosen = std::mem::take(if found { then_body } else { else_body });
                if chosen.is_empty() {
                    // No block can be empty.
                    let pos = condition.pos;
                    chosen.push(Stmt { kind: StmtKind::Pass, pos });
                }
                body.splice(index..=index, chosen);
                continue;
            }
        }
        match &mut body[index].kind {
            StmtKind::FunctionDef(def) => choose_blocks(&mut def.body),
            StmtKind::ClassDef(def) => choose_blocks(&mut def.body),
            kind => kind.blocks_mut().into_iter().for_each(|block| choose_blocks(block)),
        }
        index += 1;
    }
}

/// A value that is the same in all runs of the program.
#[derive(Clone, PartialEq, PartialOrd)]
enum Known {
    Truth(bool),
    Number(i64),
    Text(String),
    Numbers(Vec<i64>),
    Texts(Vec<String>),
}

fn constant(e: &Expr) -> Option<Known> {
    let attribute = |e: &Expr, of: &str| match &e.kind {
        ExprKind::Attribute { object, name } if matches!(&object.kind, ExprKind::Name(module) if module == of) => Some(name.clone()),
        _ => None,
    };
    let version = vec![3, 13, 0];
    Some(match &e.kind {
        ExprKind::Integer(value) => Known::Number(*value),
        ExprKind::Str(text) => Known::Text(text.clone()),
        ExprKind::Tuple(items) => {
            let items: Option<Vec<Known>> = items.iter().map(constant).collect();
            let items = items?;
            let numbers: Option<Vec<i64>> = items.iter().map(|item| if let Known::Number(n) = item { Some(*n) } else { None }).collect();
            match numbers {
                Some(numbers) => Known::Numbers(numbers),
                None => Known::Texts(items.into_iter().map(|item| if let Known::Text(text) = item { Some(text) } else { None }).collect::<Option<_>>()?),
            }
        }
        ExprKind::Attribute { object, name } => match (attribute(e, "sys").as_deref(), attribute(e, "os").as_deref()) {
            (Some("version_info"), _) => Known::Numbers(version),
            (Some("platform"), _) => Known::Text(if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" }.into()),
            (_, Some("name")) => Known::Text(if cfg!(windows) { "nt" } else { "posix" }.into()),
            _ if attribute(object, "sys").as_deref() == Some("version_info") => match name.as_str() {
                "major" => Known::Number(3),
                "minor" => Known::Number(13),
                _ => return None,
            },
            _ => return None,
        },
        ExprKind::Index { base, index } if attribute(base, "sys").as_deref() == Some("version_info") => match constant(index)? {
            Known::Number(at @ 0..3) => Known::Number(version[at as usize]),
            _ => return None,
        },
        ExprKind::Slice { base, lower: None, upper: Some(upper), step: None } if attribute(base, "sys").as_deref() == Some("version_info") => match constant(upper)? {
            Known::Number(at @ 0..=3) => Known::Numbers(version[..at as usize].to_vec()),
            _ => return None,
        },
        ExprKind::MethodCall { object, method, args, keywords } if method == "startswith" && args.len() == 1 && keywords.is_empty() => {
            match (constant(object)?, constant(&args[0])?) {
                // It must depend on the system.
                (Known::Text(text), Known::Text(start)) if matches!(object.kind, ExprKind::Attribute { .. }) => Known::Truth(text.starts_with(&start)),
                _ => return None,
            }
        }
        ExprKind::Unary { op: UnaryOp::Not, operand } => match constant(operand)? {
            Known::Truth(value) => Known::Truth(!value),
            _ => return None,
        },
        ExprKind::Logical { left, op, right } => {
            let ends = *op == LogicalOp::Or;
            match (constant(left), constant(right)) {
                (Some(Known::Truth(left)), _) if left == ends => Known::Truth(ends),
                (Some(Known::Truth(_)), Some(Known::Truth(right))) => Known::Truth(right),
                _ => return None,
            }
        }
        ExprKind::Compare { first, rest } if rest.len() == 1 => {
            // One of them must be about Python or the system.
            let is_written = |e: &Expr| matches!(e.kind, ExprKind::Str(_) | ExprKind::Integer(_) | ExprKind::Tuple(_));
            if is_written(first) && is_written(&rest[0].1) {
                return None;
            }
            let (left, right) = (constant(first)?, constant(&rest[0].1)?);
            if std::mem::discriminant(&left) != std::mem::discriminant(&right) {
                return None;
            }
            Known::Truth(match rest[0].0 {
                CompareOp::Eq => left == right,
                CompareOp::Ne => left != right,
                CompareOp::Lt => left < right,
                CompareOp::Le => left <= right,
                CompareOp::Gt => left > right,
                CompareOp::Ge => left >= right,
            })
        }
        ExprKind::Contains { item, container, negated } => match (constant(item)?, constant(container)?) {
            (Known::Text(text), Known::Texts(all)) if matches!(item.kind, ExprKind::Attribute { .. }) => Known::Truth(all.contains(&text) != *negated),
            _ => return None,
        }
        _ => return None,
    })
}

/// Replaces imports that fail where the program catches the error.
pub fn replace(body: &mut Vec<Stmt>, probe: &mut Probe) -> Result<()> {
    scope(body, &HashSet::new(), &HashSet::new(), false, probe)
}

/// `outer` are the names of the scopes around that have no value.
fn scope(body: &mut Vec<Stmt>, params: &HashSet<String>, outer: &HashSet<String>, in_function: bool, probe: &mut Probe) -> Result<()> {
    let mut lost = HashSet::new();
    block(body, Caught::default(), &mut lost, probe)?;
    let mut bound = params.clone();
    bound_names(body, &mut bound);
    let mut globals = HashSet::new();
    global_names(body, &mut globals);
    bound.retain(|name| !globals.contains(name));
    lost.retain(|name| !bound.contains(name));
    let mut names = Names { own: lost, outer: outer.difference(&bound).cloned().collect(), in_function };
    names.outer.retain(|name| !names.own.contains(name));
    names.block(body, probe)
}

/// The names that statements give, also imports and definitions.
fn bound_names(body: &[Stmt], out: &mut HashSet<String>) {
    assigned_names(body, out);
    for stmt in body {
        match &stmt.kind {
            StmtKind::FunctionDef(FunctionDef { name, .. }) | StmtKind::ClassDef(ClassDef { name, .. }) => {
                out.insert(name.clone());
            }
            StmtKind::Import(names) => out.extend(names.iter().map(|item| match &item.alias {
                Some(alias) => alias.clone(),
                None => item.name.split('.').next().expect("never empty").into(),
            })),
            StmtKind::ImportFrom { names, .. } => out.extend(names.iter().map(|item| item.alias.clone().unwrap_or(item.name.clone()))),
            _ => {}
        }
        for block in stmt.parts().1 {
            bound_names(block, out);
        }
    }
}

fn caught(classes: &[Expr]) -> Caught {
    let mut found = Caught::default();
    for class in classes {
        match &class.kind {
            ExprKind::Name(name) => match name.as_str() {
                "ImportError" | "Exception" | "BaseException" => found = Caught { import: true, module: true },
                "ModuleNotFoundError" => found.module = true,
                _ => {}
            },
            ExprKind::Tuple(items) => {
                let inner = caught(items);
                found = Caught { import: found.import || inner.import, module: found.module || inner.module };
            }
            _ => {}
        }
    }
    found
}

/// Replaces the imports in a block. Collects the names that get lost.
fn block(body: &mut Vec<Stmt>, around: Caught, lost: &mut HashSet<String>, probe: &mut Probe) -> Result<()> {
    let mut index = 0;
    while index < body.len() {
        let pos = body[index].pos;
        match &mut body[index].kind {
            StmtKind::Import(_) | StmtKind::ImportFrom { .. } if around.module => {
                let Some(failure) = probe(&body[index])? else {
                    index += 1;
                    continue;
                };
                if !failure.is_module && !around.import {
                    index += 1;
                    continue;
                }
                bound_names(&body[index + 1..], lost);
                lost.extend(failure.names);
                body.truncate(index);
                body.extend(failure.before.map(|kind| Stmt { kind, pos }));
                let class = if failure.is_module { "ModuleNotFoundError" } else { "ImportError" };
                let args = vec![Expr { kind: ExprKind::Str(failure.message), pos }];
                let value = Expr { kind: ExprKind::Call { function: class.into(), args, keywords: Vec::new() }, pos };
                body.push(Stmt { kind: StmtKind::Raise { value: Some(value), cause: None }, pos });
                return Ok(());
            }
            StmtKind::Try { body, handlers, else_body, finally_body } => {
                let mut inside = around;
                for handler in &*handlers {
                    let found = handler.classes.as_ref().map_or(Caught { import: true, module: true }, |classes| caught(classes));
                    inside = Caught { import: inside.import || found.import, module: inside.module || found.module };
                }
                block(body, inside, lost, probe)?;
                for handler in handlers {
                    block(&mut handler.body, around, lost, probe)?;
                }
                block(else_body, around, lost, probe)?;
                block(finally_body, around, lost, probe)?;
            }
            StmtKind::With { manager, body, .. } => {
                let mut inside = around;
                if let ExprKind::Call { function: name, args, .. } | ExprKind::MethodCall { method: name, args, .. } = &manager.kind {
                    if name == "suppress" {
                        let found = caught(args);
                        inside = Caught { import: around.import || found.import, module: around.module || found.module };
                    }
                }
                block(body, inside, lost, probe)?;
            }
            StmtKind::FunctionDef(_) | StmtKind::ClassDef(_) => {}
            kind => {
                for inner in kind.blocks_mut() {
                    block(inner, around, lost, probe)?;
                }
            }
        }
        index += 1;
    }
    Ok(())
}

/// Names without a value.
struct Names {
    own: HashSet<String>,
    /// Those of scopes around.
    outer: HashSet<String>,
    in_function: bool,
}

impl Names {
    fn has(&self, name: &str) -> bool {
        self.own.contains(name) || self.outer.contains(name)
    }

    fn all(&self) -> HashSet<String> {
        self.own.union(&self.outer).cloned().collect()
    }

    /// A call that raises the error for a name.
    fn failing(&self, name: &str, pos: Pos) -> Expr {
        let function = if self.in_function && self.own.contains(name) { "_unbound" } else { "_undefined" };
        let args = vec![Expr { kind: ExprKind::Str(name.into()), pos }];
        Expr { kind: ExprKind::Call { function: format!("{function}{MODULE_MARK}_builtins"), args, keywords: Vec::new() }, pos }
    }

    fn block(&self, body: &mut Vec<Stmt>, probe: &mut Probe) -> Result<()> {
        for stmt in body {
            if let Some(name) = self.stmt(stmt, probe)? {
                let value = self.failing(&name, stmt.pos);
                stmt.kind = match stmt.kind {
                    StmtKind::Return(_) => StmtKind::Return(Some(value)),
                    _ => StmtKind::Expr(value),
                };
            }
        }
        Ok(())
    }

    /// Replaces what uses such a name inside of a statement. Returns the name if the
    /// statement itself does, as soon as it runs.
    fn stmt(&self, stmt: &mut Stmt, probe: &mut Probe) -> Result<Option<String>> {
        match &mut stmt.kind {
            StmtKind::FunctionDef(def) => {
                let defaults = def.params.iter_mut().filter_map(|param| param.default.as_mut());
                if let Some(name) = self.exprs(def.decorators.iter_mut().chain(defaults)) {
                    return Ok(Some(name));
                }
                def.params.iter_mut().for_each(|param| self.annotation(&mut param.annotation));
                let params = def.params.iter().map(|param| param.name.clone()).collect();
                scope(&mut def.body, &params, &self.all(), true, probe)?;
                return Ok(None);
            }
            StmtKind::ClassDef(def) => {
                let first = |name: &str| name.split('.').next().unwrap_or(name).to_string();
                if let Some((base, _)) = def.bases.iter().find(|(base, _)| self.has(&first(base))) {
                    return Ok(Some(first(base)));
                }
                if let Some(name) = self.exprs(def.decorators.iter_mut()) {
                    return Ok(Some(name));
                }
                // Methods do not see the names of the class.
                let mut own = HashSet::new();
                bound_names(&def.body, &mut own);
                for inner in &mut def.body {
                    if let StmtKind::FunctionDef(_) | StmtKind::ClassDef(_) = inner.kind {
                        if let Some(name) = self.stmt(inner, probe)? {
                            return Ok(Some(name));
                        }
                    }
                }
                let left: HashSet<String> = self.all().difference(&own).cloned().collect();
                let inside = Names { own: HashSet::new(), outer: left, in_function: self.in_function };
                for inner in &mut def.body {
                    if !matches!(inner.kind, StmtKind::FunctionDef(_) | StmtKind::ClassDef(_)) {
                        if let Some(name) = inside.stmt(inner, probe)? {
                            return Ok(Some(name));
                        }
                    }
                }
                return Ok(None);
            }
            _ if self.own.is_empty() && self.outer.is_empty() => {}
            StmtKind::Expr(e) | StmtKind::Return(Some(e)) => return Ok(self.expr(e)),
            StmtKind::Assign { annotation, value, .. } => {
                self.annotation(annotation);
                return Ok(self.expr(value));
            }
            StmtKind::AugAssign { value, .. } => return Ok(self.expr(value)),
            StmtKind::AssignIndex { base, index, value } | StmtKind::AugAssignIndex { base, index, value, .. } => {
                return Ok(self.exprs([value, base, index]));
            }
            StmtKind::AssignAttribute { object, annotation, value, .. } => {
                self.annotation(annotation);
                return Ok(self.exprs([value, object]));
            }
            StmtKind::AugAssignAttribute { object, value, .. } => return Ok(self.exprs([object, value])),
            StmtKind::Unpack { target, value } => return Ok(self.exprs([value, target])),
            StmtKind::Delete(targets) => return Ok(self.exprs(targets.iter_mut())),
            StmtKind::Raise { value, cause } => return Ok(self.exprs(value.iter_mut().chain(cause))),
            StmtKind::Assert { condition, message } => {
                if let Some(name) = self.expr(condition) {
                    return Ok(Some(name));
                }
                message.iter_mut().for_each(|e| self.lazy(e));
            }
            StmtKind::If { condition: e, .. } | StmtKind::While { condition: e, .. } => {
                if let Some(name) = self.expr(e) {
                    return Ok(Some(name));
                }
            }
            StmtKind::For { target, iterable, .. } => {
                if let Some(name) = self.exprs([iterable, target]) {
                    return Ok(Some(name));
                }
            }
            StmtKind::With { manager, target, .. } => {
                if let Some(name) = self.exprs([manager].into_iter().chain(target)) {
                    return Ok(Some(name));
                }
            }
            _ => {}
        }
        for block in stmt.kind.blocks_mut() {
            self.block(block, probe)?;
        }
        Ok(None)
    }

    /// An annotation only helps with types, and there is none for these.
    fn annotation(&self, annotation: &mut Option<Annotation>) {
        fn mentions(names: &Names, annotation: &Annotation) -> bool {
            names.has(annotation.name.split('.').next().unwrap_or_default()) || annotation.args.iter().any(|inner| mentions(names, inner))
        }
        if annotation.as_ref().is_some_and(|annotation| mentions(self, annotation)) {
            *annotation = None;
        }
    }

    fn exprs<'e>(&self, exprs: impl IntoIterator<Item = &'e mut Expr>) -> Option<String> {
        exprs.into_iter().find_map(|e| self.expr(e))
    }

    /// An expression that may not be evaluated.
    fn lazy(&self, e: &mut Expr) {
        if let Some(name) = self.expr(e) {
            *e = self.failing(&name, e.pos);
        }
    }

    /// The name if evaluating the expression uses it in any case.
    fn expr(&self, e: &mut Expr) -> Option<String> {
        match &mut e.kind {
            ExprKind::Name(name) => return self.has(name).then(|| name.clone()),
            ExprKind::Call { function, .. } if self.has(function) => return Some(function.clone()),
            ExprKind::Lambda(def) => {
                let found = self.exprs(def.params.iter_mut().filter_map(|param| param.default.as_mut()));
                let params = def.params.iter().map(|param| param.name.clone()).collect();
                let outer = self.all().difference(&params).cloned().collect();
                let inside = Names { own: HashSet::new(), outer, in_function: true };
                // There is only a `return`, without imports.
                inside.block(&mut def.body, &mut |_| Ok(None)).expect("nothing in it can fail");
                return found;
            }
            ExprKind::Logical { left, right, .. } => {
                let found = self.expr(left);
                self.lazy(right);
                return found;
            }
            ExprKind::Conditional { condition, then_value, else_value } => {
                let found = self.expr(condition);
                self.lazy(then_value);
                self.lazy(else_value);
                return found;
            }
            ExprKind::Comprehension { clauses, .. } | ExprKind::Generator { clauses, .. } => {
                let found = self.expr(&mut clauses[0].iterable);
                let mut own = HashSet::new();
                clauses.iter().for_each(|clause| target_names(&clause.target, &mut own));
                let inside = Names {
                    own: self.own.difference(&own).cloned().collect(),
                    outer: self.outer.difference(&own).cloned().collect(),
                    in_function: self.in_function,
                };
                let is_first = clauses[0].iterable.pos;
                for child in e.children_mut() {
                    if child.pos != is_first {
                        inside.lazy(child);
                    }
                }
                return found;
            }
            _ => {}
        }
        self.exprs(e.children_mut())
    }
}
