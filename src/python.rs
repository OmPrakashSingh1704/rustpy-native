//! Modules for CPython, with `rustpy build --module`.
//!
//! The file becomes a module of a small program that is written here. That has a
//! function for each one that Python can call. It converts the arguments as their
//! annotations say, and the result as its type says, with the functions in
//! `src/library/_python.py`. `src/runtime/python.rs` calls them by their number.

use crate::error::{err, Pos, Result};
use crate::lexer;
use crate::parser::ast::{Annotation, Expr, ExprKind, FunctionDef, Param, ParamKind, StmtKind, UnaryOp};
use crate::parser;
use std::collections::HashMap;
use std::fmt::Write;

/// The function that the runtime calls.
pub const ENTRY: &str = "_x_call";

/// What a file offers to Python.
pub struct Exports {
    /// The program that imports the file.
    pub program: String,
    /// The library in Rust that exports it all to CPython.
    pub library: String,
    /// Which functions are left out, and why.
    pub notes: Vec<(Pos, String)>,
    pub count: usize,
}

/// Functions that convert containers, by their type.
#[derive(Default)]
struct Converters {
    names: HashMap<String, String>,
    text: String,
}

fn shown(annotation: &Annotation) -> String {
    let args = || annotation.args.iter().map(shown).collect::<Vec<_>>();
    match annotation.name.as_str() {
        "Union" => args().join(" | "),
        "Optional" => format!("{} | None", args().join(", ")),
        name if annotation.args.is_empty() => name.into(),
        name => format!("{}[{}]", name.to_lowercase(), args().join(", ")),
    }
}

/// The numbers of `py_python_kind` that a type accepts.
fn kinds(annotation: &Annotation) -> &'static [i64] {
    match annotation.name.as_str() {
        "None" => &[1],
        "bool" => &[2],
        "float" => &[3, 4],
        "int" => &[4],
        "str" => &[5],
        "bytes" => &[6],
        "list" | "List" => &[7],
        "tuple" | "Tuple" => &[8],
        "dict" | "Dict" => &[9],
        "set" | "Set" => &[10],
        "frozenset" | "FrozenSet" => &[11],
        _ => &[],
    }
}

impl Converters {
    /// An expression that converts the object `x`. `what` and `inside` are the names of
    /// the messages for the value itself and for what is in it. The error is the
    /// type that is not supported.
    fn convert(&mut self, ty: &Annotation, x: &str, what: &str, inside: &str) -> std::result::Result<String, String> {
        let name = ty.name.as_str();
        if let ("int" | "float" | "bool" | "str" | "bytes" | "None", []) = (name, &ty.args[..]) {
            return Ok(format!("_x_take_{}({x}, {what})", name.to_lowercase()));
        }
        let key = shown(ty);
        if let Some(function) = self.names.get(&key) {
            return Ok(format!("{function}({x}, {what}, {inside})"));
        }
        let mut body = String::new();
        let list = |kind: i64| format!("    _x_l = _x_items(x, {kind}, what)\n");
        match (name.to_lowercase().as_str(), &ty.args[..]) {
            ("list", [item]) => {
                let item = self.convert(item, "_x_item(_x_l, i)", "inside", "inside")?;
                body = format!("{}    return [{item} for i in range(_x_length(_x_l))]\n", list(7));
            }
            ("tuple", [item, rest]) if rest.name == "..." => {
                let item = self.convert(item, "_x_item(_x_l, i)", "inside", "inside")?;
                body = format!("{}    return tuple([{item} for i in range(_x_length(_x_l))])\n", list(8));
            }
            ("tuple", items) if !items.is_empty() => {
                body = list(8);
                let error = "raise TypeError(f\"{what} a tuple of length {_x_length(_x_l)}\")";
                write!(body, "    if _x_length(_x_l) != {}:\n        {error}\n", items.len()).unwrap();
                let items: std::result::Result<Vec<_>, _> =
                    items.iter().enumerate().map(|(i, item)| self.convert(item, &format!("_x_item(_x_l, {i})"), "inside", "inside")).collect();
                writeln!(body, "    return ({},)", items?.join(", ")).unwrap();
            }
            (kind @ ("set" | "frozenset"), [item]) => {
                let item = self.convert(item, "_x_item(_x_l, i)", "inside", "inside")?;
                body = list(if kind == "set" { 10 } else { 11 });
                let set = format!("{{{item} for i in range(_x_length(_x_l))}}");
                writeln!(body, "    return {}", if kind == "set" { set } else { format!("frozenset({set})") }).unwrap();
            }
            ("dict", [key, value]) => {
                let key = self.convert(key, "_x_item(_x_item(_x_l, i), 0)", "inside", "inside")?;
                let value = self.convert(value, "_x_item(_x_item(_x_l, i), 1)", "inside", "inside")?;
                body = format!("{}    return {{{key}: {value} for i in range(_x_length(_x_l))}}\n", list(9));
            }
            ("optional", [item]) => {
                let item = self.convert(item, "x", "what", "inside")?;
                body = format!("    return None if _x_kind(x) == 1 else {item}\n");
            }
            ("union", items) => {
                let mut seen = Vec::new();
                body += "    kind = _x_kind(x)\n";
                // Whole numbers only become floats if nothing fits better.
                let has_int = items.iter().any(|item| item.name == "int");
                for item in items {
                    let mut kinds: Vec<i64> = kinds(item).to_vec();
                    kinds.retain(|kind| !(has_int && item.name == "float" && *kind == 4));
                    if item.name == "int" && !items.iter().any(|item| item.name == "bool") {
                        kinds.push(2);
                    }
                    if kinds.is_empty() || kinds.iter().any(|kind| seen.contains(kind)) {
                        return Err(key);
                    }
                    seen.extend_from_slice(&kinds);
                    let tests: Vec<String> = kinds.iter().map(|kind| format!("kind == {kind}")).collect();
                    let value = self.convert(item, "x", "what", "inside")?;
                    write!(body, "    if {}:\n        return {value}\n", tests.join(" or ")).unwrap();
                }
                body += "    _x_wrong(x, what)\n    raise TypeError(what)\n";
            }
            _ => return Err(key),
        }
        let function = format!("_x_take{}", self.names.len());
        write!(self.text, "def {function}(x, what, inside):\n{body}\n\n").unwrap();
        self.names.insert(key, function.clone());
        Ok(format!("{function}({x}, {what}, {inside})"))
    }
}

