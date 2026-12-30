//! End-to-end tests: compile to an executable, run it, check what it prints.
//!
//! The `.out` files next to `tests/programs/*.py` were written by CPython.

use rustpy_native::driver::{build, compile_to_ir, TempDir};
use std::io::Write;
use std::process::{Command, Stdio};

/// Compiles and runs a program; returns stdout, stderr and the exit code.
/// `check` makes the program fail on reference counting mistakes.
fn run(source: &str, check: bool) -> (String, String, i32) {
    run_with(source, "", check)
}

fn run_with(source: &str, input: &str, check: bool) -> (String, String, i32) {
    let dir = TempDir::new().unwrap();
    let program = dir.0.join("program").with_extension(std::env::consts::EXE_EXTENSION);
    build(source, &program, check).unwrap();
    let mut child = Command::new(&program);
    let mut child = child.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    // Small enough for the pipe. A program that stops early need not read it.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let output = child.wait_with_output().unwrap();
    (
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap().trim_end().to_string(),
        output.status.code().unwrap_or(-1),
    )
}

macro_rules! programs {
    ($($name:ident),*) => {$(
        #[test]
        fn $name() {
            let source = include_str!(concat!("programs/", stringify!($name), ".py"));
            let expected = include_str!(concat!("programs/", stringify!($name), ".out")).replace("\r\n", "\n");
            for check in [true, false] {
                let (stdout, stderr, code) = run(source, check);
                assert_eq!((stdout, stderr.as_str(), code), (expected.clone(), "", 0), "check: {check}");
            }
        }
    )*};
}
programs!(arithmetic, logic, control_flow, functions, strings, ownership, lists, methods, comprehensions, dicts, tuples, fstrings, classes, inheritance, linked, arguments, unpacking, mixed, conversions, text, assignment, bits, primes, exceptions, custom_exceptions, failure_points, closures, higher_order, decorators, function_exceptions, failing_functions);

