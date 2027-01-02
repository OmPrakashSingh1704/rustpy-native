//! What the compiler has to know about the formats of `struct`, and about the texts of
//! `Decimal`.
//!
//! `unpack(">Hd", data)` returns an integer and a float. To know that, the compiler
//! looks at formats that are constants, and adds an argument: a function that makes
//! a tuple with these types. The library checks the sizes when the program runs.
//!
//! If the format is written out in the call of `pack` or `unpack` itself, [`replace`] goes
//! further: it writes a function that puts each value at its place, or reads it there.

use crate::error::Pos;
use crate::parser::ast::*;

/// The functions that get it.
const READING: &[&str] = &["unpack¦struct", "unpack_from¦struct", "iter_unpack¦struct", "Struct¦struct"];

/// With more items, all of them get one type.
const MOST_ITEMS: usize = 40;

/// The method of `_Reader` for a letter, if it stands for a value.
fn method(letter: char) -> Option<&'static str> {
    Some(match letter {
        'b' | 'B' | 'h' | 'H' | 'i' | 'I' | 'l' | 'L' | 'q' | 'Q' | 'n' | 'N' | 'P' => "int",
        'e' | 'f' | 'd' => "float",
        '?' => "truth",
        'c' | 's' | 'p' => "data",
        _ => return None,
    })
}

/// The methods for all values of a format.
fn methods(format: &str) -> Vec<&'static str> {
    let mut found = Vec::new();
    let mut count = None;
    for letter in format.chars() {
        if let Some(digit) = letter.to_digit(10) {
            count = Some(count.unwrap_or(0usize).saturating_mul(10).saturating_add(digit as usize));
            continue;
        }
        let times = count.take().unwrap_or(1);
        if let Some(method) = method(letter) {
            let times = if matches!(letter, 's' | 'p') { 1 } else { times.min(MOST_ITEMS + 1) };
            found.extend(std::iter::repeat_n(method, times));
        }
        if found.len() > MOST_ITEMS {
            break;
        }
    }
    found
}

/// A value in a format: its letter, place and size.
struct Item(char, usize, usize);

/// The values of a format, what the natives get besides (see `runtime/mod.rs`), and the
/// size of everything. `None` if the library has to report something about it, or if it is long.
/// This must do the same as `_Layout` in `struct.py`.
fn layout(format: &str) -> Option<(Vec<Item>, usize, usize)> {
    let order = format.chars().next().filter(|first| "<>=!@".contains(*first));
    let is_native = matches!(order, None | Some('@'));
    let (mut items, mut size, mut count) = (Vec::new(), 0usize, None);
    for letter in format.chars().skip(order.is_some() as usize) {
        if let Some(digit) = letter.to_digit(10) {
            count = Some(count.unwrap_or(0) * 10 + digit as usize).filter(|count| *count < 10_000)?.into();
            continue;
        }
        if letter.is_ascii_whitespace() && count.is_none() {
            continue;
        }
        let each = match letter {
            'x' | 'c' | 'b' | 'B' | '?' | 's' | 'p' => 1,
            'h' | 'H' | 'e' => 2,
            'i' | 'I' | 'f' => 4,
            'l' | 'L' if !is_native || cfg!(windows) => 4,
            'l' | 'L' | 'q' | 'Q' | 'd' => 8,
            'n' | 'N' | 'P' if is_native => 8,
            _ => return None,
        };
        if is_native {
            size = size.next_multiple_of(each);
        }
        let count = count.take().unwrap_or(1);
        match letter {
            'x' => size += count,
            's' | 'p' => {
                items.push(Item(letter, size, count));
                size += count;
            }
            _ => {
                for _ in 0..count {
                    items.push(Item(letter, size, each));
                    size += each;
                    if items.len() > MOST_ITEMS {
                        return None;
                    }
                }
            }
        }
    }
    let fits = count.is_none() && items.len() <= MOST_ITEMS;
    let flags = (matches!(order, Some('>' | '!')) as usize) << 16 | (is_native as usize) << 17;
    fits.then_some((items, flags, size))
}

