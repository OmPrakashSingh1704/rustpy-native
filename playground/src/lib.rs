//! The compiler as WebAssembly, for the demo page in `docs`.
//!
//! There are two parts. This one compiles programs, also to WebAssembly, see
//! [`wasm`]. The other one, in `runtime`, is what they need to run.
//!
//! The page reserves memory with [`reserve`], writes the program there, calls
//! [`compile`], and reads the result, which is JSON, from [`result`]. The
//! executable program is at [`program`].

mod wasm;

use rustpy_native::error::CompileError;
use rustpy_native::modules::Sources;
use rustpy_native::{codegen, driver, lexer, parser};
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
    static PROGRAM: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// The signatures of the functions of the runtime.
    static RUNTIME: RefCell<HashMap<String, (Vec<u8>, Vec<u8>)>> = RefCell::new(HashMap::new());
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

#[no_mangle]
pub extern "C" fn program() -> *const u8 {
    PROGRAM.with_borrow(|program| program.as_ptr())
}

/// Reads the runtime, instead of a program. Returns whether it was understood.
#[no_mangle]
pub extern "C" fn use_runtime() -> bool {
    match INPUT.with_borrow(|module| wasm::exports(module)) {
        Some(exports) => {
            RUNTIME.set(exports);
            true
        }
        None => false,
    }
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

    let program = RUNTIME.with_borrow(|runtime| wasm::compile(&module, runtime));
    let program = program.map_err(|message| format!("{{\"message\":{}}}", json(&message)))?;
    let (size, data, table) = (program.module.len(), program.data, program.table);
    fields.push(("program", format!("{{\"size\":{size},\"data\":{data},\"table\":{table}}}")));
    PROGRAM.set(program.module);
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