/// Each program prints "start" and must then fail with the given message.
macro_rules! runtime_errors {
    ($($name:ident: $source:expr => $message:expr;)*) => {$(
        #[test]
        fn $name() {
            let (stdout, stderr, code) = run(&format!("print('start')\n{}\n", $source), true);
            assert_eq!((stdout.as_str(), stderr.as_str(), code), ("start\n", $message, 1));
        }
    )*};
}
runtime_errors! {
    unpack_list_too_short: "def f(a, b): return a\nx = [1]\nf(*x)"
        => "line 4: TypeError: f() missing 1 required positional argument: 'b'";
    unpack_list_too_long: "def f(a, b=1): return a\nx = [1, 2, 3]\nf(*x)"
        => "line 4: TypeError: f() takes from 1 to 2 positional arguments but 3 were given";
    unpack_unknown_name: "def f(a, b=1): return a\nd = {'a': 1, 'c': 2}\nf(**d)"
        => "line 4: TypeError: f() got an unexpected keyword argument 'c'";
    unpack_missing_name: "def f(a, *, b): return a\nd = {'a': 1}\nf(**d)"
        => "line 4: TypeError: f() missing 1 required keyword-only argument: 'b'";
    unpack_twice: "def f(a, b=1): return a\nd = {'a': 1}\nf(1, **d)"
        => "line 4: TypeError: f() got multiple values for argument 'a'";
    unpack_wrong_type: "def f(a, b='s'): return a\nd = {'a': 1, 'b': 2}\nf(**d)"
        => "line 4: TypeError: f() cannot take 'b' from '**' here, because its type differs from its default";
    attribute_of_none: "class A:\n  def __init__(self):\n    self.next = None\na = A()\na.next = A()\nprint(a.next.next.next)"
        => "line 7: AttributeError: 'NoneType' object has no attribute 'next'";
    method_of_none: "class A:\n  def f(self): return 1\nx = None\nif 1 > 2: x = A()\nx.f()"
        => "line 6: AttributeError: 'NoneType' object has no attribute 'f'";
    unset_attribute: "class A:\n  def __init__(self, n):\n    if n: self.v = n\nA(1).v\nprint(A(0).v)"
        => "line 6: AttributeError: 'A' object has no attribute 'v'";
    method_of_other_subclass: "class A: pass\nclass B(A):\n  def go(self): return 1\nfor x in [B(), A()]:\n  x.go()"
        => "line 6: AttributeError: 'A' object has no attribute 'go'";
    order_with_none: "class A:\n  def __lt__(self, o): return True\nx = [A(), None]\nprint(x[0] < x[1])"
        => "line 5: TypeError: '<' not supported between instances of 'A' and 'NoneType'";
    negative_len: "class A:\n  def __len__(self): return -1\nprint(len(A()))"
        => "line 4: ValueError: __len__() should return >= 0";
    add_overflow: "x = 9223372036854775807\nx = x + 1\nprint(x)"
        => "line 3: OverflowError: integer result does not fit in 64 bits";
    mul_overflow: "x = 4611686018427387904\nprint(x * -3)"
        => "line 3: OverflowError: integer result does not fit in 64 bits";
    negate_overflow: "x = -9223372036854775807 - 1\nprint(-x)"
        => "line 3: OverflowError: integer result does not fit in 64 bits";
    floor_div_overflow: "x = -9223372036854775807 - 1\ny = -1\nz = x % y\nprint(x // y)"
        => "line 5: OverflowError: integer result does not fit in 64 bits";
    zero_division: "x = 0\nprint(1 / x)" => "line 3: ZeroDivisionError: division by zero";
    zero_modulo: "x = 0\nprint(1 % x)" => "line 3: ZeroDivisionError: integer modulo by zero";
    zero_step: "x = 0\nfor i in range(1, 2, x):\n  pass"
        => "line 3: ValueError: range() arg 3 must not be zero";
    none_is_not_callable: "f = None\nif 1 > 2: f = len\nf('a')"
        => "line 4: TypeError: 'NoneType' object is not callable";
    unbound_captured: "def f():\n  def g(): return v\n  r = g()\n  v = 1\n  return r\nprint(f())"
        => "line 3: NameError: 'v' is used before it is assigned";
    max_by_key_of_nothing: "xs: list[int] = []\nprint(max(xs, key=lambda v: -v))"
        => "line 3: ValueError: max() iterable argument is empty";
    unbound_local: "def f(a):\n  if a:\n    x = 1\n  return x\nprint(f(0))"
        => "line 5: UnboundLocalError: 'x' is used before it is assigned";
    unbound_global: "def f():\n  return x\nif len('') == 1:\n  x = 1\nprint(f())"
        => "line 3: NameError: 'x' is used before it is assigned";
    unbound_loop_variable: "for i in range(0):\n  pass\nprint(i)"
        => "line 4: NameError: 'i' is used before it is assigned";
    index_error: "x = [1]\nprint(x[1])" => "line 3: IndexError: list index out of range";
    negative_index_error: "x = [1]\nprint(x[-2])" => "line 3: IndexError: list index out of range";
    assignment_index_error: "x = [1]\nx[1] = 2" => "line 3: IndexError: list assignment index out of range";
    pop_empty: "x = [1]\nx.pop()\nx.pop()" => "line 4: IndexError: pop from empty list";
    key_error: "d = {'a': 1}\nprint(d['b'])" => "line 3: KeyError: 'b'";
    pop_key_error: "d = {1: 1}\nd.pop(2)" => "line 3: KeyError: 2";
    delete_index_error: "x = [1]\ndel x[1]" => "line 3: IndexError: list assignment index out of range";
    string_index_error: "x = 'ab'\nprint(x[2])" => "line 3: IndexError: string index out of range";
    remove_missing: "x = ['a']\nx.remove('b')" => "line 3: ValueError: list.remove(x): x not in list";
    index_missing: "x = ['a']\nx.index('b')" => "line 3: ValueError: 'b' is not in list";
    empty_separator: "'a'.split('')" => "line 2: ValueError: empty separator";
    empty_max: "x = [1]\nx.pop()\nmax(x)" => "line 4: ValueError: max() iterable argument is empty";
    sum_overflow: "x = [9223372036854775807, 1]\nsum(x)"
        => "line 3: OverflowError: integer result does not fit in 64 bits";
    dict_changed: "d = {1: 1}\nfor k in d:\n  d[k + 1] = 1"
        => "line 3: RuntimeError: dictionary changed size during iteration";
    unpack_too_few: "x = [1]\na, b = x" => "line 3: ValueError: not enough values to unpack (expected 2, got 1)";
    unpack_too_many: "x = [1, 2, 3]\na, b = x" => "line 3: ValueError: too many values to unpack (expected 2)";
    tuple_index_error: "x = (1, 2)\nfor i in range(3):\n  y = x[i]" => "line 4: IndexError: tuple index out of range";
    tuple_key_error: "d = {(1, 'a'): 2}\nd[2, 'a']" => "line 3: KeyError: (2, 'a')";
    bad_format: "x = 1.5\nf'{x:d}'" => "line 3: ValueError: Unknown format code 'd' for object of type 'float'";
    bad_format_spec: "f'{1:abc}'" => "line 2: ValueError: Invalid format specifier 'abc' for object of type 'int'";
    bad_string_format: "f\"{'a':+}\"" => "line 2: ValueError: Sign not allowed in string format specifier";
    bad_int: "int(' 4x')" => "line 2: ValueError: invalid literal for int() with base 10: ' 4x'";
    int_overflow: "int('9223372036854775808')" => "line 2: OverflowError: integer result does not fit in 64 bits";
    bad_float: "float('1_.5')" => "line 2: ValueError: could not convert string to float: '1_.5'";
    end_of_input: "input()" => "line 2: EOFError: EOF when reading a line";
    bad_chr: "chr(-1)" => "line 2: ValueError: chr() arg not in range(0x110000)";
    bad_ord: "ord('ab')" => "line 2: TypeError: ord() expected a character, but string of length 2 found";
    round_nan: "round(float('nan'))" => "line 2: ValueError: cannot convert float NaN to integer";
    no_inverse: "pow(2, -1, 4)" => "line 2: ValueError: base is not invertible for the given modulus";
    negative_shift: "x = -1\n1 << x" => "line 3: ValueError: negative shift count";
    shift_overflow: "x = 63\n1 << x" => "line 3: OverflowError: integer result does not fit in 64 bits";
    zero_slice_step: "x = 0\n[1][::x]" => "line 3: ValueError: slice step cannot be zero";
    unpack_rest_too_few: "x = [1]\na, *b, c = x"
        => "line 3: ValueError: not enough values to unpack (expected at least 2, got 1)";
    substring_missing: "'abc'.index('z')" => "line 2: ValueError: substring not found";
    percent_too_few: "'%d %d' % (1,)" => "line 2: TypeError: not enough arguments for format string";
    percent_too_many: "'%d' % (1, 2)" => "line 2: TypeError: not all arguments converted during string formatting";
    percent_wrong_type: "'%d' % 'a'" => "line 2: TypeError: %d format: a real number is required, not str";
    percent_unknown: "'%q' % 1" => "line 2: ValueError: unsupported format character 'q' (0x71) at index 1";
    percent_key: "'%(a)s' % {'b': 1}" => "line 2: KeyError: 'a'";
    deleted_local: "def f(x):\n  if x: del x\n  return x\nf(0)\nf(1)"
        => "line 4: UnboundLocalError: 'x' is used before it is assigned";
    deleted_global: "x = 'a' * 2\ndef f():\n  global x\n  del x\nf()\nprint(x)"
        => "line 7: NameError: 'x' is used before it is assigned";
    deleted_twice: "x = 'a' * 2\nfor i in range(2):\n  del x" => "line 4: NameError: 'x' is used before it is assigned";
    raised: "def f():\n  raise ValueError('bad')\nf()" => "line 3: ValueError: bad";
    raised_without_text: "raise ValueError" => "line 2: ValueError";
    raised_custom: "class E(Exception):\n  def __str__(self): return 'text'\nraise E(1)" => "line 4: E: text";
    failed_assert: "assert 1 > 2, 'math'" => "line 2: AssertionError: math";
    // The same in programs that can catch errors.
    not_caught: "try:\n  raise KeyError('x')\nexcept ValueError:\n  pass" => "line 3: KeyError: 'x'";
    not_caught_builtin: "def f(x): return [x][x]\ntry:\n  f(0)\nfinally:\n  f(1)"
        => "line 2: IndexError: list index out of range";
    raised_again: "try:\n  [1][1]\nexcept IndexError:\n  raise" => "line 3: IndexError: list index out of range";
    raise_none: "e = ValueError()\nif len('') == 0: e = None\ntry:\n  raise e\nexcept ValueError:\n  pass"
        => "line 5: TypeError: exceptions must derive from BaseException";
    failing_text: "class E(Exception):\n  def __str__(self): raise ValueError()\ntry:\n  raise E()\nexcept ValueError:\n  pass"
        => "line 5: E: <exception str() failed>";
    exit_with_text: "raise SystemExit('bye')" => "bye";
    sort_with_none: "class A:\n  def __lt__(self, o): return True\nx = [A(), None]\nx.sort()"
        => "line 5: TypeError: '<' not supported between instances of 'NoneType' and 'A'";
    sorted_tuples_with_none: "class A:\n  def __lt__(self, o): return True\nx = [(1, None), (1, A())]\nsorted(x)"
        => "line 5: TypeError: '<' not supported between instances of 'A' and 'NoneType'";
    uncaught_recursion: "def f(n):\n  if n < 0:\n    return 0\n  return 1 + f(n + 1)\ntry:\n  f(0)\nfinally:\n  pass"
        => "RecursionError: maximum recursion depth exceeded";
    endless_recursion: "def f(n):\n  if n < 0:\n    return 0\n  return 1 + f(n + 1)\nprint(f(0))"
        => "RecursionError: maximum recursion depth exceeded";
}