/// The ending of the parameters of functions that [`replace`] writes. They are part of
/// the library, so tracebacks do not show them.
pub const WRITTEN: &str = "@struct";

/// What a call of `pack` or `unpack` with a format that is written out becomes: a call of a
/// function that reads or writes each value at its place. All names are resolved already.
pub fn replace(function: &str, args: &[Expr], keywords: &[(String, Expr)], pos: Pos) -> Option<ExprKind> {
    let is_pack = function == "pack¦struct";
    if !is_pack && function != "unpack¦struct" || args.iter().any(|arg| matches!(arg.kind, ExprKind::Starred(_))) {
        return None;
    }
    if keywords.iter().any(|(name, _)| is_pack || name != "make") {
        return None;
    }
    let (format, values) = args.split_first()?;
    // A variable could still change.
    let (ExprKind::Str(text) | ExprKind::Bytes(text)) = &format.kind else { return None };
    let (items, flags, size) = layout(text)?;
    if values.len() != if is_pack { items.len() } else { 1 } {
        return None;
    }
    let new = |kind| Expr { kind, pos };
    let number = |value: usize| new(ExprKind::Integer(value as i64));
    let name = |name: &str| new(ExprKind::Name(name.into()));
    let call = |function: &str, args| new(ExprKind::Call { function: format!("_{function}¦struct"), args, keywords: Vec::new() });
    let stmt = |kind| Stmt { kind, pos };
    let (out, data) = (format!("out{WRITTEN}"), format!("data{WRITTEN}"));
    // Each part of the program about one value.
    let of_item = |action: &str, target: &str, Item(letter, place, size): &Item, value: Option<Expr>| {
        let mut args = vec![name(target), number(*place)];
        let what = match method(*letter) {
            Some("data") => {
                args.extend([new(ExprKind::Str(letter.to_string())), number(*size)]);
                "data"
            }
            found => {
                args.push(number(*letter as usize | size << 8 | flags));
                match found {
                    Some("int") if !is_pack && *size <= 4 => "small",
                    found => found.unwrap_or("int"),
                }
            }
        };
        args.extend(value);
        call(&format!("{action}_{what}"), args)
    };
    let (params, body, args) = if is_pack {
        let params: Vec<String> = (0..items.len()).map(|i| format!("value{i}{WRITTEN}")).collect();
        let mut body = vec![stmt(StmtKind::Assign { name: out.clone(), annotation: None, value: call("blank", vec![number(size)]) })];
        body.extend(items.iter().zip(&params).map(|(item, value)| stmt(StmtKind::Expr(of_item("put", &out, item, Some(name(value)))))));
        body.push(stmt(StmtKind::Return(Some(name(&out)))));
        (params, body, values.to_vec())
    } else {
        let tuple = items.iter().map(|item| of_item("get", &data, item, None)).collect();
        let body = vec![stmt(StmtKind::Return(Some(new(ExprKind::Tuple(tuple)))))];
        (vec![data.clone()], body, vec![call("sized", vec![values[0].clone(), number(size)])])
    };
    let params = params.into_iter().map(|name| Param { name, kind: ParamKind::PositionalOnly, annotation: None, default: None }).collect();
    let callee = ExprKind::Lambda(Box::new(FunctionDef { name: "<lambda>".into(), params, body, is_async: false, decorators: Vec::new() }));
    Some(ExprKind::CallValue { callee: Box::new(new(callee)), args, keywords: Vec::new() })
}

/// What `Decimal("1.25")` becomes, if the text is a plain number: a call of a function that
/// gets its parts, so that the program does not have to read the text.
pub fn decimal(function: &str, args: &[Expr], keywords: &[(String, Expr)], pos: Pos) -> Option<ExprKind> {
    let ("Decimal¦decimal", [Expr { kind: ExprKind::Str(text), .. }], []) = (function, args, keywords) else { return None };
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
    let all = format!("{whole}{part}");
    // With more digits, it is not worth it.
    if all.is_empty() || all.len() > 15 || !all.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let number = |value: i64| Expr { kind: ExprKind::Integer(value), pos };
    let args = vec![number((digits.len() < text.len()) as i64), number(all.parse().ok()?), number(-(part.len() as i64))];
    Some(ExprKind::Call { function: "_new¦decimal".into(), args, keywords: Vec::new() })
}

