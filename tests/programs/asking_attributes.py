# hasattr, getattr with a default, vars and dir.
import json


def show_hasattr_getattr_method():
    class B:
        def __getattr__(self, n):
            if n == "q": return 5
            raise AttributeError(n)
    b = B()
    print(hasattr(b, "q"), hasattr(b, "r"), getattr(b, "q", 1), getattr(b, "r", 1))
    class V:
        def visit(self, x): return x * 2
    v = V()
    f = getattr(v, "visit", None)
    if f: print(f(4))
    g = getattr(v, "other", None)
    print(g is None)


show_hasattr_getattr_method()


def show_hasattr_narrowing():
    class Cat:
        def meow(self): return "meow"
    class Dog:
        def bark(self): return "woof"
    def speak(a):
        if hasattr(a, "meow"): return a.meow()
        if hasattr(a, "bark"): return a.bark()
        return "..."
    for a in [Cat(), Dog(), 3]: print(speak(a))
    def flat(x):
        for i in x:
            if hasattr(i, "__iter__") and not isinstance(i, str): yield from flat(i)
            else: yield i
    print(list(flat([1, [2, [3, "ab"]], (4,)])))
    class Lazy:
        def get(self):
            if not hasattr(self, "_v"):
                print("compute")
                self._v = 42
            return self._v
    l = Lazy(); print(l.get(), l.get())


show_hasattr_narrowing()


def show_hasattr_keyword_and_evaluation():
    def f():
        print("f"); return 5
    print(hasattr(f(), "real"), hasattr(f(), "zip"), getattr(f(), "zip", f()), callable(f()))


show_hasattr_keyword_and_evaluation()


def show_getattr_default_types():
    class C:
        def __init__(self, n):
            if n: self.name = "n"
    print(getattr(C(0), "name", 0), getattr(C(1), "name", 0), getattr(C(1), "name", None) or "x", getattr(C(0), "name", "").upper())
    def handler(o, default=None): return getattr(o, "name", default)
    print(handler(C(0)), handler(C(1)), handler(5), handler("a", "b"))


show_getattr_default_types()


def show_getattr_in_class_of_callbacks():
    class H:
        def on_a(self): return 1
        on_b = None
    h = H()
    print(callable(getattr(h, "on_a", None)), getattr(h, "on_b", 5), callable(getattr(h, "on_c", None)))


show_getattr_in_class_of_callbacks()


def show_vars_more():
    class P:
        def __init__(self, a, b=None):
            self.a = a
            self.b = b
            self.c = a * 2
    class Q(P):
        def __init__(self):
            super().__init__(1)
            self.d = "x"
    print(vars(P(1)), vars(Q()))
    for k, v in vars(Q()).items(): print(k, v)
    print(vars(Q())["d"], "a" in vars(Q()), len(vars(Q())), sorted(vars(Q())), {**vars(P(2, 3))}, dict(vars(P(2, 3))))
    def show(o): return ", ".join(f"{k}={v!r}" for k, v in vars(o).items())
    print(show(P(1)), show(Q()))
    class E: pass
    print(vars(E()))
    print(json.dumps(vars(P(1, "z"))))
    def same(a, b): return vars(a) == vars(b)
    print(same(P(1), P(1)), same(P(1), P(2)))


show_vars_more()


def show_vars_self():
    class P:
        def __init__(self, x, y): self.x, self.y = x, y
        def __repr__(self): return f"{type(self).__name__}({', '.join(f'{k}={v!r}' for k, v in vars(self).items())})"
        def __eq__(self, o): return vars(self) == vars(o)
    class Q(P):
        def __init__(self, x, y, z):
            super().__init__(x, y)
            self.z = z
    print(P(1, "a"), Q(1, 2, [3]), P(1, 2) == P(1, 2), P(1, 2) == P(2, 2))


show_vars_self()


def show_vars_conditional():
    class P:
        def __init__(self, n):
            self.a = n
            if n: self.b = 2
    print(vars(P(0)), vars(P(1)))


show_vars_conditional()


def show_vars_order_methods():
    class P:
        def __init__(self):
            self.setup()
            self.z = 1
        def setup(self):
            self.m = 2
            self.c = 3
    print(vars(P()))


show_vars_order_methods()


def show_vars_self_refs():
    class N:
        def __init__(self, v, parent=None):
            self.v = v
            self.parent = parent
            self.kids = []
            if parent: parent.kids.append(self)
        def go(self): self.v = 9
    a = N(1); b = N(2, a); a.go()
    print(list(vars(a)), vars(a)["v"])


show_vars_self_refs()


def show_vars_in_comprehension():
    class A:
        def __init__(self): self.b = 2; self.a = 1
    print({k: v for k, v in vars(A()).items()}, [k for k in vars(A())], sorted(vars(A()).values()), *vars(A()))
    v = dict(vars(A())); v["c"] = 1; print(v)


show_vars_in_comprehension()


def show_vars_slots():
    class A:
        __slots__ = ("x",)
        def __init__(self): self.x = 1
    print(hasattr(A(), "x"), hasattr(A(), "y"))


show_vars_slots()


def show_vars_deleted():
    class P:
        def __init__(self): self.one = 1; self.two = 2
    p = P(); del p.one
    print(vars(p), hasattr(p, "one"), dir(p)[-1], "one" in dir(p))


show_vars_deleted()


def show_dir_more():
    class A:
        k = 1
        def __init__(self): self.x = 1
        def go(self): pass
    class B(A):
        def zed(self): pass
    print(dir(B()))
    print(dir(A))
    print([n for n in dir(B()) if not n.startswith("__")], len(dir(5)), dir("")[-3:], "append" in dir([]), dir(None)[:2])


show_dir_more()