#[test]
fn exit_codes() {
    for (argument, code) in [("3", 3), ("", 0), ("None", 0)] {
        for prefix in ["", "try: pass\nfinally: pass\n"] {
            let source = format!("{prefix}print('start')\nraise SystemExit({argument})\n");
            assert_eq!(run(&source, true), ("start\n".into(), "".into(), code), "{source}");
        }
    }
}

#[test]
fn input_reads_lines() {
    let source = "n = int(input('n? '))\nprint(sum([int(input()) for i in range(n)]), [input('> ')], [input()])\n";
    let (stdout, stderr, code) = run_with(source, "2\n3\r\n 4 \n\né end", true);
    assert_eq!((stdout.as_str(), stderr.as_str(), code), ("n? > 7 [''] ['é end']\n", "", 0));
}

#[test]
fn large_output_is_complete() {
    let (stdout, _, _) = run("for i in range(100000):\n  print(i)\n", false);
    assert_eq!(stdout, (0..100000).map(|i| format!("{i}\n")).collect::<String>());
}

fn error(source: &str) -> String {
    match compile_to_ir(source) {
        Err(e) => format!("{}:{} {}", e.pos.line, e.pos.col, e.message),
        Ok(_) => panic!("compiled without an error"),
    }
}

#[test]
fn function_value_errors() {
    assert_eq!(error("x = 5\nx()\n"), "2:1 this is int, which cannot be called");
    assert_eq!(error("m = range\n"), "1:5 function 'range' can only be called, not used as a value");
    assert_eq!(error("x = map(len, ['a'])\n"), "1:5 map() can be used in a loop, or as in list(map(...))");
    assert_eq!(error("f = [1].foo\n"), "1:8 list[int] has no attribute 'foo'");
    assert_eq!(error("sorted([1, 2], key=lambda v: None)\n"), "1:20 the key is None, which has no order");
    assert_eq!(error("def f():\n  def g(a): return a\n  g(1, 2)\nf()\n"), "3:3 'g' takes 1 argument(s), got 2");
    assert_eq!(
        error("def f():\n  nonlocal q\n  q = 1\nf()\n"),
        "1:1 no variable 'q' for 'nonlocal' in the functions around this one"
    );
    assert_eq!(error("class A:\n  @len\n  def f(self): pass\n"), "2:4 decorators of methods are not supported yet");
    let different = "f = lambda a: a\nif len('a') > 3: f = lambda a: str(a)\nf(1)\n";
    assert_eq!(error(different), "3:1 the functions that this can call return int and str");
}

