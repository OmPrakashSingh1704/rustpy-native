<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/logo-dark.png">
    <img src="docs/logo-light.png" alt="RustPy" width="320">
  </picture>
</p>

# rustpy-native

[![CI](https://github.com/OmPrakashSingh1704/rustpy-native/actions/workflows/ci.yml/badge.svg)](https://github.com/OmPrakashSingh1704/rustpy-native/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

An ahead-of-time compiler, written in Rust, from a subset of Python to native
executables. The executables need neither Python nor Rust to run.

**[Try the demo](https://omprakashsingh1704.github.io/rustpy-native/)**: type Python, run it, compare its speed with
CPython, and see every stage of the compiler, down to machine code. All of it happens in your browser, where programs can do
everything but use files. For the real thing without installing anything,
[open a Codespace](https://codespaces.new/OmPrakashSingh1704/rustpy-native).

```python
# examples/primes.py
def primes():
    found = []
    n = 2
    while True:
        if all(n % p for p in found):
            found.append(n)
            yield n
        n += 1


def take(count, items):
    for _, item in zip(range(count), items):
        yield item


print(*take(12, primes()))
print(sum(p * p for p in take(100, primes())))
```

```console
$ rustpy build examples/primes.py -o primes
$ ./primes
2 3 5 7 11 13 17 19 23 29 31 37
8384727
```

There are no type annotations to write: types are worked out from how the program
uses its values. A variable, a list or the result of a function can also hold values of
different types, as in `[1, "a", 2.5]`; only such values carry their type along when the
program runs, which makes them slower. What the compiler accepts behaves as in CPython, which the tests
check. What it does not support is an error that points at the source, not a
different result; the few differences are listed in the
[issues labelled "limitation"](https://github.com/OmPrakashSingh1704/rustpy-native/issues?q=is%3Aissue+label%3Alimitation).

> [!NOTE]
> This is a young project. It compiles programs that use plain Python and small parts
> of the standard library. It cannot import installed packages, such as `numpy`, and
> it does not replace CPython. But CPython can import what it compiles, see
> [Modules for CPython](#modules-for-cpython).

## Speed

| Program | CPython 3.13 | rustpy | Faster |
| --- | ---: | ---: | ---: |
| `mandelbrot`: arithmetic with floats | 534 ms | 22 ms | 24x |
| `methods`: calling a method 3 million times | 530 ms | 32 ms | 17x |
| `sorting`: a list of a million numbers | 502 ms | 31 ms | 16x |
| `matmul`: nested lists of floats | 198 ms | 16 ms | 12x |
| `fib`: recursive calls | 278 ms | 25 ms | 11x |
| `sieve`: a list of 2 million flags | 192 ms | 24 ms | 8.1x |
| `dict_count`: a dict with numbers as keys | 429 ms | 73 ms | 5.9x |
| `tree`: a binary tree of objects | 168 ms | 51 ms | 3.3x |
| `word_count`: splitting text, a dict of words | 122 ms | 78 ms | 1.6x |

Best of 7 runs of the whole process, on Windows 11 with an Intel Core i5-1335U. These
are small programs that suit a compiler; measure your own. `python benchmarks/run.py`
repeats the comparison.

## Install

You need [Rust](https://rustup.rs), also to *use* the compiler: `rustc` links the
programs.

```
cargo install --git https://github.com/OmPrakashSingh1704/rustpy-native rustpy-native
```

On Windows, install the Visual Studio C++ Build Tools as well, or use the toolchain
that brings its own linker: `rustup default stable-x86_64-pc-windows-gnu`.

## Use

```
rustpy build FILE.py [-o OUTPUT]         compile to an executable
rustpy build --module FILE.py            compile to a module that CPython can import
rustpy run FILE.py [ARGUMENT...]         compile and run
rustpy emit tokens|ast|ir|clif|asm FILE.py   print a stage of the compiler
```

The first build takes a few seconds longer, because it compiles the runtime library.

Integers have no limit, as in Python. Small ones are kept in a machine word, and a
number that needs more than 63 bits switches to a larger form by itself.

## Modules for CPython

An app that uses FastAPI, Django or any other package runs with CPython. It can import its
slow parts as a compiled module:

```python
# matching.py
def distance(a: str, b: str) -> int:
    ...
```

```console
$ rustpy build --module matching.py
$ python -c "import matching; print(matching.distance('kitten', 'sitting'))"
3
```

This makes `matching.pyd` on Windows and `matching.abi3.so` elsewhere. If it is next to
`matching.py`, Python takes the compiled one. [`examples/web`](examples/web) has an app
with FastAPI.

- Python can call the functions at the top level of the file whose parameters all have
  types: `int`, `float`, `bool`, `str`, `bytes`, `None`, `list[...]`, `dict[...]`, `set[...]`,
  `frozenset[...]`, `tuple[...]`, and combinations such as `int | None`. The compiler lists
  those that it leaves out. Other functions, and results, need no types.
- **Values are copied** on the way in and out. If a function changes a list that it got, the
  caller does not see that; return the list instead.
- Copying takes time. A module pays off if a call calculates for a while, not for tiny
  functions that are called very often.
- Exceptions arrive as those of Python, and Python can catch the classes that the module
  defines. `print` writes to `sys.stdout`.
- Classes, `*args`, `**kwargs`, generators and `async` functions work inside the module, but
  not between it and Python yet.
- Other threads of Python wait during a call.
- One file works with several versions of CPython on the same system; 3.13 and 3.14 are
  tested. Builds without the global interpreter lock are not supported.

## What works

- `int`, `float`, `complex`, `bool`, `str`, `bytes`, `None`; all arithmetic, bitwise,
  comparison (also chained) and boolean operators; `a if c else b`
- lists, including nested ones: indexing, slices (also `x[::2]`), `del`, `in`,
  `+`, `*`, `+=`, `==`, and the methods `append`, `clear`, `copy`, `count`, `extend`, `index`,
  `insert`, `pop`, `remove`, `reverse`, `sort`
- dicts, in insertion order: indexing, `del`, `in`, `==`, and the methods `clear`,
  `copy`, `get`, `items`, `keys`, `pop`, `popitem`, `setdefault`, `update`, `values`
- sets: `add`, `remove`, `discard`, `pop`, `update` and the other methods, `| & - ^`,
  `<=`, `in`, comprehensions; sets of numbers are printed in the same order as in Python;
  `frozenset`, also in sets and as dict keys
- `None` in place of any value: `d.get(key)`, `[1, None, 3]`, functions that sometimes
  return nothing
- strings: indexing, slices, `in`, `+`, `*`, `%`, unpacking (`a, b = s`) and all methods,
  such as `split`, `join`, `replace`, `find`, `strip`, `format` and `translate`
- tuples: indexing, slices, `+`, `*`, `count`, `index`, comparing, unpacking (`a, b = b, a`,
  also nested and in loops), as dict keys, and of any length: `tuple(some_list)`
- `x = y = 5`, `first, *rest = x`, `del x`, `del obj.x`, `x[a:b] = y`, `:=`
- `*` and `**` in calls, lists, dicts, sets and tuples: `f(0, *xs, **d)`, `[*a, *b]`, `{**d, "x": 1}`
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
  `table = {"+": add}`, `sort(key=len)`, `max(d, key=d.get)`, `map`, `filter`;
  attributes of functions, such as `f.__doc__` and `f.calls = 0`
- default values, keyword arguments, `*args`, `**kwargs`, `f(*items)`, `f(**options)`
- classes: attributes, methods, class variables, inheritance also from several classes,
  overriding, `super()`, `isinstance`, `issubclass`, `type(x)`, `is`;
  `@property` with setter and deleter, `@staticmethod`, `@classmethod` and other
  decorators of methods and classes; classes in
  classes and functions; new attributes from outside, as in `obj.x = 1`;
  other code in a class body
- exceptions: `try` with `except`, `else` and `finally`, `raise`, `raise ... from`,
  `assert`, `with`, the builtin exception classes and subclasses of them, tuples of
  classes in variables; `args`, `__cause__`, `__context__`, `errno`, `strerror` and
  `filename` of an `OSError`, `value` of `StopIteration`, `code` of `SystemExit`; every
  runtime error except running out of memory can be caught
- special methods: `__init__`, `__str__`, `__repr__`, `__eq__`, `__lt__` and the
  other comparisons, `__hash__`, `__len__`, `__bool__`, `__contains__`,
  `__getitem__`, `__setitem__`, `__delitem__` (also with slices), `__getattr__`, `__iter__`, `__next__`,
  `__reversed__`, `__call__`, `__enter__`, `__exit__`, `__format__`, `__int__`,
  `__float__`, `__index__`, `__bytes__`, `__abs__`, `__round__`, `__divmod__`, `__neg__`, `__pos__`,
  `__invert__`, and `+ - * / // % ** @ & | ^ << >>` with their reflected and
  in-place forms; they can return `NotImplemented`
- modules: `import` of your own files and packages, and parts of `math`, `cmath`, `random`,
  `sys`, `time`, `os` and `os.path`; `deque`, `Counter`, `defaultdict` and `OrderedDict` from
  `collections`; most of `itertools`; `datetime` with fixed time zones
- `namedtuple` and `typing.NamedTuple` at the top level of a file, with the names of the fields written out
- `dataclasses`: `@dataclass` with its options except `weakref_slot`, `field`, `asdict`, `astuple`, `replace`, `fields`,
  `is_dataclass`, `InitVar` and `KW_ONLY`. Defaults cannot be read from the class, as in `Point.x`,
  or use other fields, and `asdict` does not work for classes that contain themselves
- `enum`: `Enum`, `IntEnum`, `StrEnum`, `Flag`, `auto` and `unique`, also with `str` or `int` as a base
  class; not `Enum("Color", "RED GREEN")` or `__new__`
- `functools`: `reduce`, `partial` and `wraps` of your own functions, `cache`, `lru_cache` and `cached_property`,
  `cmp_to_key` and `total_ordering`. Functions with a cache only take positional arguments
- `abc`: `ABC`, `ABCMeta` and `abstractmethod`
- regular expressions: most of `re`, except for patterns of bytes, `\N{...}`, `Pattern.groupindex`
  and `Match.regs`. If a pattern has several groups, `findall` needs one that is a constant.
  Patterns that keep CPython busy for years end soon
- `json`: `loads`, `load`, `dumps`, `dump` and `JSONDecodeError`, but not `cls`, `object_hook`
  and the other hooks of `loads`. Loaded data can be changed, but only hold what JSON can have:
  no tuples, sets or objects, and only strings as keys
- text and binary files: `open`, `with`, `for line in f`, `next(f)`, `read`, `readline`, `write`, `seek`,
  `truncate`, `buffer`, `detach` and others; `io.UnsupportedOperation`; the encodings UTF-8, UTF-16, UTF-32,
  ASCII, and those with one byte for a character such as `latin-1` and `cp1252`
- `print` (with `sep`, `end`, `file`, `flush`), `int`, `float`, `str`, `bool`, `abs`, `len`, `list`,
  `sorted`, `sum`, `min`, `max`, `any`, `all`, `round`, `divmod`, `pow`, `ord`, `chr`,
  `tuple`, `input`, `bytes`, `complex`, `hex`, `oct`, `bin`

## Documentation

- [How the compiler works](docs/ARCHITECTURE.md)
- [What is missing or different](https://github.com/OmPrakashSingh1704/rustpy-native/issues?q=is%3Aissue+label%3Alimitation), by topic
- [How to contribute](CONTRIBUTING.md)
- [Changes](CHANGELOG.md)

## License

Licensed under either of the [Apache License 2.0](LICENSE-APACHE) or the
[MIT license](LICENSE-MIT), at your option. Some algorithms follow those of CPython;
see the [third-party notices](THIRD-PARTY-NOTICES.md).

Unless you say otherwise, any contribution you submit for inclusion in this project,
as defined in the Apache-2.0 license, is licensed as above, without additional terms.
