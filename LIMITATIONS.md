# Limitations

What this compiler does not do, or does differently from Python. Unless noted
otherwise, a program that hits a limit is rejected at compile time with an error
that points at the source.

## Not supported yet, in batches

Each batch can be built and tested on its own. They are ordered by how many
programs they unlock, and so that later ones can build on earlier ones.

### Batch 1: Function arguments (done)

- [x] default values: `def f(x, size=10)`
- [x] keyword arguments: `f(1, size=5)`, also for methods and `__init__`
- [x] `*args`, `**kwargs`, and parameters after `*` or before `/`
- [x] unpacking in calls: `f(*point)` for tuples, `print(*items)` for anything
- [x] unpacking lists and dicts in calls: `f(*items)`, `f(**options)`

### Batch 2: Small everyday gaps

- [x] text to numbers: `int("12")`, `float("1.5")`
- [x] `input()`
- [x] builtins: `round`, `any`, `all`, `ord`, `chr`, `reversed`, `tuple`, `divmod`, `pow`
- [x] more string methods: `title`, `isdigit`, `isalpha`, `splitlines`, `zfill` and others
- [x] `x = y = 5`, `a, *b = x`, `del x`, `:=`
- [x] slices with a step (`x[::2]`), slicing and adding tuples
- [x] operators `&`, `|`, `^`, `~`, `<<`, `>>`
- [x] `%` for formatting strings

### Batch 3: Errors

- [x] `raise` and `assert`
- [x] `try`, `except`, `else`, `finally`
- [x] exception classes of your own
- [x] line numbers for errors while sorting objects
- [x] `with`

### Batch 4: Functions as values (done)

- [x] passing and storing functions, methods and classes: `f = obj.method`
- [x] `lambda`, `sort(key=...)`, `map`, `filter`
- [x] nested functions and `nonlocal`
- [x] decorators of functions

### Batch 5: More types (done)

- [x] `None` together with numbers, text and lists, which also allows `d.get(key)`
      without a default