/// Functions that wrap each other need only so many specializations.
#[test]
fn endless_wrapping() {
    let recursive = "def pw(x, n):\n  def go(f, k):\n    return f(x) if k == 0 else go(lambda v: f(v) + 1, k - 1)\n  return go(lambda v: v, n)\nprint(pw(1, 50))\n";
    assert_eq!(run(recursive, true), ("51\n".into(), String::new(), 0));
    let looped = "def compose(f, g): return lambda x: f(g(x))\nf = lambda x: x\nfor i in range(20): f = compose(f, lambda x: x + 1)\nprint(f(0))\n";
    assert_eq!(run(looped, true), ("20\n".into(), String::new(), 0));
}

#[test]
fn class_errors() {
    let class = "class A:\n  def __init__(self, n): self.n = n\n  def f(self): return 1\n";
    let error_in = |line: &str| error(&format!("{class}{line}\n"));
    assert_eq!(error_in("a = A(1); a.n = 'x'"), "4:11 cannot assign str to the attribute 'n', which is int");
    assert_eq!(error_in("a = A(1); a.n += 0.5"),
        "4:11 cannot assign float to the attribute 'n', which is int; start it as a float, such as 0.0");
    assert_eq!(error_in("A(1).z"), "4:5 'A' has no attribute 'z'; a method such as __init__ must assign it");
    assert_eq!(error_in("A(1).z()"), "4:5 'A' has no method 'z'");
    assert_eq!(error_in("A()"), "4:1 'A.__init__' takes 1 argument(s), got 0");
    assert_eq!(error_in("A(1) < A(2)"), "4:8 cannot compare A with A, because '__lt__' is not defined");
    assert_eq!(error_in("A(1) + 1"), "4:6 unsupported operand types for +: A and int");
    assert!(error_in("g = A(1).f\ng.x").contains("function has no attribute 'x'"));
    assert_eq!(error_in("print(1 is 1)"), "4:7 use == to compare int with int");
    assert_eq!(error("class A(B): pass\n"), "1:1 the base class 'B' is not defined before this class");
    assert_eq!(error("a = A()\nclass A: pass\n"), "1:5 'A' is used before it is defined");
    assert_eq!(error("class A: pass\nA = 5\n"), "1:1 the name 'A' is used for a class and for something else");
    assert_eq!(error("class A:\n  def __iter__(self): return 1\n"), "2:3 the special method '__iter__' is not supported yet");
    assert_eq!(error("class A:\n  def __str__(self): return 5\nA()\n"), "2:3 'A.__str__' must return str, not int");
    assert_eq!(error("class A:\n  def __eq__(self, o): return True\nd = {A(): 1}\n"),
        "3:6 A cannot be a dict key, because its class defines __eq__");
}

