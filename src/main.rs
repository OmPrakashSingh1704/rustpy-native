use natrix_lang::driver::{self, BuildError, TempDir};
use natrix_lang::error::CompileError;
use natrix_lang::modules::Sources;
use natrix_lang::{codegen, lexer, parser};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "\
Usage:
    natrix build FILE.py [-o OUTPUT]             compile to a native executable
    natrix build --module FILE.py [-o OUTPUT]    compile to a module that Python can import
    natrix run [--check] FILE.py [ARGUMENT...]   compile and run; --check verifies
                                                 reference counting
    natrix build|run --traceback ...             show the calls that led to an error, also
                                                 in a program that never catches one
    natrix emit tokens|ast|ir|clif|asm FILE.py   print an intermediate stage";

fn main() -> ExitCode {
    // Syntax trees are walked recursively, so allow for deep ones.
    let worker = std::thread::Builder::new().stack_size(256 << 20).spawn(cli);
    match worker.expect("cannot start the compiler thread").join() {
        Ok(Ok(code)) => code,
        Ok(Err(message)) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
        Err(_) => ExitCode::from(101),
    }
}

fn cli() -> Result<ExitCode, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<&str> = args.iter().map(String::as_str).collect();
    // It comes before the file. What follows is for the program.
    let traceback = matches!(args[..], ["build" | "run", "--traceback", ..]);
    if traceback {
        args.remove(1);
    }
    match args[..] {
        ["build", file] => {
            let output = Path::new(file).with_extension(std::env::consts::EXE_EXTENSION);
            if output == Path::new(file) {
                return Err("the output would overwrite the source; choose a name with -o".into());
            }
            build(file, &output, false, traceback)?;
            Ok(ExitCode::SUCCESS)
        }
        ["build", file, "-o", output] | ["build", "-o", output, file] => {
            build(file, Path::new(output), false, traceback)?;
            Ok(ExitCode::SUCCESS)
        }
        ["build", "--module", ..] if traceback => Err("--traceback is for programs, not for modules".into()),
        ["build", "--module", file] => {
            let ending = if cfg!(windows) { "pyd" } else { "abi3.so" };
            build_module(file, &Path::new(file).with_extension(ending))?;
            Ok(ExitCode::SUCCESS)
        }
        ["build", "--module", file, "-o", output] | ["build", "--module", "-o", output, file] => {
            build_module(file, Path::new(output))?;
            Ok(ExitCode::SUCCESS)
        }
        ["run", ref rest @ ..] if !rest.is_empty() && rest != ["--check"] => {
            let check = rest[0] == "--check";
            let (file, arguments) = rest[check as usize..].split_first().expect("checked");
            let dir = TempDir::new().map_err(|e| e.to_string())?;
            let program: PathBuf = dir.0.join("program").with_extension(std::env::consts::EXE_EXTENSION);
            build(file, &program, check, traceback)?;
            let status = Command::new(&program).args(arguments).status().map_err(|e| format!("cannot run the program: {e}"))?;
            Ok(ExitCode::from(status.code().map_or(1, |c| if c == 0 { 0 } else { (c as u8).max(1) })))
        }
        ["emit", stage @ ("tokens" | "ast" | "ir" | "clif" | "asm"), file] => {
            print!("{}", emit(stage, file)?);
            Ok(ExitCode::SUCCESS)
        }
        _ => Err(USAGE.into()),
    }
}

fn read(file: &str) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|e| format!("cannot read '{file}': {e}"))
}

fn build(file: &str, output: &Path, check: bool, traceback: bool) -> Result<(), String> {
    let mut sources = Sources::new(file, &read(file)?);
    sources.traceback = traceback;
    let warnings = driver::build_files(&mut sources, output, check).map_err(|e| match e {
        BuildError::Source(e) => sources.render(&e),
        BuildError::Backend(message) => format!("error: {message}"),
    })?;
    for warning in warnings {
        eprintln!("{file}: warning: {warning}");
    }
    Ok(())
}

fn build_module(file: &str, output: &Path) -> Result<(), String> {
    let name = Path::new(file).file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let is_name = !name.starts_with(|c: char| c.is_ascii_digit()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !is_name || name.is_empty() {
        return Err(format!("'{name}' is not a name that Python can import; use letters, digits and '_'"));
    }
    if output.file_name().is_some_and(|output| output.to_string_lossy().split('.').next() != Some(&name[..])) {
        return Err(format!("Python only finds the module under its own name; the name of the output must be '{name}'"));
    }
    let mut sources = Sources::from_text(file, "");
    let notes = driver::build_module(Path::new(file), &read(file)?, output, &mut sources).map_err(|e| match e {
        BuildError::Source(e) => sources.render(&e),
        BuildError::Backend(message) => format!("error: {message}"),
    })?;
    for note in notes {
        eprintln!("{file}: note: {note}");
    }
    Ok(())
}

fn emit(stage: &str, file: &str) -> Result<String, String> {
    let source = read(file)?;
    let located = |e: CompileError| e.render(file, &source);
    if stage == "tokens" || stage == "ast" {
        let tokens = lexer::tokenize(&source).map_err(located)?;
        if stage == "tokens" {
            return Ok(tokens.iter().map(|t| format!("{}\n", t.kind)).collect());
        }
        return Ok(format!("{:#?}\n", parser::parse(&tokens).map_err(located)?));
    }
    let mut sources = Sources::new(file, &source);
    let (module, _) = driver::compile_files(&mut sources).map_err(|e| sources.render(&e))?;
    if stage == "ir" {
        return Ok(module.to_string());
    }
    let (_, listing) = codegen::compile(&module, true).map_err(|e| e.to_string())?;
    Ok(if stage == "clif" { listing.clif } else { listing.asm })
}
