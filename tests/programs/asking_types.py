# callable, type(x) and issubclass with builtin types, and the parts of numbers.
from collections import Counter, defaultdict
from collections import namedtuple, OrderedDict
from enum import IntEnum

P = namedtuple("P", "x")


def show_callable_more():
    class A: pass
    class B(A):
        def __call__(self): return 1
    def f(): pass
    for x in [A(), B(), f, 3, None, int, len, A, "a".upper, lambda: 1]: print(callable(x))
    xs = [A(), B()]
    print([callable(x) for x in xs], callable([].append), callable(callable))
    fs = list(filter(callable, [1, f, "a"]))
    print(len(fs))
    def run(x):
        if callable(x): return x()
        return x
    print(run(3), run(lambda: 4), run(B()))


show_callable_more()


def show_type_values():
    def kind(x): return type(x)
    for v in [1, 2.5, "a", None, True, [1], (1, 2), {1: 2}, {1}, b"a", 1j, frozenset([1]), 2**70]: print(type(v), type(v).__name__, kind(v))
    def f(): pass
    class A: pass
    print(type(f), type(A), type(A()), type(len), type("a".upper), type(type(1)))
    print(type(1) == type(2), type(1) is type("a"), type(1) != type(2.0), type(1) is type(2))
    x = None
    print(type(x), type(x) is type(None))


show_type_values()


def show_type_tests_narrow():
    def f(x):
        if type(x) is int: return x + 1
        if type(x) == str: return x + "!"
        if type(x) in (list, tuple): return len(x)
        if type(x) is not bool: return "other"
        return not x
    for v in [1, "a", [1, 2], (1,), True, 2.5, None, 2**80]: print(f(v))


show_type_tests_narrow()


def show_type_of_subclass():
    class A:
        def same(self, o): return type(self) is type(o), type(o) is A, type(self) == A
    class B(A): pass
    print(A().same(B()), B().same(B()), B().same(A()))
    for o in [A(), B()]:
        print(type(o) is A, type(o) in (A, B), type(o) is not B, isinstance(o, A))


show_type_of_subclass()


def show_type_counts():
    c = Counter(type(x).__name__ for x in [1, "a", 2])
    print(c)
    d = {}
    for x in [1, "a", 2, None]: d[type(x)] = d.get(type(x), 0) + 1
    print(d)
    handlers = {int: lambda v: "int", str: lambda v: "str"}
    for x in [1, "b"]: print(handlers[type(x)](x))
    g = defaultdict(list)
    for x in [1, "a", 2]: g[type(x)].append(x)
    print(dict(g))


show_type_counts()


def show_issubclass_values():
    class A: pass
    class B(A): pass
    class C: pass
    for c in [A, B, C]: print(issubclass(c, A), issubclass(c, (B, C)), issubclass(c, object))
    def g(c): return issubclass(c, Exception)
    print(g(ValueError), g(KeyError), issubclass(type(True), int))
    class E(IntEnum): X = 1
    print(issubclass(P, tuple), issubclass(E, int), issubclass(OrderedDict, dict), issubclass(int, (int, str)))


show_issubclass_values()


def show_dispatch_by_type():
    def dump(x):
        t = type(x)
        if t is int: return "i%d" % x
        if t == list: return "[" + ",".join(dump(i) for i in x) + "]"
        if t in (str,): return repr(x)
        return t.__name__
    print(dump([1, "a", [2.5, None]]))


show_dispatch_by_type()


def show_type_eq_two_values():
    def same(a, b): return type(a) is type(b), type(a) == type(b)
    print(same(1, 2), same(1, "a"), same(1, True), same([1], ["a"]), same(None, 1))
    class A: pass
    class B(A): pass
    for a in [A(), B()]:
        for b in [A(), B()]: print(type(a) is type(b), type(a) == type(b), type(a) != type(b))


show_type_eq_two_values()


def show_eq_by_type():
    class V:
        def __init__(self, x): self.x = x
        def __eq__(self, o):
            if type(o) is not type(self): return NotImplemented
            return self.x == o.x
        def __hash__(self): return hash((type(self).__name__, self.x))
    class W(V): pass
    print(V(1) == V(1), V(1) == W(1), W(2) == W(2), V(1) != V(2), len({V(1), V(1), W(1)}))


show_eq_by_type()


def show_type_call_construct():
    class A:
        def __init__(self, v): self.v = v
        def copy(self): return type(self)(self.v)
    class B(A): pass
    print(type(A(1).copy()).__name__, type(B(1).copy()).__name__)
    def conv(x, s): return type(x)(s)
    print(conv(1, "5"), conv(2.5, "5"), conv("a", 5))


show_type_call_construct()


def show_issubclass_narrow_registry():
    class Base: pass
    class X(Base): pass
    class Y: pass
    reg = [c.__name__ for c in [X, Y, Base] if issubclass(c, Base)]
    print(reg, issubclass(X, Base), issubclass(Base, X))
    try: raise KeyError("a")
    except Exception as e: print(issubclass(type(e), LookupError), type(e).__name__)


show_issubclass_narrow_registry()


def show_object_type():
    o = object()
    print(type(o) is object, type(o) == object, type(1) is object, type(o) is int)
    class A: pass
    print(type(A()) is object, isinstance(o, A), issubclass(type(o), object))


show_object_type()


def show_numbers():
    n = 5
    print(n.real, n.imag, n.numerator, n.denominator, (2.5).real, (2.5).imag, True.real, True.numerator, (2**70).real, (2**70).denominator, (-0.0).real)
    for x in [1, 2.5, 3j, True]: print(x.real, x.imag)
    def f(): print("once"); return 3
    print(f().imag)
    try:
        for x in [1, 2.5]: print(x.numerator)
    except AttributeError as e: print(e)


show_numbers()