#[test]
fn exception_errors() {
    assert_eq!(error("raise 5\n"), "1:7 only exceptions can be raised, not int");
    assert_eq!(error("class A: pass\nraise A()\n"), "2:7 only exceptions can be raised, not A");
    assert_eq!(error("raise\n"), "1:1 'raise' without an exception can only be used in an 'except' block");
    assert_eq!(error("try: pass\nexcept Foo: pass\n"), "2:8 'Foo' is not an exception class");
    assert_eq!(error("class A: pass\ntry: pass\nexcept (ValueError, A): pass\n"), "3:21 'A' is not an exception class");
    assert_eq!(error("try: pass\nexcept ValueError as e: pass\nprint(e)\n"), "3:7 name 'e' is not defined");
    assert_eq!(error("with 5: pass\n"), "1:6 'with' needs an object with __enter__ and __exit__, not int");
    assert_eq!(error("class A: pass\nwith A(): pass\n"), "2:6 'A' has no method '__enter__'");
    assert_eq!(error("raise OSError(2, 'x')\n"), "1:7 an OSError with several arguments is not supported yet");
    assert_eq!(error("raise ValueError(text='x')\n"), "1:7 'ValueError' takes no arguments with names");
    assert_eq!(error("x = ['a']\nraise ValueError(*x)\n"),
        "2:7 cannot unpack a list into the arguments of an exception; unpack a tuple, or write them out");
    assert_eq!(error("def f(n):\n  try:\n    return 1 // n\n  except ZeroDivisionError:\n    pass\nf(1)\n"),
        "1:1 'f' returns int on some paths but can also end without 'return'");
}

#[test]
fn programs_that_catch_nothing_have_no_checks() {
    let checks = |source: &str| {
        let (module, _) = compile_to_ir(source).unwrap();
        module.to_string().contains("CHECK_RAISED")
    };
    assert!(!checks("def f(x):\n  raise ValueError\nf(1)\n"));
    assert!(checks("def f(x):\n  raise ValueError\ntry: f(1)\nexcept ValueError: pass\n"));
}

