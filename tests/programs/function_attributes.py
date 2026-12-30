def f(a, b=2, *, c=3):
    "The doc."
    return a
def g(): pass
def outer():
    def inner(): return 1
    return inner
class C:
    "class doc"
    def m(self, x=1):
        """method doc"""
        return x
print(f.__doc__, g.__doc__, f.__qualname__, outer().__qualname__, outer().__name__)
print(f.__module__, f.__defaults__, g.__defaults__, f.__kwdefaults__)
print(C.m.__qualname__, C.m.__doc__, C().m.__doc__, C.__doc__, C.m.__defaults__)
print((lambda: 1).__qualname__, (lambda: 1).__name__)
g()
h = f
print(h.__doc__, [k.__name__ for k in (f, g)], [k.__doc__ for k in (f, g)])

def count():
    count.calls += 1
    return count.calls
count.calls = 0
count(); count()
print(count.calls)
def counted(fn):
    def wrapper(*args):
        wrapper.calls += 1
        return fn(*args)
    wrapper.calls = 0
    return wrapper
@counted
def add(a, b): return a + b
@counted
def sub(a, b): return a - b
add(1, 2); add(3, 4); sub(1, 1)
print(add.calls, sub.calls)
def memo(fn):
    fn.cache = {}
    def inner(n):
        if n not in fn.cache:
            fn.cache[n] = fn(n)
        return fn.cache[n]
    return inner
@memo
def sq(n): return n * n
print(sq(3), sq(3))

def indented(x):
    """First line.

        Indented.
      Less.
    """
indented(1)
print(repr(indented.__doc__))
class K:
    """One

    Two"""
    @staticmethod
    def s(a=1): "static"
    @classmethod
    def c(cls): "cls"
print(repr(K.__doc__), K.s.__doc__, K.s.__defaults__)
def defaults(a, b=[1], *, k="x"): return a
defaults(1)
print(defaults.__defaults__, defaults.__kwdefaults__)
def counter():
    count = 0
    def inc():
        inc.calls += 1
        return inc.calls
    inc.calls = 0
    return inc
a, b = counter(), counter()
a(); a(); b()
print(a.calls, b.calls)
def app():
    routes = {}
    def route(p):
        def deco(fn):
            fn.path = p
            routes[p] = fn
            return fn
        return deco
    @route("/")
    def index(): return "index"
    @route("/x")
    def x(): return "x"
    return routes
r = app()
print([(k, v.path, v(), v.__name__) for k, v in r.items()])
