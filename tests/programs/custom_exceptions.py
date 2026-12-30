# Exception classes of the program, and errors in methods that the runtime calls.


class AppError(Exception):
    pass


class CodeError(AppError):
    def __init__(self, message, code):
        super().__init__(message)
        self.code = code

    def describe(self):
        return f"{self} (code {self.code})"


class Raw(AppError):
    def __init__(self, a, b):
        self.a = a
        self.b = [b]


class Shown(AppError):
    def __str__(self):
        return "shown"


class TimeoutError(Exception):
    """Replaces a builtin class."""


def fail(kind):
    if kind == 0:
        raise AppError("plain")
    if kind == 1:
        raise CodeError("with code", 42)
    if kind == 2:
        raise Raw("x", 1.5)
    if kind == 3:
        raise Shown("hidden")
    if kind == 4:
        raise TimeoutError("late")
    raise AppError


for kind in range(6):
    try:
        fail(kind)
    except CodeError as e:
        print(e.describe(), e.code + 1, repr(e))
    except Raw as e:
        print(e, e.a, e.b, repr(e))
    except AppError as e:
        print("app", e, repr(e), isinstance(e, Shown))
    except Exception as e:
        print("exception", repr(e))

try:
    fail(1)
except Exception as e:
    print(e.code)


class Shape:
    def area(self):
        raise NotImplementedError("area")

    def show(self):
        return "area " + str(self.area())


class Square(Shape):
    def __init__(self, side):
        self.side = side

    def area(self):
        return self.side * self.side


for shape in [Square(2.5), Shape()]:
    try:
        print(shape.show())
    except NotImplementedError as e:
        print("not implemented:", e)


class Picky:
    def __init__(self, n):
        self.n = n

    def __lt__(self, other):
        if self.n == 13 or other.n == 13:
            raise ValueError("unlucky")
        return self.n < other.n

    def __eq__(self, other):
        if self.n == 13 or other.n == 13:
            raise ValueError("unlucky")
        return self.n == other.n

    def __repr__(self):
        if self.n == 14:
            raise KeyError("no repr")
        return "P" + str(self.n)

    def __bool__(self):
        if self.n == 15:
            raise TypeError("no truth")
        return self.n > 0

    def __len__(self):
        return self.n


def protected(action, n):
    items = [Picky(3), Picky(n), Picky(1)]
    try:
        if action == 0:
            items.sort()
        elif action == 1:
            print(sorted(items, reverse=True))
        elif action == 2:
            print(Picky(2) in items, items.count(Picky(3)), items == [Picky(3), Picky(n)])
        elif action == 3:
            print(items, {"a": items}, (1, items))
        elif action == 4:
            print(max(items), min(Picky(0), Picky(n)))
        elif action == 5:
            print(items[1] and items[0], not items[1], len(items[1]))
        elif action == 6:
            print([Picky(1), Picky(n)] < [Picky(1), Picky(2)])
        elif action == 7:
            print(f"{items[1]}" + str(items[1]), sep=repr(items[1]))
    except (ValueError, KeyError, TypeError) as e:
        print(action, repr(e))
    print(sum([item.n for item in items]))


for action in range(8):
    for n in [2, 13, 14, 15]:
        protected(action, n)


# with


class Manager:
    def __init__(self, name, quiet):
        self.name = name
        self.quiet = quiet

    def __enter__(self):
        print("enter", self.name)
        if self.name == "broken":
            raise RuntimeError("cannot enter")
        return self.name + "!"

    def __exit__(self, kind, error, trace):
        print("exit", self.name, kind, error, trace is None if kind is None else True)
        if kind is not None:
            print(kind.__name__, isinstance(error, ValueError))
        return self.quiet


class Timer:
    def __enter__(self):
        return self

    def __exit__(self, kind, error, trace):
        print("timer stops")


def use(n):
    with Manager("outer", False) as a, Manager("inner", n == 1) as b:
        print(a, b)
        if n == 0:
            return "returned " + a
        if n < 3:
            raise ValueError("in body")
    return "after"


for n in range(4):
    try:
        print(use(n))
    except ValueError as e:
        print("escaped", e)


def timed(xs):
    with Timer():
        return xs[0]


print(timed([5]))
try:
    timed([1][1:])
except IndexError as e:
    print(e)
try:
    with (Manager("broken", True)):
        print("never")
except RuntimeError as e:
    print(e)
with (Timer() as t, Manager("last", True)):
    for i in range(3):
        with Manager("loop" + str(i), True):
            if i == 0:
                continue
            if i == 1:
                raise AppError("dropped")
            break
    fail(1)
print("end")