#[test]
fn argument_errors() {
    let call = |source: &str| error(&format!("def f(a, b=1, *, c=2): return a\ndef g(*r, **k): return len(k)\n{source}\n"));
    assert_eq!(call("f()"), "3:1 'f' takes 1 to 2 argument(s), got 0");
    assert_eq!(call("f(1, 2, 3)"), "3:1 'f' takes 1 to 2 argument(s), got 3");
    assert_eq!(call("f(b=2)"), "3:1 'f' needs a value for 'a'");
    assert_eq!(call("f(1, a=2)"), "3:8 'f' gets two values for 'a'");
    assert_eq!(call("f(1, d=2)"), "3:8 'f' has no parameter 'd'");
    assert_eq!(call("g(a=1, b='x')"), "3:10 extra arguments with names must have the same type; 'b' is str, not int");
    assert_eq!(call("x = [1]\ng(*x)"), "4:3 cannot unpack a list into '*r', whose length must be known at compile time");
    assert_eq!(call("x = [1]\nf(*x, 2)"), "4:7 only arguments with names can follow a list that is unpacked");
    assert_eq!(call("f(*5)"), "3:3 '*' in a call needs a tuple or a list, not int");
    assert_eq!(call("f(**5)"), "3:5 '**' in a call needs a dict with strings as keys, not int");
    assert_eq!(call("x = {'a': 1}\nf(**x, b=2)"), "4:8 '**' must be the last argument");
    assert_eq!(error("def f(a, /): return a\nf(a=1)\n"), "2:1 'f' needs a value for 'a'");
    assert_eq!(error("class A:\n  def __init__(self, n=1): self.n = n\nA(m=2)\n"), "3:5 'A.__init__' has no parameter 'm'");
}

#[test]
fn type_errors() {
    assert_eq!(error("x = 0\nx = 1.5\n"),
        "2:1 cannot assign float to 'x', which is int; start it as a float, such as 0.0");
    assert_eq!(error("print(1 + 'a')\n"), "1:9 unsupported operand types for +: int and str");
    assert_eq!(error("print(1 < 'a')\n"), "1:11 cannot compare int with str");
    assert_eq!(error("print(y)\n"), "1:7 name 'y' is not defined");
    assert_eq!(error("f(1)\n"), "1:1 function 'f' is not defined");
    assert_eq!(error("f()\ndef f():\n  pass\n"), "1:1 'f' is called before it is defined");
    assert_eq!(error("def f(a):\n  pass\nf()\n"), "3:1 'f' takes 1 argument(s), got 0");
    assert_eq!(error("def f(a):\n  if a:\n    return 1\nf(1)\n"),
        "1:1 'f' returns int on some paths but can also end without 'return'");
    assert_eq!(error("def f():\n  return f()\nf()\n"),
        "2:10 cannot infer what 'f' returns; does it always call itself?");
    assert_eq!(error("def f():\n  x = x + 1\nf()\n"), "2:7 cannot infer the type of 'x'");
}

#[test]
fn list_type_errors() {
    assert_eq!(error("x = [1, 'a']\n"), "1:9 all items of a list must have the same type, found int and str");
    assert_eq!(error("x = [1]\nx.append('a')\n"), "2:10 cannot put str into a list[int]");
    assert_eq!(error("x = []\nx.append(1)\ny = x\ny.append('a')\n"), "4:10 cannot put str into a list[int]");
    assert_eq!(error("x = []\ny = x\ny.append(1)\nx.append('a')\n"),
        "2:1 cannot assign list[str] to 'y', which is list[int]");
    assert_eq!(error("x = []\nx.append(x)\n").split(' ').next(), Some("2:10"));
    assert_eq!(error("x = [1]\nx['a'] = 1\n"), "2:3 indices must be int, not str");
    assert_eq!(error("def f(x):\n  x.append(1)\nx = []\nf(x)\n"),
        "4:1 cannot infer the item type of a container passed to 'f'; declare it, for example 'xs: list[int] = []'");
    assert_eq!(error("for c in 123:\n  pass\n"), "1:10 cannot iterate over int");
}

