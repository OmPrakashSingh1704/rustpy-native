//! The compiler as WebAssembly, for the demo page in `docs`.
//!
//! The page reserves memory with [`reserve`], writes the program there, calls
//! [`compile`], and reads the result, which is JSON, from [`result`].

use rustpy_native::error::CompileError;
use rustpy_native::modules::Sources;
use rustpy_native::{codegen, driver, lexer, parser};
use std::cell::RefCell;

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Makes room for a program of `len` bytes, and returns where.
#[no_mangle]
pub extern "C" fn reserve(len: usize) -> *mut u8 {
    INPUT.with_borrow_mut(|input| {
        *input = vec![0; len];
        input.as_mut_ptr()
    })
}

/// Compiles the program, and returns the length of the result.
#[no_mangle]
pub extern "C" fn compile(big_ints: bool) -> usize {
    let source = INPUT.with_borrow(|input| String::from_utf8_lossy(input).into_owned());
    let output = stages(&source, big_ints);
    OUTPUT.with_borrow_mut(|out| {
        *out = output;
        out.len()
    })
}

#[no_mangle]
pub extern "C" fn result() -> *const u8 {
    OUTPUT.with_borrow(|out| out.as_ptr())
}

/// Everything there is to show, up to the first stage that fails.
fn stages(source: &str, big_ints: bool) -> String {
    let mut fields = Vec::new();
    if let Err(error) = run_stages(source, big_ints, &mut fields) {
        fields.push(("error", error));
    }
    let fields: Vec<String> = fields.iter().map(|(name, value)| format!("\"{name}\":{value}")).collect();
    format!("{{{}}}", fields.join(","))
}

fn run_stages(source: &str, big_ints: bool, fields: &mut Vec<(&str, String)>) -> Result<(), String> {
    let located = |e: CompileError| {
        format!("{{\"line\":{},\"col\":{},\"message\":{}}}", e.pos.line_in_file(), e.pos.col, json(&e.message))
    };
    let tokens = lexer::tokenize(source).map_err(located)?;
    let text: String = tokens.iter().map(|t| format!("{}\n", t.kind)).collect();
    fields.push(("tokens", json(&text)));
    fields.push(("ast", json(&format!("{:#?}\n", parser::parse(&tokens).map_err(located)?))));

    let mut sources = Sources::from_text("main.py", source);
    sources.big_ints = big_ints;
    let (module, warnings) = driver::compile_files(&mut sources).map_err(located)?;
    let warnings: Vec<String> = warnings.iter().map(|text| json(text)).collect();
    fields.push(("warnings", format!("[{}]", warnings.join(","))));
    fields.push(("ir", json(&module.to_string())));

    let (_, listing) = codegen::compile(&module, true).map_err(|e| format!("{{\"message\":{}}}", json(&e.to_string())))?;
    fields.push(("clif", json(&listing.clif)));
    fields.push(("asm", json(&listing.asm)));
    Ok(())
}

fn json(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
