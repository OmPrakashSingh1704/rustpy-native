use rustpy_native::driver::{self, BuildError, TempDir};
use rustpy_native::error::CompileError;
use rustpy_native::modules::Sources;
use rustpy_native::{codegen, lexer, parser};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "\
Usage:
    rustpy build FILE.py [-o OUTPUT]             compile to a native executable
    rustpy run [--check] FILE.py [ARGUMENT...]   compile and run; --check verifies
                                                 reference counting
    rustpy emit tokens|ast|ir|clif|asm FILE.py   print an intermediate stage

With --big-ints after 'build', 'run' or 'emit', no arithmetic with integers can
overflow. The program is slower. Without it, integers have 64 bits unless they
can be expected to grow, as in a factorial; an overflow is then an error.";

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
    // Options of the program come after its name.
    let options = args.iter().skip(1).take_while(|arg| arg.starts_with("--")).count();
    let big_ints = args.iter().skip(1).take(options).position(|arg| *arg == "--big-ints").map(|at| args.remove(at + 1)).is_some();
    match args[..] {
        ["build", file] => {
            let output = Path::new(file).with_extension(std::env::consts::EXE_EXTENSION);
            if output == Path::new(file) {
                return Err("the output would overwrite the source; choose a name with -o".into());
            }
            build(file, &output, false, big_ints)?;
            Ok(ExitCode::SUCCESS)
        }
        ["build", file, "-o", output] | ["build", "-o", output, file] => {
            build(file, Path::new(output), false, big_ints)?;
            Ok(ExitCode::SUCCESS)
        }
        ["run", ref rest @ ..] if !rest.is_empty() && rest != ["--check"] => {
            let check = rest[0] == "--check";
            let (file, arguments) = rest[check as usize..].split_first().expect("checked");
            let dir = TempDir::new().map_err(|e| e.to_string())?;
            let program: PathBuf = dir.0.join("program").with_extension(std::env::consts::EXE_EXTENSION);
            build(file, &program, check, big_ints)?;
            let status = Command::new(&program).args(arguments).status().map_err(|e| format!("cannot run the program: {e}"))?;
            Ok(ExitCode::from(status.code().map_or(1, |c| if c == 0 { 0 } else { (c as u8).max(1) })))
        }
        ["emit", stage @ ("tokens" | "ast" | "ir" | "clif" | "asm"), file] => {
            print!("{}", emit(stage, file, big_ints)?);
            Ok(ExitCode::SUCCESS)
        }
        _ => Err(USAGE.into()),
    }
}

fn read(file: &str) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|e| format!("cannot read '{file}': {e}"))
}

fn build(file: &str, output: &Path, check: bool, big_ints: bool) -> Result<(), String> {
    let mut sources = Sources::new(file, &read(file)?);
    sources.big_ints = big_ints;
    let warnings = driver::build_files(&mut sources, output, check).map_err(|e| match e {
        BuildError::Source(e) => sources.render(&e),
        BuildError::Backend(message) => format!("error: {message}"),
    })?;
    for warning in warnings {
        eprintln!("{file}: warning: {warning}");
    }
    Ok(())
}

fn emit(stage: &str, file: &str, big_ints: bool) -> Result<String, String> {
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
    sources.big_ints = big_ints;
    let (module, _) = driver::compile_files(&mut sources).map_err(|e| sources.render(&e))?;
    if stage == "ir" {
        return Ok(module.to_string());
    }
    let (_, listing) = codegen::compile(&module, true).map_err(|e| e.to_string())?;
    Ok(if stage == "clif" { listing.clif } else { listing.asm })
}
