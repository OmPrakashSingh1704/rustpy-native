# rustpy-native

An ahead-of-time compiler, written in Rust, from a subset of Python to native
executables. The executables need neither Python nor Rust to run.

```
source -> lexer -> parser -> modules -> semantic -> ir -> codegen (Cranelift) -> driver (link with runtime) -> .exe
```

## Setup

Install Rust from <https://rustup.rs>. On Windows, either install the Visual
Studio C++ Build Tools, or use the toolchain that brings its own linker:

```
rustup default stable-x86_64-pc-windows-gnu
```

`rustc` is also needed when *using* the compiler: it builds the small runtime
library (`src/runtime`) and links it with the generated object file. The
library is compiled once, on the first build, and kept in `rustpy-runtime` next to
the compiler's executable.

## Usage

```
cargo run -- build examples/sum.py        # writes examples/sum.exe
cargo run -- run examples/sum.py          # more arguments go to the program
cargo run -- emit tokens examples/sum.py  # or: ast, ir, clif
cargo test
```

Integers have 64 bits, except where the compiler sees that they can get larger. With
`--big-ints` after `build`, `run` or `emit`, none has a limit, but arithmetic is slower.

## What works

- `int`, `float`, `complex`, `bool`, `str`, `bytes`, `None`; all arithmetic, bitwise,
  comparison (also chained) and boolean operators; `a if c else b`
- lists, including nested ones: indexing, slices (also `x[::2]`), `del`, `in`,
  `+`, `*`, `+=`, `==`, and the methods `append`, `clear`, `copy`, `count`, `extend`, `index`,
  `insert`, `pop`, `remove`, `reverse`, `sort`
- dicts, in insertion order: indexing, `del`, `in`, `==`, and the methods `clear`,
  `copy`, `get`, `items`, `keys`, `pop`, `setdefault`, `update`, `values`
- sets: `add`, `remove`, `discard`, `pop`, `update` and the other methods, `| & - ^`,
  `<=`, `in`, comprehensions; sets of numbers are printed in the same order as in Python
- `None` in place of any value: `d.get(key)`, `[1, None, 3]`, functions that sometimes
  return nothing
- strings: indexing, slices, `in`, `+`, `*`, `%`, and most methods, such as `split`,
  `join`, `replace`, `find`, `strip`, `title`, `isdigit`, `splitlines` and `zfill`
- tuples: indexing, slices, `+`, comparing, unpacking (`a, b = b, a`, also nested and
  in loops), and as dict keys
- `x = y = 5`, `first, *rest = x`, `del x`, `:=`
- f-strings with formats (`f"{x:>8.2f}"`), `!r`, `!s` and `=`; `format`, `repr`
- list, dict and set comprehensions
- generators: `yield`, `yield from`, `send`, `throw`, `close`, generator expressions, `iter`
  and `next`; `enumerate`, `zip`, `map`, `filter`, `reversed` and the views of a dict also
  as values
- `async def`, `await`, and `asyncio` with `run`, `create_task`, `gather` and `sleep`
- `if`/`elif`/`else`, `while`, `for` over ranges, lists, tuples, strings, dicts,
  `enumerate`, `zip` and `reversed`, `break`, `continue`, loop `else`
- functions, also nested ones, with recursion, `global` and `nonlocal`; `lambda`;
  decorators of functions, with and without arguments
- functions, methods, classes and builtins as values: `f = obj.method`,
  `table = {"+": add}`, `sort(key=len)`, `max(d, key=d.get)`, `map`, `filter`
- default values, keyword arguments, `*args`, `**kwargs`, `f(*items)`, `f(**options)`
- classes: attributes, methods, class variables, inheritance also from several classes,
  overriding, `super()`, `isinstance`, `issubclass`, `type(x)`, `is`;
  `@property`, `@staticmethod`, `@classmethod` and other
  decorators of methods and classes; nested classes and other code in a class body
- exceptions: `try` with `except`, `else` and `finally`, `raise`, `assert`, `with`,
  the builtin exception classes and subclasses of them; every runtime error except
  running out of memory can be caught
- special methods: `__init__`, `__str__`, `__repr__`, `__eq__`, `__lt__` and the
  other comparisons, `__hash__`, `__len__`, `__bool__`, `__contains__`,
  `__getitem__`, `__setitem__`, `__delitem__`, `__getattr__`, `__iter__`, `__next__`,
  `__reversed__`, `__call__`, `__enter__`, `__exit__`, `__format__`, `__int__`,
  `__float__`, `__abs__`, `__round__`, `__divmod__`, `__neg__`, `__pos__`,
  `__invert__`, and `+ - * / // % ** @ & | ^ << >>` with their reflected and
  in-place forms
- modules: `import` of your own files and packages, and parts of `math`, `random`,
  `sys`, `time`, `os` and `os.path`
- text and binary files: `open`, `with`, `for line in f`, `read`, `readline`, `write`, `seek` and others
- `print` (with `sep`, `end`, `file`, `flush`), `int`, `float`, `str`, `bool`, `abs`, `len`, `list`,
  `sorted`, `sum`, `min`, `max`, `any`, `all`, `round`, `divmod`, `pow`, `ord`, `chr`,
  `tuple`, `input`, `bytes`, `complex`, `hex`, `oct`, `bin`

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

## Large integers

`src/semantic/growth.rs` looks for operators whose results are likely to grow, such as
`x *= y` in a loop. Their results have the type `Type::Big`, and so has everything
calculated from them. Such a value is a 63-bit number in the machine word itself, or a
pointer to its digits; see `src/runtime/bigint.rs`. Other integers are plain 64-bit numbers.

## Modules

`src/modules.rs` joins a program and the files it imports into one syntax tree, before
types are worked out: global names of a module `shapes` get the ending `¦shapes`, and
its statements go where it is first imported. The rest of the compiler does not know
about modules. The line number in a position also holds the number of the file.

Library modules are Python files in `src/library`, embedded in the compiler. What they
cannot do themselves they get from functions of the runtime in `src/runtime/library.rs`:
a call of `__math_sin(x)` there runs `py_math_sin`. To add one, list it in `NATIVES` in
`src/runtime/mod.rs`. Errors inside a library module are reported at the line of the
program that called it.

## Generators

A generator function becomes two: one that makes the generator object, and one that runs
the body from one `yield` to the next. What the body still needs after a `yield` is
kept in the object, see `src/ir/suspend.rs`. Loops over `enumerate(x)` and similar
calls, and calls such as `sum(x for x in y)`, need no object. Coroutines are generators
too, which the event loop in `src/runtime/rt.rs` runs.

## Limitations

Only part of Python is supported, and some things work differently: a variable
keeps one type, and integers have 64 bits in most places. [LIMITATIONS.md](LIMITATIONS.md) has the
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
know each other, keep each other's counts up. The compiler knows from the types of
the attributes which classes can be part of a circle, and tracks their objects. When
there are many more of them than after the last search, the runtime looks for those
that only other tracked objects refer to, and frees them; see `collect_circles` in
`src/runtime/rt.rs`. Programs without such classes do not pay for this.

## Errors

In a program with a `try`, `with` or generator, compiled code checks for a pending exception
after everything that can fail, and releases what it was using on the way to the
handler; see `src/ir/unwind.rs`. Other programs contain no such checks: their first
error ends them.

## Tests

`tests/programs/*.py` are compiled and run; the `.out` files hold what CPython
prints for them. To add a program, create both files and list the name in
`tests/compiler.rs`.