#[test]
fn dict_type_errors() {
    assert_eq!(error("d = {1: 'a', 'b': 'c'}\n"), "1:14 the keys of this dict are int, not str");
    assert_eq!(error("d = {1: 'a', 2: 3}\n"), "1:17 all values of a dict must have the same type, found str and int");
    assert_eq!(error("d = {}\nd['a'] = 1\nd['b'] = 'c'\n"), "3:10 cannot put str into a dict[str, int]");
    assert_eq!(error("d = {[1]: 2}\n"), "1:6 list[int] cannot be a dict key, because it can change");
    assert_eq!(error("d = {'a': 1}\nfor k, v in d:\n  pass\n"),
        "2:5 cannot unpack str");
    assert_eq!(error("d = {'a': 1}\nprint(d.keys())\n"), "2:8 keys() can be used in a loop, or as in list(d.keys())");
    assert_eq!(error("d = {'a': 1}\nprint(d.get('a'))\n").split(" here").next(), Some("2:8 get() needs a default"));
    assert_eq!(error("x = 'abc'\nx[0] = 'b'\n"), "2:1 strings cannot be changed");
    assert_eq!(error("x = [i for i in range(3)]\nprint(i)\n"), "2:7 name 'i' is not defined");
}

#[test]
fn tuple_type_errors() {
    assert_eq!(error("a, b = 1, 2, 3\n"), "1:1 cannot unpack 3 values into 2 targets");
    assert_eq!(error("t = (1, 2)\nt[0] = 3\n"), "2:1 tuples cannot be changed");
    assert_eq!(error("t = (1, 2)\nt[2]\n"), "2:3 a tuple of 2 items has no item 2");
    assert!(error("t = (1, 'a')\ni = 0\nt[i]\n").contains("must be a number, because the item types differ"));
    assert!(error("for x in (1, 'a'):\n  pass\n").contains("found int and str"));
    assert_eq!(error("d = {(1, [2]): 3}\n"), "1:7 tuple[int, list[int]] cannot be a dict key, because it can change");
    assert_eq!(error("x = enumerate([1])\n"), "1:5 enumerate() can be used in a loop, or as in list(enumerate(...))");
    assert_eq!(error("x = f'{[1]:>5}'\n"), "1:8 list[int] does not support formats; convert it with str() first");
    // Would need an endless number of specializations.
    assert!(error("def f(x, n):\n  if n:\n    f([x], n - 1)\nf(1, 5)\n").contains("nested too deeply"));
    assert!(error("def f(x, n):\n  if n:\n    f((x, 1), n - 1)\nf(1, 5)\n").contains("nested too deeply"));
}

#[test]
fn everyday_type_errors() {
    assert_eq!(error("x = 1.5 << 1\n"), "1:9 unsupported operand types for <<: float and int");
    assert_eq!(error("a, *b = 1, 2, 'x'\n"), "1:4 the values for a target with a star must have the same type");
    assert_eq!(error("a, *b, c = (1,)\n"), "1:1 cannot unpack 1 values into at least 2 targets");
    assert_eq!(error("x = [1]\ntuple(x)\n"),
        "2:1 tuple() of list[int] is not supported, because the number of items must be known");
    assert_eq!(error("i = 1\nt = (1, 'a')\nt[i:]\n"),
        "3:2 the bounds of a slice of a tuple must be numbers, because they decide about its type");
    assert_eq!(error("x = reversed([1])\n"), "1:5 reversed() can be used in a loop, or as in list(reversed(...))");
    assert_eq!(error("'a'.nope()\n"), "1:4 method 'nope' of str with 0 argument(s) is not supported yet");
    assert_eq!(error("(x := 1) + (x := 'a')\n"), "1:13 cannot assign str to 'x', which is int");
    assert_eq!(error("[i := 0 for i in range(3)]\n"), "1:2 ':=' cannot assign to 'i' here");
    assert_eq!(error("x = y = 'a'\ny = 1\n"), "2:1 cannot assign int to 'y', which is str");
    assert!(error("a = (1, 2)\nx = (*a, 1)\n").starts_with("2:6 '*' only works on the left of '='"));
    assert_eq!(error("print(*nope(1))\n"), "1:8 function 'nope' is not defined");
}

#[test]
fn functions_are_specialized_per_argument_types() {
    let (module, _) = compile_to_ir("def f(a):\n  return a\nf(1)\nf(2)\nf(1.5)\n").unwrap();
    assert_eq!(module.functions.iter().filter(|f| f.name == "f").count(), 2);
}

#[test]
fn uncalled_functions_are_reported() {
    let (_, warnings) = compile_to_ir("def f(a):\n  return a\n").unwrap();
    assert_eq!(warnings, ["line 1: function 'f' is never called, so it was not type-checked or compiled"]);
}
