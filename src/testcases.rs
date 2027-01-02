//! What `unittest` finds out about classes while a program runs, and the compiler has
//! to write down here.
//!
//! A class with methods such as `test_add` gets methods that know their names, call one
//! of them by its name, and say which ones are skipped. Calls of `unittest.main` and of
//! the functions that load tests get the classes of the program with tests.

use crate::error::{Pos, Result};
use crate::made_classes::methods_of;
use crate::parser::ast::*;
use crate::semantic::assigned_names;
use std::collections::{HashMap, HashSet};

/// The functions that get the classes, as the argument `_cases`.
pub const COLLECTING: &[&str] = &["main¦unittest"];

/// Marks of tests. The first argument of some is a condition.
const MARKS: &[&str] = &["skip", "skipIf", "skipUnless", "expectedFailure"];

/// The name of a mark and its arguments.
fn mark(decorator: &Expr) -> Option<(&str, Vec<Expr>)> {
    let (name, args) = match &decorator.kind {
        ExprKind::Name(name) => (name, Vec::new()),
        ExprKind::Attribute { object, name } if matches!(object.kind, ExprKind::Name(_)) => (name, Vec::new()),
        ExprKind::Call { function: name, args, keywords } => (name, all(args, keywords)),
        ExprKind::MethodCall { object, method: name, args, keywords } if matches!(object.kind, ExprKind::Name(_)) => (name, all(args, keywords)),
        _ => return None,
    };
    MARKS.contains(&name.as_str()).then_some((name.as_str(), args))
}

fn all(args: &[Expr], keywords: &[(String, Expr)]) -> Vec<Expr> {
    args.iter().chain(keywords.iter().map(|(_, e)| e)).cloned().collect()
}

/// The condition and the reason of a mark that skips.
fn skipped(name: &str, args: Vec<Expr>, pos: Pos) -> Option<(Expr, Expr)> {
    let make = |kind| Expr { kind, pos };
    let mut args = args.into_iter();
    let condition = match name {
        "skip" => make(ExprKind::Bool(true)),
        "skipIf" => args.next()?,
        "skipUnless" => make(ExprKind::Unary { op: UnaryOp::Not, operand: Box::new(args.next()?) }),
        _ => return None,
    };
    Some((condition, args.next().unwrap_or_else(|| make(ExprKind::Str(String::new())))))
}

/// Names that `setUpClass` and `tearDownClass` assign with `cls.name = value`.
fn class_attributes(body: &[Stmt], own: &str, out: &mut Vec<String>) {
    for stmt in body {
        let mut note = |object: &Expr, name: &String| {
            if matches!(&object.kind, ExprKind::Name(known) if known == own) && !out.contains(name) {
                out.push(name.clone());
            }
        };
        match &stmt.kind {
            StmtKind::AssignAttribute { object, name, .. } => note(object, name),
            StmtKind::Unpack { target, .. } => {
                if let ExprKind::Tuple(items) | ExprKind::Chain(items) = &target.kind {
                    for item in items {
                        if let ExprKind::Attribute { object, name } = &item.kind {
                            note(object, name);
                        }
                    }
                }
            }
            _ => {}
        }
        stmt.parts().1.into_iter().for_each(|block| class_attributes(block, own, out));
    }
}

/// The first line of the text at the start of a method, as Python's source.
fn doc(def: &FunctionDef) -> Option<String> {
    let Some(Stmt { kind: StmtKind::Expr(Expr { kind: ExprKind::Str(text), .. }), .. }) = def.body.first() else { return None };
    Some(text.trim().lines().next().unwrap_or_default().trim().to_string())
}

/// Adds the methods to the classes of a module. Returns its classes with their bases.
pub fn prepare(body: &mut [Stmt], module: &str, has_marks: bool) -> Result<HashMap<String, Vec<String>>> {
    let mut classes = HashMap::new();
    let mut variables: HashMap<String, HashSet<String>> = HashMap::new();
    for stmt in body {
        let pos = stmt.pos;
        let StmtKind::ClassDef(def) = &mut stmt.kind else { continue };
        classes.insert(def.name.clone(), def.bases.iter().map(|(base, _)| base.clone()).collect());
        let mut known = HashSet::new();
        assigned_names(&def.body, &mut known);
        for (base, _) in &def.bases {
            known.extend(variables.get(base).into_iter().flatten().cloned());
        }
        add_methods(def, module, has_marks, &mut known, pos)?;
        variables.insert(def.name.clone(), known);
    }
    Ok(classes)
}

