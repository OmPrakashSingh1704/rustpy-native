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

### Batch 5: More types

- [ ] `None` together with numbers, text and lists, which also allows `d.get(key)`
      without a default
- [ ] sets
- [ ] tuples with more than 16 items, and comparing tuples of different lengths
- [ ] bytes
- [ ] integers over 64 bits
- [ ] complex numbers

### Batch 6: More of classes

- [ ] `@property`, `@staticmethod`, `@classmethod`, and other decorators of methods
      and classes
- [ ] `__hash__`, so that objects with `__eq__` can be dict keys
- [ ] `__iter__`, `__next__`, `__call__` and other special methods
- [ ] nested classes, and other statements in a class body
- [ ] multiple inheritance
- [ ] freeing objects that refer to each other in a circle

### Batch 7: Generators

- [ ] `yield` and generator expressions
- [ ] `enumerate`, `zip` and `d.items()` as values outside loops
- [ ] `async` and `await`

### Batch 8: Modules and files

- [ ] `import` of your own files
- [ ] reading and writing files (`with` comes from batch 3)
- [ ] common library modules, starting with `math`, `random`, `sys` and `time`

### Not planned

These follow from compiling to fast native code: one type per variable, attribute
and list, and types that are worked out at compile time. The sections below
describe how this and everything else behaves today.

## Types

Types are worked out at compile time, which is where most of the speed comes from.

- **A variable keeps one type.** `x = 1` followed by `x = "a"` or `x = 1.5` is an
  error. Start with `0.0` if a variable will hold decimals.
- **A function returns one type** for the same argument types. Returning an `int`
  on one path and a `str`, or nothing, on another is an error. Both sides of
  `a if c else b` need the same type too.
- **Lists and dicts hold one type.** `[1, "a"]` and even `[1, 2.0]` are errors.
- **Empty lists and dicts** get their type from later use. If that fails, declare
  it: `xs: list[int] = []` or `d: dict[str, int] = {}`.
- **`None` can only stand in for an object of a class or a function.** A variable or list cannot
  hold both `None` and numbers, text or lists.
- **Other type annotations are ignored.** `x: int = "a"` compiles, as in Python.
- **`x is None` and `isinstance` can select code.** Where the types of a call decide
  such a check, only the branch that runs is compiled. So `if x is None: x = []`
  works for a parameter `x=None`, but not inside a loop.
- **Functions that one variable or list can hold must return the same type** where
  they are called through it, and must all accept the arguments of the call.

## Numbers

- Integers have 64 bits. A result that does not fit stops the program with an
  `OverflowError`; it is never silently wrong.
- `int ** int` with a negative exponent only works if the exponent is written as a
  number, as in `2 ** -1`. Otherwise the program stops with a `ValueError`.
- `sum` of an empty list of floats is `0.0`, not `0`.
- `int("...")`, `<<` and `pow` with three arguments are limited to 64 bits as well.
- `[nan] == [nan]` is always false. In Python it is true for the same NaN object.

## Lists, dicts and tuples

- A tuple has at most 16 items.
- If the items of a tuple have different types, an index must be a number written
  in the program (`t[0]`, not `t[i]`), and the tuple cannot be looped over.
- Tuples of different lengths or item types cannot be compared.
- `d.get(key)` needs a default, unless the values are objects or functions.
- `enumerate`, `zip`, `reversed`, `map`, `filter` and a dict's `keys()`, `values()` and `items()` only
  work in loops or inside calls such as `list(...)`.
- `tuple(x)` needs an `x` whose length is known at compile time, such as another
  tuple. `tuple(some_list)` does not work.
- The bounds and the step of a slice of a tuple must be numbers written in the
  program: `t[1:]`, not `t[i:]`.

## Strings

- Missing methods: `casefold`, `encode`, `expandtabs`, `format`, `format_map`,
  `isidentifier`, `isprintable`, `maketrans` and `translate`. `startswith` and
  `endswith` take only one string.
- A string cannot be unpacked: write `a, b = list(s)`.
- `chr` does not support surrogates (55296 to 57343), which are not characters.
- `isalpha`, `isupper` and similar methods can differ from Python for a few unusual
  characters outside of English, because they use Rust's Unicode tables.
- Mistakes in a `%` format, such as `"%d" % "a"`, are found when the program runs.

## Assignment

- `*rest` on the left of `=` gets a list, so its values must have the same type.
- `del` works on variables and on items of lists and dicts, not on attributes or
  slices. A deleted variable keeps its type.
- `x = y = 1` does not work directly in a class body.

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
- Methods and classes cannot have decorators.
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
- Objects of a class that defines `__eq__` cannot be dict keys.
- `__eq__` and the other comparisons are not called to compare with `None`.
- Sorting may call `__lt__` in a different order than Python. The result is the
  same unless `__lt__` contradicts itself or has side effects.
- Using an attribute that only exists in a class whose objects are never created is
  an error, even if that code would never run.

## Memory

Memory is managed with reference counts, without a cycle collector. **Objects that
refer to each other in a circle are never freed**, such as a parent and child that
know each other, an object that stores one of its own methods (`self.run = self.go`),
or a lambda that uses the variable it is stored in. Such programs still work, but use more and more memory if they
keep creating circles. Setting one of the references to `None` avoids it.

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
- `type(x)` is only supported in `type(x).__name__`.
- In programs that contain `try` or `with`, code runs slightly slower, because it
  has to check for errors after calls.
- A function or method that is never called gets a warning and is not checked, so
  mistakes in it go unnoticed.
- A function may call one that is defined later in the file, even where Python
  would fail because it has not reached that definition yet.

## Tools

Compiling needs `rustc`, which links the program. The finished executables need
neither Rust nor Python.
