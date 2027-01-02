//! Enums that are made by a call, as in `Color = Enum("Color", "RED GREEN")`. They
//! become classes before the names of a file are collected.

use crate::error::{err, Result};
use crate::imported;
use crate::parser::ast::*;

const KINDS: &[&str] = &["Enum", "IntEnum", "StrEnum", "Flag", "IntFlag"];

/// Replaces the calls at the top level.
pub fn expand(body: &mut [Stmt]) -> Result<()> {
    let known: Vec<(String, &str)> = KINDS.iter().flat_map(|kind| imported::names(body, "enum", kind).into_iter().map(move |name| (name, *kind))).collect();
    if known.is_empty() {
        return Ok(());
    }
    for stmt in body {
        let pos = stmt.pos;
        let StmtKind::Assign { name, value, .. } = &mut stmt.kind else { continue };
        let (base, args, keywords) = match &value.kind {
            ExprKind::Call { function, args, keywords } => (function.clone(), args, keywords),
            ExprKind::MethodCall { object, method, args, keywords } => match object.dotted() {
                Some(object) => (format!("{object}.{method}"), args, keywords),
                None => continue,
            },
            _ => continue,
        };
        let Some((_, kind)) = known.iter().find(|(known, _)| *known == base) else { continue };
        let mut start = 1;
        let mut members = args.get(1);
        for (keyword, value) in keywords {
            match (keyword.as_str(), &value.kind) {
                ("start", ExprKind::Integer(number)) => start = *number,
                ("names", _) => members = Some(value),
                ("module" | "qualname", _) => {}
                _ => return err(value.pos, format!("the argument '{keyword}' of {kind}() is not supported here")),
            }
        }
        let (Some(title), Some(members)) = (args.first(), members) else { continue };
        if args.len() > 2 || !matches!(&title.kind, ExprKind::Str(title) if title == name) {
            return err(title.pos, format!("the name of the enum must be written out, and be the name of the variable, as in {name} = {kind}(\"{name}\", ...)"));
        }
        let wrong = || err(members.pos, "the names of the members must be written out");
        let text = |expr: &Expr| match &expr.kind {
            ExprKind::Str(text) => Some(text.clone()),
            _ => None,
        };
        let mut pairs = Vec::new();
        match &members.kind {
            ExprKind::Str(names) => pairs.extend(names.replace(',', " ").split_whitespace().map(|name| (name.to_string(), None))),
            ExprKind::List(items) | ExprKind::Tuple(items) => {
                for item in items {
                    match &item.kind {
                        ExprKind::Str(name) => pairs.push((name.clone(), None)),
                        ExprKind::Tuple(pair) | ExprKind::List(pair) if pair.len() == 2 => match text(&pair[0]) {
                            Some(name) => pairs.push((name, Some(pair[1].clone()))),
                            None => return wrong(),
                        },
                        _ => return wrong(),
                    }
                }
            }
            ExprKind::Dict(items) => {
                for (key, value) in items {
                    let Some(name) = text(key) else { return wrong() };
                    pairs.push((name, Some(value.clone())));
                }
            }
            _ => return wrong(),
        }
        let mut items = Vec::new();
        for (i, (name, value)) in pairs.into_iter().enumerate() {
            let value = value.unwrap_or_else(|| {
                let kind = match *kind {
                    "StrEnum" => ExprKind::Str(name.to_lowercase()),
                    "Flag" | "IntFlag" => ExprKind::Integer(start << i.min(61)),
                    _ => ExprKind::Integer(start + i as i64),
                };
                Expr { kind, pos: members.pos }
            });
            items.push(Stmt { kind: StmtKind::Assign { name, annotation: None, value }, pos });
        }
        if items.is_empty() {
            items.push(Stmt { kind: StmtKind::Pass, pos });
        }
        let bases = vec![(base, value.pos)];
        stmt.kind = StmtKind::ClassDef(ClassDef { name: name.clone(), bases, made_base: None, body: items, decorators: Vec::new(), has_more: false, options: Vec::new() });
    }
    Ok(())
}
