# Changes

## Unreleased

The first public version.

- Numbers, including integers without a limit and complex numbers, text, bytes, lists, dicts,
  sets, tuples and `None`
- Variables, results and containers that hold values of different types
- Functions with all kinds of parameters, closures, lambdas and decorators
- Classes with multiple inheritance, properties, descriptors and special methods,
  and attributes with computed names
- `match` with all kinds of patterns
- `hasattr`, `getattr` with a default, `vars`, `dir`, `callable`, `id`, `ascii` and `type(x)` of any value
- Formats that are only known when the program runs, also with `__format__`
- Exceptions, `with`, generators, `async` and `await`
- Imports of your own files, `math`, and parts of `random`, `sys`, `time`, `os`, `io` and `asyncio`
- `deque`, `Counter`, `defaultdict` and `OrderedDict` from `collections`, most of `itertools`, and `datetime`
- `namedtuple` and `typing.NamedTuple`
- `dataclasses`, `enum`, `abc`, and most of `functools`
- Regular expressions with `re`
- `json`, with values whose types only show when the program runs
- Text and binary files
- Tracebacks, notes, exception groups with `except*`, and the option `--traceback`
- `except ImportError` for what does not exist, and imports of your own files in functions and blocks
- `argparse`, `logging`, `struct`, `decimal`, `unittest`, `subprocess`, `traceback`, `warnings`, `pprint`, `queue`,
  `difflib`, `uuid` and `secrets`; `io.StringIO`, `io.BytesIO`, `IntFlag`, `singledispatch`, Base85
- Fixed: `bytes(n)` gave too many bytes for an `n` that is not a constant, and `+` and `*`
  did not work with bytes that can be `None`
- Reference counting, and a search for objects that refer to each other in a circle
- Modules that CPython can import, with `natrix build --module`
- A demo page that compiles and runs programs in a browser, and compares their speed with CPython