fn add_methods(def: &mut ClassDef, module: &str, has_marks: bool, variables: &mut HashSet<String>, pos: Pos) -> Result<()> {
    let mut names = Vec::new();
    let mut docs = Vec::new();
    // For which test, or for all, and the condition and the reason
    let mut skips: Vec<(Option<String>, Expr, Expr)> = Vec::new();
    let mut expected = Vec::new();
    let mut attributes = Vec::new();
    let is_test = def.body.iter().any(|stmt| {
        matches!(&stmt.kind, StmtKind::FunctionDef(method) if method.name.starts_with("test") || method.name == "runTest" || method.name == "setUpClass")
    });
    if !is_test {
        return Ok(());
    }
    if has_marks {
        def.decorators.retain(|decorator| {
            let Some((condition, reason)) = mark(decorator).and_then(|(name, args)| skipped(name, args, decorator.pos)) else { return true };
            skips.push((None, condition, reason));
            false
        });
    }
    for stmt in &mut def.body {
        let StmtKind::FunctionDef(method) = &mut stmt.kind else { continue };
        if method.name == "setUpClass" || method.name == "tearDownClass" {
            if let Some(own) = method.params.first() {
                class_attributes(&method.body, &own.name, &mut attributes);
            }
        }
        if !method.name.starts_with("test") && method.name != "runTest" {
            continue;
        }
        let name = method.name.clone();
        if has_marks {
            method.decorators.retain(|decorator| match mark(decorator) {
                Some(("expectedFailure", _)) => {
                    expected.push(name.clone());
                    false
                }
                Some((kind, args)) => match skipped(kind, args, decorator.pos) {
                    Some((condition, reason)) => {
                        skips.push((Some(name.clone()), condition, reason));
                        false
                    }
                    None => true,
                },
                None => true,
            });
        }
        if let Some(text) = doc(method) {
            docs.push((name.clone(), text));
        }
        names.push(name);
    }

    let mut text = String::new();
    let list: Vec<String> = names.iter().map(|name| format!("'{name}'")).collect();
    text += &format!("    def _test_names(self):\n        return super()._test_names() + [{}]\n", list.join(", "));
    text += "    def _call_test(self, name):\n";
    for name in &names {
        text += &format!("        if name == '{name}':\n            self.{name}()\n            return\n");
    }
    text += "        super()._call_test(name)\n";
    text += &format!("    def _test_module(self):\n        return {module:?}\n");
    if !docs.is_empty() {
        text += "    def _test_doc(self, name):\n";
        for (name, _) in &docs {
            text += &format!("        if name == '{name}':\n            return ''\n");
        }
        text += "        return super()._test_doc(name)\n";
    }
    if !expected.is_empty() {
        let list: Vec<String> = expected.iter().map(|name| format!("'{name}', ")).collect();
        text += &format!("    def _test_expected(self, name):\n        return name in ({}) or super()._test_expected(name)\n", list.concat());
    }
    if !skips.is_empty() {
        text += "    def _test_skipped(self, name):\n";
        for _ in &skips {
            text += "        if name:\n            return ''\n";
        }
        text += "        return super()._test_skipped(name)\n";
    }
    let mut methods = methods_of(&text, pos)?;
    // Texts and expressions of the program itself.
    for stmt in &mut methods {
        let StmtKind::FunctionDef(method) = &mut stmt.kind else { continue };
        for (i, stmt) in method.body.iter_mut().enumerate() {
            let StmtKind::If { condition, body, .. } = &mut stmt.kind else { continue };
            let [Stmt { kind: StmtKind::Return(Some(value)), .. }] = &mut body[..] else { continue };
            if method.name == "_test_doc" {
                value.kind = ExprKind::Str(docs[i].1.clone());
            } else if method.name == "_test_skipped" {
                let (name, when, reason) = skips[i].clone();
                *value = reason;
                let pos = condition.pos;
                *condition = match name {
                    Some(name) => {
                        let text = Expr { kind: ExprKind::Str(name), pos };
                        let left = ExprKind::Compare { first: Box::new(condition.clone()), rest: vec![(CompareOp::Eq, text)] };
                        Expr { kind: ExprKind::Logical { left: Box::new(Expr { kind: left, pos }), op: LogicalOp::And, right: Box::new(when) }, pos }
                    }
                    None => when,
                };
            }
        }
    }
    def.body.extend(methods);
    attributes.retain(|name| !variables.contains(name));
    variables.extend(attributes.iter().cloned());
    for name in attributes {
        let value = Expr { kind: ExprKind::None, pos };
        def.body.insert(0, Stmt { kind: StmtKind::Assign { name, annotation: None, value }, pos });
    }
    Ok(())
}
