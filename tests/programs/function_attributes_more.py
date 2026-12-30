def wraps(wrapped):
    def decorate(wrapper):
        wrapper.__name__ = wrapped.__name__
        wrapper.__qualname__ = wrapped.__qualname__
        wrapper.__doc__ = wrapped.__doc__
        wrapper.__module__ = wrapped.__module__
        wrapper.__wrapped__ = wrapped
        return wrapper
    return decorate
def logged(fn):
    @wraps(fn)
    def wrapper(*args, **kwargs):
        print("call", fn.__name__, wrapper.__name__)
        return fn(*args, **kwargs)
    return wrapper
@logged
def add(a, b=2):
    """Adds."""
    return a + b
@logged
def hello(name): return "hi " + name
print(add(1), hello("x"), add.__name__, hello.__name__, add.__doc__, hello.__doc__, add.__qualname__)
print(add.__wrapped__(5), add.__module__)
g = lambda x: x
print(g.__name__)
g.__name__ = "g"
print(g.__name__)

def make(n):
    def f(): return n
    f.tag = n * 2
    f.log = []
    return f
fs = [make(i) for i in range(3)]
for f in fs: f.log.append(f.tag)
fs[1].tag = 10
print([f.tag for f in fs], [f.log for f in fs], [f() for f in fs])
def route(path):
    def deco(fn):
        fn.routes = [path]
        return fn
    return deco
@route("/a")
def a(): return 1
@route("/b")
def b(): return 2
print(a.routes, b.routes, [h.routes[0] for h in (a, b)])
def plain(): pass
plain.x, plain.y = 1, "z"
print(plain.x, plain.y)
plain.x += 5
plain.items = {}
plain.items["k"] = 1
print(plain.x, plain.items)
def late(): pass
try:
    print(late.flag)
except AttributeError as e:
    print(e)
late.flag = True
print(late.flag)
def fib(n):
    if n in fib.cache: return fib.cache[n]
    fib.cache[n] = n if n < 2 else fib(n - 1) + fib(n - 2)
    return fib.cache[n]
fib.cache = {}
print(fib(30), len(fib.cache))
class C:
    def m(self): return 1
def h(): pass
print(C.m.__name__, C().m.__name__, len.__name__, str.upper.__qualname__, len.__module__, C.__module__, C.__doc__)
def in_loop():
    fs = []
    for i in range(3):
        def f(): return i
        if i != 1: f.n = i
        fs.append(f)
    for i in range(2):
        g = lambda: 0
        g.n = i * 10
        g.__name__ = f"g{i}"
        fs.append(g)
    for f in fs:
        try:
            print(f.n, f.__name__)
        except AttributeError as e:
            print(e)
in_loop()