/// A constant default as Python code.
fn constant(value: &Expr) -> Option<String> {
    Some(match &value.kind {
        ExprKind::Integer(number) => number.to_string(),
        ExprKind::BigInteger(digits) => format!("0x{digits}"),
        ExprKind::Float(number) if number.is_finite() => format!("{number:?}"),
        ExprKind::Str(text) => quoted(text),
        ExprKind::Bool(value) => if *value { "True" } else { "False" }.into(),
        ExprKind::None => "None".into(),
        ExprKind::Unary { op: UnaryOp::Neg, operand } => format!("-{}", constant(operand)?),
        _ => return None,
    })
}

fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            ' '..='~' => out.push(c),
            c => write!(out, "\\U{:08x}", c as u32).unwrap(),
        }
    }
    out + "\""
}

/// Parameters with a default that is not constant can be left out of the call, for
/// which each combination needs a call of its own.
const MOST_OPEN_DEFAULTS: usize = 4;

/// The function that calls one of the file. The error says why there is none.
fn wrapper(module: &str, number: usize, def: &FunctionDef, converters: &mut Converters) -> std::result::Result<String, String> {
    if def.is_async {
        return Err("async functions cannot be called from Python yet".into());
    }
    let mut body = String::new();
    let mut arguments = Vec::new();
    let mut open = Vec::new();
    for (i, param) in def.params.iter().enumerate() {
        let Param { name, kind, annotation, default } = param;
        if let ParamKind::Rest | ParamKind::KeywordRest = kind {
            return Err("parameters such as *args are not supported here yet".into());
        }
        let Some(annotation) = annotation else {
            return Err(format!("the parameter '{name}' needs a type, as in '{name}: int'"));
        };
        let what = format!("{}() argument '{name}' must be {}", def.name, shown(annotation));
        writeln!(body, "    x{i} = _x_slot(arguments, {i})").unwrap();
        let (outside, inside) = (quoted(&format!("{what}, not")), quoted(&format!("{what}, but it contains")));
        let mut value = converters
            .convert(annotation, &format!("x{i}"), &outside, &inside)
            .map_err(|ty| format!("the type '{ty}' of the parameter '{name}' is not supported here yet"))?;
        match default.as_ref().map(constant) {
            None => {}
            Some(Some(default)) => {
                // As in `x: int = None`.
                let is_none = if default == "None" { format!(" and _x_kind(x{i}) != 1") } else { String::new() };
                value = format!("{value} if x{i} != 0{is_none} else {default}");
            }
            Some(None) if *kind == ParamKind::PositionalOnly => {
                return Err(format!("the default of the positional parameter '{name}' must be a constant"));
            }
            Some(None) => open.push(i),
        }
        let name = if *kind == ParamKind::PositionalOnly { String::new() } else { format!("{name}=") };
        arguments.push((name, value));
    }
    if open.len() > MOST_OPEN_DEFAULTS {
        return Err("it has too many defaults that are not constants".into());
    }
    // The first case has all arguments.
    for case in 0..1usize << open.len() {
        let left_out: Vec<usize> = open.iter().enumerate().filter(|(bit, _)| case >> bit & 1 != 0).map(|(_, i)| *i).collect();
        let given: Vec<String> =
            arguments.iter().enumerate().filter(|(i, _)| !left_out.contains(i)).map(|(_, (name, value))| format!("{name}{value}")).collect();
        let tests: Vec<String> = open.iter().map(|i| format!("x{i} {} 0", if left_out.contains(i) { "==" } else { "!=" })).collect();
        let indent = if tests.is_empty() { "" } else { "    " };
        if !tests.is_empty() {
            writeln!(body, "    if {}:", tests.join(" and ")).unwrap();
        }
        writeln!(body, "{indent}    return _x_give({module}.{}({}))", def.name, given.join(", ")).unwrap();
    }
    if !open.is_empty() {
        body += "    return 0\n";
    }
    Ok(format!("def _x_call{number}(arguments):\n{body}\n\n"))
}