- [x] sets
- [x] tuples with more than 16 items, and comparing tuples of different lengths
- [x] bytes, and binary files
- [x] integers over 64 bits, see [Numbers](#numbers) for when they are used
- [x] complex numbers

### Batch 6: More of classes (done)

- [x] `@property`, `@staticmethod`, `@classmethod`, and other decorators of methods
      and classes
- [x] `__hash__`, so that objects with `__eq__` can be dict keys
- [x] `__iter__`, `__next__`, `__call__` and other special methods
- [x] nested classes, and other statements in a class body
- [x] multiple inheritance
- [x] freeing objects that refer to each other in a circle

### Batch 7: Generators (done)

- [x] `yield` and generator expressions
- [x] `enumerate`, `zip` and `d.items()` as values outside loops
- [x] `async` and `await`

### Batch 8: Modules and files (done)

- [x] `import` of your own files, also packages and `from . import x`
- [x] reading and writing text and binary files
- [x] library modules: `math`, `random`, `sys`, `time` and parts of `os`
- [ ] more library modules, such as `json`, `re`, `datetime`, `collections` and
      `itertools`

### Not planned

These follow from compiling to fast native code: one type per variable, attribute
and list, and types that are worked out at compile time. The sections below
describe how this and everything else behaves today.

## Types

Types are worked out at compile time, which is where most of the speed comes from.

- **A variable keeps one type.** `x = 1` followed by `x = "a"` or `x = 1.5` is an
  error. Start with `0.0` if a variable will hold decimals.
- **A function returns one type** for the same argument types. Returning an `int`
  on one path and a `str` on another is an error. Both sides of `a if c else b` need
  the same type too. In all of these, one of the types can be `None`.
- **Lists, dicts and sets hold one type**, and `None`. `[1, "a"]` and even `[1, 2.0]` are errors.
- **Empty lists and dicts** get their type from later use. If that fails, declare
  it: `xs: list[int] = []` or `d: dict[str, int] = {}`.
- **Where `None` is possible, two values are not**: the integer
  -9223372036854775808, which is an `OverflowError`, and one special NaN.
- **`x += 1` on a variable that can be `None`** is a `TypeError` when it is `None`, as in
  Python. If a value is always `None`, using it is already an error at compile time.
- **Other type annotations are ignored.** `x: int = "a"` compiles, as in Python.
- **`x is None` and `isinstance` can select code.** Where the types of a call decide
  such a check, only the branch that runs is compiled. So `if x is None: x = []`
  works for a parameter `x=None`, but not inside a loop.
- **Functions that one variable or list can hold must return the same type** where
  they are called through it, and must all accept the arguments of the call.

## Numbers

- **Integers have 64 bits unless the compiler sees that they can grow.** It then uses
  slower integers without a limit. It sees this for numbers and constant calculations
  that are too large, such as `2 ** 100`, for `x *= y` and `a, b = b, a + b` in a loop,
  for functions such as `return n * fact(n - 1)`, and for what is calculated from those.
- Where it does not see it, a result that does not fit raises an `OverflowError`, which
  is never silently wrong. Examples are `2 ** k`, `int(text)`, and a long `total += x`.
  With the option `--big-ints` no arithmetic of the program has this limit. Programs that
  mostly calculate with integers then take longer, in one test 1.7 times as long.
- A list, dict or set of 64-bit integers cannot always be used where one of large integers
  is expected. The error at compile time is then "cannot use ... here".
- The arguments of `range` must fit in 64 bits.
- An integer in the program can have at most 4300 digits, unless it is hexadecimal.
- `int ** int` with a negative exponent only works if the exponent is written as a
  number, as in `2 ** -1`. Otherwise the program stops with a `ValueError`.
- `sum` of an empty list of floats is `0.0`, not `0`.
- The last digit of a power of a complex number can differ from Python's, unless the
  exponent is a whole number from -100 to 100. `complex` has no keyword arguments, and
  there is no module `cmath`.
- `[nan] == [nan]` is always false. In Python it is true for the same NaN object.

## Lists, dicts, sets and tuples

- If the items of a tuple have different types, an index must be a number written
  in the program (`t[0]`, not `t[i]`), and the tuple cannot be looped over.
- There is no `frozenset`, so a set cannot contain sets.
- `update`, `union`, `issubset` and the other methods of sets take one argument, whose
  items have the same type as those of the set.
- Sets of text have the same order in every run, unlike in Python.
- `tuple(x)` needs an `x` whose length is known at compile time, such as another
  tuple. `tuple(some_list)` does not work.
- The bounds and the step of a slice of a tuple must be numbers written in the
  program: `t[1:]`, not `t[i:]`.

## Generators

- All values that a generator yields must have the same type.
- The default in `next(it, default)` must be `None` or have the type of the items.
- `x in it` does not work for iterators; write `any(x == y for y in it)`.
- The attribute `value` of a `StopIteration` does not exist. `yield from` gives what a
  generator returns.
- `yield` cannot be used in a `lambda` or a comprehension.
- `iter(function, value)` and the attributes of generators, such as `gi_frame`, are missing.

## Async

- Of `asyncio`, only `run`, `create_task`, `gather` and `sleep` exist, and of a task only
  `done()` and `result()`. There is no `cancel`, no timeout, no `Queue` or `Lock`, and
  nothing that waits for the network.
- It must be imported with `import asyncio`, without another name.
- `async for`, `async with`, asynchronous comprehensions, and `yield` in an async function
  are not supported.
- The coroutines given to one `gather` must return the same type. `return_exceptions`
  is not supported.
- `sleep` has no second argument.
- There is no warning for a coroutine that is never awaited.
- If all tasks wait for each other, `asyncio.run` raises a `RuntimeError` instead of
  waiting for ever.

## Modules

- Modules are found at compile time, next to the main file, and become part of the
  executable. `import` of anything else, such as installed packages, is an error, and
  `try: import x` does not catch it.
- Your own files must be imported at the top level, not in a function or an `if`.
  Library modules can be imported anywhere.
- A module is only a name for what is in it: it cannot be stored, passed or printed.
- What a program does not use of an imported file is not checked, without a warning.
- Attributes of library modules, such as `sys.stdout`, cannot be replaced.
- In an executable, `sys.argv[0]` is the executable. `rustpy run FILE.py a b` passes
  `a` and `b` on.
- Only these parts of the library exist:
  - `math`: everything except `erf`, `erfc`, `gamma`, `lgamma`, `fma`, `frexp`, `ldexp`,
    `nextafter`, `remainder`, `sumprod` and `ulp`. `hypot` takes up to four numbers.
  - `random`: `seed` with an integer, `random`, `randint`, `randrange`, `getrandbits`,
    `choice`, `choices` without `cum_weights`, `shuffle`, `sample` without `counts`,
    `uniform`, `triangular`, `gauss`, `normalvariate` and `expovariate`. A seed gives the
    same numbers as in CPython.
  - `sys`: `argv`, `exit`, `stdin`, `stdout`, `stderr`, `platform`, `maxsize`, `byteorder`,
    `version`, `version_info` with three numbers, `getrecursionlimit` and
    `setrecursionlimit`, which has no effect.
  - `time`: `time`, `perf_counter`, `monotonic`, each also with `_ns`, and `sleep`.
  - `os`: `listdir`, `mkdir`, `makedirs`, `remove`, `unlink`, `rmdir`, `rename`, `replace`,
    `getcwd`, `getenv` with a default, and constants such as `sep`; in `os.path`:
    `exists`, `isfile`, `isdir`, `getsize`, `join`, `split`, `basename`, `dirname`,
    `splitext`, `splitdrive` and `isabs`.
  - `typing`: names from it can be used in annotations.

## Files

- Text files are in UTF-8, which is also the default, unlike in Python on Windows.
  `utf-8-sig` works too; other encodings are a `LookupError`.
- The mode of a binary file must be written in the call: `open(path, "rb")`.
- `for line in f` works in loops and calls such as `list(f)`; `next(f)` does not.
- Exceptions of files have no attributes such as `errno`; the number is in the text.
  Where Python raises `io.UnsupportedOperation`, this is a plain `OSError`.
- `tell` gives a number of bytes. `truncate`, `detach` and `buffer` are missing.
- `print(..., file=f)` needs a file from `open` or `sys`, not an object with `write`.

## Strings

- Missing methods: `casefold`, `expandtabs`, `format`, `format_map`,
  `isidentifier`, `isprintable`, `maketrans` and `translate`. `startswith` and
  `endswith` take only one string.
- A string cannot be unpacked: write `a, b = list(s)`.
- `chr` does not support surrogates (55296 to 57343), which are not characters.
- `isalpha`, `isupper` and similar methods can differ from Python for a few unusual
  characters outside of English, because they use Rust's Unicode tables.
- Mistakes in a `%` format, such as `"%d" % "a"`, are found when the program runs.

## Bytes

- There is no `bytearray` or `memoryview`, and no `%` for formatting bytes.
- `encode` and `decode` know `utf-8`, `ascii` and `latin-1`; anything else is a `LookupError`.
- `b.join(items)` does not accept items that can be `None`.

## Assignment

- `*rest` on the left of `=` gets a list, so its values must have the same type.
- `del` works on variables and on items of lists and dicts, not on attributes or
  slices. A deleted variable keeps its type.

## Arguments

- `*args` gets at most 16 arguments. If they have different types, the function
  cannot loop over them, except with `print(*args)`.
- All values in `**kwargs` must have the same type.
- A list cannot be unpacked into `*args`, whose length must be known at compile
  time. Tuples can.
- In a call, only named arguments can follow an unpacked list, nothing can follow
  `**options`, and a list and a dict cannot both be unpacked.
- If an unpacked list or dict has a value for a parameter whose default has another
  type, the program stops with a `TypeError`. A dict written in the call, as in
  `f(**{"a": 1, "b": "x"})`, has no such limit.
- A default such as `[]` may need its type: `def f(x, seen: list[int] = [])`.

## Functions as values

- `range`, `enumerate`, `zip`, `reversed`, `map`, `filter`, `isinstance` and `super`
  can only be called, not passed on or stored.
- The only attribute of a function is `__name__`.
- `obj.method == obj.method` is false, because each one is a new value. In Python it
  is true.
- A list or dict can only be unpacked into a nested or decorated function if the
  defaults of the parameters that are left are constants.
- `del` cannot delete a variable of the function around this one.
- A function that keeps wrapping itself, as in `f = wrap(f)` in a loop, is compiled
  a few times and then shared, so these versions must agree on their types.

## Classes

- An attribute has one type for a class and all its subclasses, so a `Tree` cannot
  hold numbers in one tree and text in another.
- Attributes must be assigned through `self` in a method, or in the class body.
  `obj.x = 1` from outside works only if `x` exists that way.
- An object has at most 64 attributes.
- `__eq__` and the other comparisons are not called to compare with `None`.
- Sorting may call `__lt__` in a different order than Python. The result is the
  same unless `__lt__` contradicts itself or has side effects.
- Using an attribute that only exists in a class whose objects are never created is
  an error, even if that code would never run.
- Classes can be defined at the top level or directly in another class, not in a
  function. Metaclasses and options such as `class A(B, x=1)` are not supported.
- These special methods are missing, among others: `__new__`, `__del__`,
  `__setattr__`, `__index__` and `__bytes__`. `NotImplemented` does not exist.
- What `__iter__` returns needs a `__next__`, or must be an iterator, such as
  `iter(some_list)`. `tuple(x)` does not work for objects.
- Slices such as `x[1:2]` do not reach `__getitem__`.
- `__ne__` is not used in chains such as `a != b != c`, nor for objects in lists.
- Properties have no deleter, and cannot be a target in `a.x, b = 1, 2` or in a loop.
- `@property`, `@staticmethod` and `@classmethod` must come before other decorators.
- With several base classes, `super()` can lead to different classes. A call that one of
  them does not accept is a `TypeError` when the program runs, not an error at compile time.
- `hash` of a string is always the same, unlike in Python.
- `type(x)` works for objects of classes. For anything else, only `type(x).__name__` does.

## Memory

Memory is managed with reference counts. Objects that refer to each other in a circle
are freed too, but later: a search for them runs whenever there are many more objects
than after the last one. It costs a little time in programs with classes whose
objects can form circles. There is no `__del__` and no `gc` module.
A circle that leads through a generator or iterator is never freed.

## Errors and checks

- An error that nothing catches stops the program with one line, such as
  `line 3: KeyError: 'x'`, instead of a traceback. For an exception that was raised
  again, it is the line where it was raised first.
- Running out of memory always stops the program, and cannot be caught.
- Exceptions have no attributes such as `args` or `__cause__`. `str(e)` and
  `repr(e)` work, but show the arguments as they were when the exception was
  created. After `raise ... from`, only a name or `None` is allowed, and it has no
  effect.
- `except` needs the names of classes, not a variable that holds them. `except*` is
  not supported.
- `raise` without an exception only works directly in an `except` block, not in a
  function called from there.
- An `OSError` has at most one argument. A list cannot be unpacked into the arguments
  of an exception.
- The first argument of `__exit__` is not the class itself. It can be compared with
  `None`, printed, and has a `__name__`; use `isinstance` with the second argument to
  find out more. The third is always `None`.
- In programs that contain `try`, `with` or generators, code runs slightly slower, because it
  has to check for errors after calls.
- A function or method that is never called gets a warning and is not checked, so
  mistakes in it go unnoticed.
- A function may call one that is defined later in the file, even where Python
  would fail because it has not reached that definition yet.

## Tools

Compiling needs `rustc`, which links the program. The finished executables need
neither Rust nor Python.
