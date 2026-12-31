"""Compiles modules, and compares them with the same files in the CPython that runs
this script:

    python tests/modules.py [COMPILER]
"""
import concurrent.futures
import contextlib
import importlib
import inspect
import io
import pathlib
import subprocess
import sys
import tempfile
import threading

root = pathlib.Path(__file__).resolve().parent.parent
sources = root / "tests" / "modules"
ending = ".pyd" if sys.platform == "win32" else ".abi3.so"

# Both give the same for these.
SAME = """
fast.total([1.0, 2.5])
fast.fib(10), fast.fib(300)
fast.greet("bo"), fast.greet("é", mark="?", times=1), fast.greet("")
fast.count(), fast.count(), fast.count()
fast.nested({"a": [(1, 2.0), (3, 4.0)], "": []})
fast.nested({"a": [(1, 2.0), (3, 4.0)]}, {3}), fast.nested({}, keep=None)
fast.check(-3)
fast.check(0)
fast.check(1), fast.check(2**63), fast.check(2**64), fast.check(2**70)
fast.check(-2**70)
[fast.either(x) for x in (1, "a", None, [1, 2], 2**63 - 1, -2**63, 2**63)]
fast.grown(), fast.grown(), fast.grown([5]), fast.grown(more={"a": 1})
fast.say("x")
fast.posonly(1), fast.posonly(2, 3.0, "z"), fast.posonly(2, c="z")
fast.area((1.0, 2.0, 3.0)), fast.area(())
fast.stop(3)
fast.read('{"a": [1, 2.5, null, true, {"b": "é", "c": [[], {}]}], "n": 123456789012345678901234567890}')
fast.missing("there is no such file")
fast.decode(b"abc")
issubclass(fast.TooSmall, ValueError), fast.TooSmall.__name__, fast.TooSmall.__module__
inspect.signature(fast.greet).parameters.keys(), inspect.signature(fast.posonly).parameters["b"].default
fast.total.__doc__, fast.total.__name__
""".strip().splitlines()

# Compiled functions check the types of what they get.
OTHER = {
    "fast.total([1, True])": "2.0",
    "fast.total(['a'])": "TypeError: total() argument 'xs' must be list[float], but it contains str",
    "fast.total('a')": "TypeError: total() argument 'xs' must be list[float], not str",
    "fast.total()": "TypeError: total() missing 1 required positional argument: 'xs'",
    "fast.total([], 1)": "TypeError: total() takes 1 positional argument but 2 were given",
    "fast.total(ys=1)": "TypeError: total() got an unexpected keyword argument 'ys'",
    "fast.total([], xs=[])": "TypeError: total() got multiple values for argument 'xs'",
    "fast.posonly(a=1)": "TypeError: posonly() got an unexpected keyword argument 'a'",
    "fast.either(2.5)": "TypeError: either() argument 'x' must be int | str | list[int] | None, not float",
    "fast.nested({'a': [(1,)]})": "TypeError: nested() argument 'd' must be dict[str, list[tuple[int, float]]], but it contains a tuple of length 1",
    "fast.deep(10**7)": "RecursionError: maximum recursion depth exceeded",
    "fast.decode(b'\\xff')": "ValueError: UnicodeDecodeError: 'ascii' codec can't decode byte 0xff in position 0: ordinal not in range(128)",
    "fast.point(1)": "TypeError: a compiled module cannot give Python a value such as Point(x=1)",
    "[hasattr(fast, name) for name in ('untyped', 'variadic', 'move', 'later', '_hidden')]": "[False, False, False, False, False]",
}


def outcome(module, expression):
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        try:
            result = repr(eval(expression, {"fast": module, "inspect": inspect}))
        except BaseException as e:
            result = f"{type(e).__module__}.{type(e).__name__} {e.args!r}"
    return result + out.getvalue()


def load(folder, name):
    sys.path.insert(0, str(folder))
    out = io.StringIO()
    try:
        with contextlib.redirect_stdout(out):
            module = importlib.import_module(name)
    finally:
        sys.path.pop(0)
        for loaded in (name, "shapes"):
            sys.modules.pop(loaded, None)
        importlib.invalidate_caches()
    return module, out.getvalue()


def main():
    if sys.argv[1:]:
        compiler = pathlib.Path(sys.argv[1]).resolve()
    else:
        subprocess.run(["cargo", "build", "--release"], cwd=root, check=True)
        compiler = root / "target" / "release" / "natrix"
    failures = []

    def check(what, found, expected):
        if found != expected:
            failures.append(what)
            print(f"{what}\n    compiled: {found}\n    expected: {expected}")

    # Windows does not delete a module that is in use.
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as temp:
        def build(name):
            output = pathlib.Path(temp) / (name + ending)
            return subprocess.run([compiler, "build", "--module", sources / f"{name}.py", "-o", output], capture_output=True, text=True, encoding="utf-8")

        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            for result in pool.map(build, ["fast", "broken"]):
                if result.returncode:
                    sys.exit(result.stderr)
        python, loading = load(sources, "fast")
        compiled, compiled_loading = load(temp, "fast")
        check("import", compiled_loading, loading)
        check("the file", compiled.__file__.endswith(ending), True)
        for expression in SAME:
            check(expression, outcome(compiled, expression), outcome(python, expression))
        for expression, expected in OTHER.items():
            try:
                found = repr(eval(expression, {"fast": compiled}))
            except Exception as e:
                found = f"{type(e).__name__}: {e}"
            check(expression, found, expected)
        try:
            load(temp, "broken")
            check("broken", "no error", "ValueError")
        except ValueError as e:
            check("broken", str(e), "cannot be loaded")

        # Each thread has a stack of its own.
        found = []

        def work():
            for _ in range(200):
                found.append(compiled.deep(2000))
            try:
                compiled.deep(10**7)
            except RecursionError:
                found.append(2000)

        threads = [threading.Thread(target=work) for _ in range(4)]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()
        check("threads", (len(found), set(found)), (804, {2000}))
    count = len(SAME) + len(OTHER) + 4
    print(f"{count - len(failures)} of {count} checks of modules passed with Python {sys.version.split()[0]}")
    # Leaves the files, which are still in use.
    sys.exit(bool(failures))


main()
