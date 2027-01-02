//! What a file calls something from a library module, for what has to happen before
//! the names of the file are known.

use crate::parser::ast::*;

/// The names, possibly with dots, that stand for an item of a module after the imports at the top level.
pub fn names(body: &[Stmt], module: &str, item: &str) -> Vec<String> {
    let mut found = Vec::new();
    for stmt in body {
        match &stmt.kind {
            StmtKind::Import(list) => {
                let modules = list.iter().filter(|known| known.name == module);
                found.extend(modules.map(|known| format!("{}.{item}", known.alias.as_ref().unwrap_or(&known.name))));
            }
            StmtKind::ImportFrom { level: 0, module: from, names } if from == module => {
                found.extend(names.iter().filter(|known| known.name == item || known.name == "*").map(|known| known.alias.clone().unwrap_or(item.into())));
            }
            _ => {}
        }
    }
    found
}
