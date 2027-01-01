# Contributing

Reports of programs that behave differently from CPython are as welcome as code. For
something larger, open an issue first, so that nobody does the work twice. The
[issues labelled "limitation"](https://github.com/natrix-lang/natrix-lang/issues?q=is%3Aissue+label%3Alimitation) list what is missing.

## Reporting a problem

Reduce the program to a few lines, and give what CPython prints, what `natrix` prints, and
your system. The most serious problems are wrong results without an error, and crashes.

Report security problems privately, as [SECURITY.md](SECURITY.md) says. Everyone who takes part
follows the [code of conduct](CODE_OF_CONDUCT.md).

## Working on the compiler

```
cargo build
cargo run -- run examples/shapes.py
cargo test                  # several minutes: most tests build and run an executable
cargo test --test compiler generators    # one of them
```

[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) says what is where. `cargo run -- emit ir FILE.py`
is the quickest way to see what a change does.

If you change the runtime or the IR, run `python playground/build.py` too, which tests the demo page.

## Tests

`tests/programs/*.py` are compiled and run, with and without `--check`. The `.out` files hold
what CPython prints for them, so they are part of the source. To add a program:

1. Write `tests/programs/NAME.py`.
2. Let CPython 3.13 write the expected output:
   `python tests/programs/NAME.py > tests/programs/NAME.out`
3. Add `NAME` to the list `programs!` in `tests/compiler.rs`.

The files come from CPython on Windows. `python tests/compare.py` compares with the CPython
of your own system, whose math library may round differently.

Never edit an `.out` file to match what the compiler prints. Compile-time errors and
messages that stop a program are tested in `tests/compiler.rs` itself.

## What a change should keep

- **Never a silently wrong result.** If something cannot work as in CPython, reject it at
  compile time, or raise an error when the program runs.
- **No leaks.** `natrix run --check FILE.py` fails if an object is used after it was freed, or
  is never freed.
- **No cost for programs that do not use a feature.** `python benchmarks/run.py` compares with
  CPython.
- **Faster than CPython and RustPython.** `python tests/performance.py` measures every kind of feature
  with all three, and fails if natrix is not the fastest. For a new feature, add a function to
  `tests/speed/features.py`.
- The runtime uses only Rust's standard library.