/// The signature in the form that `inspect.signature` reads, and the docstring.
fn documentation(def: &FunctionDef) -> String {
    let mut params: Vec<String> = Vec::new();
    let mut before = ParamKind::Plain;
    for param in &def.params {
        if before == ParamKind::PositionalOnly && param.kind != before {
            params.push("/".into());
        }
        if param.kind == ParamKind::KeywordOnly && before != param.kind {
            params.push("*".into());
        }
        before = param.kind;
        let default = param.default.as_ref().map(|default| format!("={}", constant(default).unwrap_or("...".into())));
        params.push(format!("{}{}", param.name, default.unwrap_or_default()));
    }
    if before == ParamKind::PositionalOnly {
        params.push("/".into());
    }
    let text = match def.body.first().map(|stmt| &stmt.kind) {
        Some(StmtKind::Expr(Expr { kind: ExprKind::Str(text), .. })) => text.as_str(),
        _ => "",
    };
    format!("{}({})\n--\n\n{text}", def.name, params.join(", "))
}

/// Finds out what `text`, the file of the module `name`, offers.
pub fn exports(name: &str, text: &str) -> Result<Exports> {
    let body = parser::parse(&lexer::tokenize(text)?)?.body;
    let mut functions: Vec<(Pos, &FunctionDef)> = Vec::new();
    for stmt in &body {
        if let StmtKind::FunctionDef(def) = &stmt.kind {
            // As in Python, the last definition counts.
            functions.retain(|(_, other)| other.name != def.name);
            functions.push((stmt.pos, def));
        }
    }
    let mut converters = Converters::default();
    let mut wrappers = String::new();
    let mut notes = Vec::new();
    let mut cases = String::new();
    let (mut table, mut calls) = (String::new(), String::new());
    let mut count = 0;
    for (pos, def) in functions.into_iter().filter(|(_, def)| !def.name.starts_with('_')) {
        let number = count + 1;
        match wrapper(name, number, def, &mut converters) {
            Ok(text) => {
                count = number;
                wrappers += &text;
                write!(cases, "    if number == {number}:\n        return _x_call{number}(arguments)\n").unwrap();
                let parameter = |param: &Param| {
                    let (by_position, by_name) = (param.kind != ParamKind::KeywordOnly, param.kind != ParamKind::PositionalOnly);
                    let required = param.default.is_none();
                    format!("Parameter {{ name: {:?}, by_position: {by_position}, by_name: {by_name}, is_required: {required} }}, ", param.name)
                };
                let parameters: String = def.params.iter().map(parameter).collect();
                let text = documentation(def).replace('\0', "");
                writeln!(table, "    Function {{ name: {:?}, parameters: &[{parameters}], text: c{text:?}, call: call{number} }},", def.name).unwrap();
                writeln!(calls, "unsafe extern \"C\" fn call{number}(_: *mut c_void, given: *const *mut c_void, count: isize, names: *mut c_void) -> *mut c_void {{\n    run({number}, &FUNCTIONS[{count} - 1], given, count, names)\n}}").unwrap();
            }
            Err(reason) => notes.push((pos, format!("Python cannot call '{}': {reason}", def.name))),
        }
    }
    if count == 0 {
        let reason = notes.first().map_or("the file has no functions".to_string(), |(_, note)| note.clone());
        return err(notes.first().map_or(Pos { line: 1, col: 1 }, |(pos, _)| *pos), format!("there is nothing that Python could call: {reason}"));
    }
    let helpers = ["take_int", "take_float", "take_bool", "take_str", "take_bytes", "take_none", "slot", "kind", "items", "length", "item", "give", "wrong"];
    let helpers: Vec<String> = helpers.iter().map(|helper| format!("{helper} as _x_{helper}")).collect();
    // Because of the `try`, errors are passed on instead of ending the program. The
    // call makes the compiler keep the function.
    let program = format!(
        "import {name}\nfrom _python import {}\n\n\n{}{wrappers}def {ENTRY}(number, arguments):\n{cases}    return 0\n\n\ntry:\n    {ENTRY}(0, 0)\nexcept ValueError:\n    pass\n",
        helpers.join(", "),
        converters.text
    );
    let library = format!(
        "use runtime::python::{{load, run, Function, Parameter}};\nuse std::ffi::c_void;\n\nstatic FUNCTIONS: &[Function] = &[\n{table}];\n\n{calls}\n#[no_mangle]\npub unsafe extern \"C\" fn PyInit_{name}() -> *mut c_void {{\n    load({name:?}, FUNCTIONS)\n}}\n"
    );
    Ok(Exports { program, library, notes, count })
}