/// The letters of a format, if at least these are known.
fn letters(format: &Expr) -> Option<String> {
    let ExprKind::FString(parts) = &format.kind else { return None };
    parts.iter().map(|part| match part {
        FStringPart::Text(text) => Some(text.as_str()),
        // It can only be a count.
        FStringPart::Value { conversion: None, .. } => Some(""),
        FStringPart::Value { .. } => None,
    }).collect()
}

/// Functions whose result is text or bytes.
const PROGRAMS: &[&str] = &["run¦subprocess", "Popen¦subprocess", "check_output¦subprocess"];

/// Tells them which of both, as the type of an argument.
fn choose_output(function: &str, keywords: &mut Vec<(String, Expr)>, pos: Pos) {
    let is_text = keywords.iter().any(|(name, value)| match name.as_str() {
        "text" | "universal_newlines" => matches!(value.kind, ExprKind::Bool(true)),
        "encoding" | "errors" => value.kind != ExprKind::None,
        _ => false,
    });
    // Without files, it does not matter. Text is what most programs use elsewhere.
    let has_files = keywords.iter().any(|(name, _)| matches!(name.as_str(), "stdin" | "stdout" | "stderr"));
    if is_text || function == PROGRAMS[1] && !has_files {
        keywords.insert(0, ("_like".into(), Expr { kind: ExprKind::Str(String::new()), pos }));
    }
}

/// Adds the argument to a call. `find` gives the text of a constant.
pub fn choose(function: &str, args: &[Expr], keywords: &mut Vec<(String, Expr)>, pos: Pos, find: &mut dyn FnMut(&Expr) -> Option<String>) {
    if PROGRAMS.contains(&function) && !keywords.iter().any(|(name, _)| name == "_like") {
        choose_output(function, keywords, pos);
    }
    if !READING.contains(&function) || keywords.iter().any(|(name, _)| name == "make") {
        return;
    }
    let Some(format) = args.first().or_else(|| keywords.iter().find(|(name, _)| name == "format").map(|(_, value)| value)) else { return };
    let text = match &format.kind {
        ExprKind::Bytes(data) => Some(data.clone()),
        _ => find(format),
    };
    let (found, is_exact) = match text {
        Some(text) => (methods(&text), true),
        None => match letters(format) {
            Some(text) => (methods(&text), false),
            None => return,
        },
    };
    let same = found.first().is_some_and(|first| found.iter().all(|method| method == first));
    let make = if is_exact && found.len() <= MOST_ITEMS {
        let name = |name: &str| Expr { kind: ExprKind::Name(name.into()), pos };
        let items = found.iter().enumerate().map(|(i, method)| {
            let args = vec![Expr { kind: ExprKind::Integer(i as i64), pos }];
            Expr { kind: ExprKind::MethodCall { object: Box::new(name("reader")), method: method.to_string(), args, keywords: Vec::new() }, pos }
        });
        let tuple = Expr { kind: ExprKind::Tuple(items.collect()), pos };
        let params = vec![Param { name: "reader".into(), kind: ParamKind::Plain, annotation: None, default: None }];
        let body = vec![Stmt { kind: StmtKind::Return(Some(tuple)), pos }];
        let def = FunctionDef { name: "<lambda>".into(), params, body, is_async: false, decorators: Vec::new() };
        Expr { kind: ExprKind::Lambda(Box::new(def)), pos }
    } else if same && matches!(found[0], "int" | "float") {
        Expr { kind: ExprKind::Name(format!("_{}s¦struct", found[0])), pos }
    } else {
        return;
    };
    keywords.push(("make".into(), make));
}
