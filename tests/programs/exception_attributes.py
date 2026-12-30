# The attributes of exceptions: args, those of OSError, and the values that
# StopIteration and SystemExit carry.


class AppError(Exception):
    pass


class CodeError(AppError):
    def __init__(self, message, code):
        super().__init__(message, code)
        self.code = code


class Silent(Exception):
    def __init__(self, a, b):
        self.total = a + b


class Point:
    def __init__(self, x):
        self.x = x

    def __repr__(self):
        return f"Point({self.x})"


def fail(kind):
    if kind == 0:
        raise ValueError("bad", 1, 2.5)
    if kind == 1:
        raise AppError
    if kind == 2:
        raise CodeError("coded", 7)
    if kind == 3:
        raise Silent(1, 2)
    if kind == 4:
        return {"a": 1}["key"]
    if kind == 5:
        return {(1, "a"): 1}[(2, "b")]
    if kind == 6:
        return [1][5]
    if kind == 7:
        raise TypeError(None, [1, 2], {"k": (3,)})
    if kind == 8:
        raise AppError(Point(3))
    if kind == 9:
        return {1: 2}.pop(8)
    if kind == 10:
        {2.5, 3.5}.remove(4.5)
    if kind == 11:
        return 10**30 // (kind - 11)
    if kind == 12:
        raise ValueError(10**30, True)
    if kind == 13:
        return "%(x)s" % {"y": 1}
    return 0


for kind in range(14):
    try:
        fail(kind)
    except Exception as e:
        print(kind, e.args, len(e.args), repr(e), str(e))
        for arg in e.args:
            print("  ", arg, type(arg).__name__)

try:
    fail(2)
except CodeError as e:
    message, code = e.args
    print(message.upper(), code + 1, e.code, e.args[0] + "!", e.args[-1])

try:
    fail(4)
except KeyError as e:
    print(e.args[0] == "key", e)

# The arguments are shown as they are now, not as they were.
items = [1]
error = ValueError(items)
items.append(2)
print(error, repr(error))
error.args = ("new", 5)
print(error, repr(error), error.args)


class Renamed(Exception):
    def __init__(self, name):
        self.args = (name, "renamed")


try:
    raise Renamed("x")
except Renamed as e:
    print(e, e.args)

# A list of arguments.
words = "one two three".split()
print(repr(ValueError(*words)), repr(KeyError("zero", *words)))
print(repr(CodeError(*("a", 5))), repr(ValueError(*words[:1])), str(KeyError(*words[:1])))


class Collected(Exception):
    def __init__(self, *parts):
        super().__init__(*parts)
        self.count = len(parts)


collected = Collected("one", "two", "three")
print(repr(collected), collected.count, collected.args)

# OSError


def system(error):
    print(type(error).__name__, repr(error), "|", error)
    print("  ", error.errno, error.strerror, error.filename, error.args)


system(OSError(2, "No such file", "a.txt"))
system(OSError(2, "No such file"))
system(OSError("just text"))
system(OSError())
system(OSError(9999, "strange"))
system(PermissionError(13, "Denied", None))
system(OSError(17, "Exists", "it's"))
system(ConnectionError(5, "five"))
try:
    raise OSError(20, "Not a directory", "x/y")
except NotADirectoryError as e:
    print("caught", e.errno == 20, e.filename.upper())


class DiskError(OSError):
    pass


class LateError(OSError):
    def __init__(self, code):
        self.extra = code
        super().__init__(code, "late")


class NeverError(OSError):
    def __init__(self, code):
        self.extra = code


for problem in [DiskError(2, "disk", "c:"), LateError(3), NeverError(4)]:
    print(repr(problem), problem, problem.errno)
changed = OSError(1, "one")
changed.errno = 5
changed.filename = "file"
print(changed, changed.args)


def check(e):
    # Only some exceptions have it.
    try:
        return e.errno
    except AttributeError as missing:
        return str(missing)


def attempt(kind):
    try:
        fail(kind)
        raise OSError(8, "eight")
    except Exception as e:
        return check(e)


print(attempt(0), attempt(20))

# StopIteration


def numbers(n):
    yield 1
    yield 2
    return n * 1.5


def nothing():
    yield 1


gen = numbers(3)
while True:
    try:
        print(next(gen))
    except StopIteration as stop:
        print("returned", stop.value, stop.value + 1, repr(stop), stop.args)
        break
gen = nothing()
next(gen)
try:
    next(gen)
except StopIteration as stop:
    print(stop.value, repr(stop), str(stop) == "")
print(StopIteration("text").value, StopIteration().value)

# SystemExit
for status in [SystemExit(3), SystemExit("bye"), SystemExit(), SystemExit(None)]:
    print(status.code, repr(status))
try:
    raise SystemExit(4)
except SystemExit as e:
    print("exit", e.code == 4)
