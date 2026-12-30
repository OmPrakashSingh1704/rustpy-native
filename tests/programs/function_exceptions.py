def attempt(f, *args):
    try:
        return "ok " + str(f(*args))
    except Exception as e:
        return type(e).__name__ + ": " + str(e)
print(attempt(lambda: 1 // 0), attempt(lambda x: x + 1, 4), attempt(lambda: [1][5]))
def handles(kind):
    def deco(f):
        def wrapper(*args, **kw):
            try:
                return f(*args, **kw)
            except ValueError as e:
                return kind + str(e)
            finally:
                print("done", f.__name__)
        return wrapper
    return deco
@handles("caught ")
def bad(n):
    if n > 1:
        raise ValueError("n=" + str(n))
    return "fine"
print(bad(1), bad(2))
def make():
    try:
        raise KeyError("k")
    except KeyError as e:
        get = lambda: str(e) + "!"
        return get()
print(make())
class Res:
    def __init__(self, close):
        self.close = close
    def __enter__(self):
        return self.close
    def __exit__(self, a, b, c):
        self.close("exit")
        return True
out = []
def use():
    with Res(out.append) as put:
        def inner(x):
            put(x)
            raise RuntimeError(x)
        inner("a")
    return len(out)
print(use(), out)
xs = [3, 1, 2]
def key(v):
    if v == 2:
        raise ValueError("two")
    return v
try:
    xs.sort(key=key)
except ValueError as e:
    print("sort failed", e, xs)
class Odd:
    def __init__(self, v): self.v = v
    def __lt__(self, o):
        if self.v == 1: raise TypeError("one")
        return self.v < o.v
try:
    xs.sort(key=Odd)
except TypeError as e:
    print("sort failed", e, sorted(xs))
def fails(msg):
    raise ValueError(msg)
handlers = {"a": lambda m: m + "?", "b": fails}
for k in handlers:
    try:
        print(handlers[k]("go"))
    except ValueError as e:
        print("err", e)
kinds = [ValueError, KeyError]
for cls in kinds:
    try:
        raise cls("made")
    except (ValueError, KeyError) as e:
        print(type(e).__name__, e)
try:
    print(list(map(lambda v: 10 // v, [5, 0])))
except ZeroDivisionError as e:
    print(e)
def free():
    def g():
        return late
    try:
        g()
    except NameError as e:
        print(type(e).__name__)
    late = 1
    return g()
print(free())
nothing = None
if len(out) > 50: nothing = len
try:
    nothing("a")
except TypeError as e:
    print(e)
