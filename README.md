# rustpy-native

An ahead-of-time compiler, written in Rust, from a subset of Python to native
executables. The executables need neither Python nor Rust to run.

```
source -> lexer -> parser -> semantic -> ir -> codegen (Cranelift) -> driver (link with runtime) -> .exe
```

## Setup

Install Rust from <https://rustup.rs>. On Windows, either install the Visual
Studio C++ Build Tools, or use the toolchain that brings its own linker:

```
rustup default stable-x86_64-pc-windows-gnu
```

`rustc` is also needed when *using* the compiler: it builds the small runtime
library (`src/runtime/rt.rs`) and links it with the generated object file. The
library is compiled once, on the first build, and kept in `rustpy-runtime` next to
the compiler's executable.

## Usage

```
cargo run -- build examples/sum.py        # writes examples/sum.exe
cargo run -- run examples/sum.py
cargo run -- emit tokens examples/sum.py  # or: ast, ir, clif
cargo test
```

## What works

- `int`, `float`, `bool`, `str`, `None`; all arithmetic, bitwise,
  comparison (also chained) and boolean operators; `a if c else b`
- lists, including nested ones: indexing, slices (also `x[::2]`), `del`, `in`,
  `+`, `*`, `+=`, `==`, and the methods `append`, `clear`, `copy`, `count`, `extend`, `index`,
  `insert`, `pop`, `remove`, `reverse`, `sort`
- dicts, in insertion order: indexing, `del`, `in`, `==`, and the methods `clear`,
  `copy`, `get`, `items`, `keys`, `pop`, `setdefault`, `update`, `values`
- strings: indexing, slices, `in`, `+`, `*`, `%`, and most methods, such as `split`,
  `join`, `replace`, `find`, `strip`, `title`, `isdigit`, `splitlines` and `zfill`
- tuples: indexing, slices, `+`, comparing, unpacking (`a, b = b, a`, also nested and
  in loops), and as dict keys
- `x = y = 5`, `first, *rest = x`, `del x`, `:=`
- f-strings with formats (`f"{x:>8.2f}"`), `!r`, `!s` and `=`; `format`, `repr`
- list and dict comprehensions
- `if`/`elif`/`else`, `while`, `for` over ranges, lists, tuples, strings, dicts,
  `enumerate`, `zip` and `reversed`, `break`, `continue`, loop `else`
- functions, also nested ones, with recursion, `global` and `nonlocal`; `lambda`;
  decorators of functions, with and without arguments
- functions, methods, classes and builtins as values: `f = obj.method`,
  `table = {"+": add}`, `sort(key=len)`, `max(d, key=d.get)`, `map`, `filter`
- default values, keyword arguments, `*args`, `**kwargs`, `f(*items)`, `f(**options)`
- classes: attributes, methods, class variables, single inheritance, overriding,
  `super()`, `isinstance`, `is`, and `None` in place of an object
- exceptions: `try` with `except`, `else` and `finally`, `raise`, `assert`, `with`,
  the builtin exception classes and subclasses of them; every runtime error except
  running out of memory can be caught
- special methods: `__init__`, `__str__`, `__repr__`, `__eq__`, `__lt__` and the
  other comparisons, `__len__`, `__bool__`, `__contains__`, `__getitem__`,
  `__setitem__`, `__neg__`, `__invert__`, `__enter__`, `__exit__`, and
  `+ - * / // % ** & | ^ << >>` with their reflected forms
- `print` (with `sep`, `end`), `int`, `float`, `str`, `bool`, `abs`, `len`, `list`,
  `sorted`, `sum`, `min`, `max`, `any`, `all`, `round`, `divmod`, `pow`, `ord`, `chr`,
  `tuple`, `input`

Functions have no declared types, so each is compiled once for every
combination of argument types it is called with. `add(1, 2)` becomes native
integer addition, and `add("a", "b")` a separate function. Methods work the same
way. Which method a call runs is decided at compile time, unless subclasses
override it; then the class of the object selects it at run time.

The type of a function value says which functions it can be. So `apply(f, x)` is
compiled separately for each `f`, and calls it directly. Only where a variable can
hold several functions does the value select one at run time. Nested functions get
the variables they use as extra arguments; those that can still change are shared
through a cell on the heap. See `src/semantic/scopes.rs` and
`src/semantic/functions.rs`.

## Limitations

Only part of Python is supported, and some things work differently: a variable
keeps one type, and integers have 64 bits. [LIMITATIONS.md](LIMITATIONS.md) has the
full list, with what is missing divided into batches of work.

## Memory management

Strings, lists, tuples, dicts and objects are reference counted: `src/ir/mod.rs` decides
who owns what and `src/runtime/rt.rs` does the counting. A string with a single owner grows in
place, so `s += x` in a loop takes linear time. To verify the counting, run

```
cargo run -- run --check FILE.py
```

which fails if an object is used after it was freed, or is never freed.

Objects that refer to each other in a circle, such as a parent and child that
know each other, are never freed: there is no cycle collector. The program still
works, but `--check` reports a leak. Setting one of the references to `None`
avoids it.

## Errors

In a program with a `try` or `with`, compiled code checks for a pending exception
after everything that can fail, and releases what it was using on the way to the
handler; see `src/ir/unwind.rs`. Other programs contain no such checks: their first
error ends them.

## Tests

`tests/programs/*.py` are compiled and run; the `.out` files hold what CPython
prints for them. To add a program, create both files and list the name in
`tests/compiler.rs`.
