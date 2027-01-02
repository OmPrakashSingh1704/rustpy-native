class P:
    def __init__(self):
        self.x = 1
        self.y = 2
        self.label = "p"
p = P()
for name in ["x", "y"]:
    setattr(p, name, 0)
print(p.x, p.y, p.label)
for name in ("x", "y", "label"):
    print(name, getattr(p, name))
for name, value in [("x", 5), ("z", "new")]:
    setattr(p, name, value)
print(p.x, p.z)
for name in ["x", "nope"]:
    try:
        print(getattr(p, name))
    except AttributeError as e:
        print("error", e)
    print(hasattr(p, name), getattr(p, name, None), getattr(p, name, "default"))

class Options:
    def __init__(self, **kwargs):
        for key, value in kwargs.items():
            setattr(self, key, value)
o = Options(width=3, height=4)
print(o.width * o.height)
q = Options(width=1, height=2)
print(q.width, q.height)

class Node: pass
class Num(Node):
    def __init__(self, value): self.value = value
class Add(Node):
    def __init__(self, left, right): self.left = left; self.right = right
class Neg(Node):
    def __init__(self, item): self.item = item
class Visitor:
    def visit(self, node):
        method = getattr(self, "visit_" + type(node).__name__, self.generic_visit)
        return method(node)
    def generic_visit(self, node):
        raise TypeError(f"no visitor for {type(node).__name__}")
class Eval(Visitor):
    def visit_Num(self, node): return node.value
    def visit_Add(self, node): return self.visit(node.left) + self.visit(node.right)
print(Eval().visit(Add(Num(1), Add(Num(2), Num(3)))))
try:
    Eval().visit(Neg(Num(1)))
except TypeError as e:
    print(e)

class Robot:
    def __init__(self): self.at = 0
    def go(self, n): self.at += n; return self.at
    def back(self, n): self.at -= n; return self.at
    def do_reset(self): self.at = 0; print("reset")
    def do_show(self): print("at", self.at)
    @property
    def double(self): return self.at * 2
r = Robot()
for command in "go 3,back 1,go 10".split(","):
    name, n = command.split()
    print(getattr(r, name)(int(n)))
for what in "show reset show fly".split():
    f = getattr(r, f"do_{what}", None)
    if f is None:
        print("unknown", what)
    else:
        f()
def show(obj, *names):
    return ", ".join(f"{n}={getattr(obj, n)!r}" for n in names)
r.go(4)
print(show(r, "at", "double"))

class Point:
    fields = ["x", "y"]
    unit = "cm"
    def __init__(self, x, y): self.x = x; self.y = y
    def __repr__(self):
        return "Point(" + ", ".join(f"{n}={getattr(self, n)}" for n in self.fields) + ")"
    def __eq__(self, other):
        return all(getattr(self, n) == getattr(other, n) for n in self.fields)
a, b = Point(1, 2), Point(1, 3)
print(a, b, a == b, a == Point(1, 2))
for n in ["unit", "fields"]:
    print(getattr(Point, n))
print(max([a, b], key=lambda p: getattr(p, "y")).y)
def set_it(o, name, value):
    setattr(o, name, value)
set_it(a, "x", 10); set_it(a, "y", 20)
print(a)
delattr(a, "x")
for n in ["x", "y", "unit", "zzz"]:
    print(n, hasattr(a, n))
for n in ["y"]:
    delattr(a, n)
try:
    delattr(a, "y")
except AttributeError as e: print(e)
def sort_by(items, name, reverse=False):
    return sorted(items, key=lambda i: getattr(i, name), reverse=reverse)
print(sort_by([Point(3, 1), Point(1, 2)], "x"), sort_by([Point(3, 1), Point(1, 2)], "y"))

class A:
    def __init__(self): self.n = 1; self.s = "a"
class B(A):
    def __init__(self):
        super().__init__()
        self.extra = [1]
class Config:
    debug = False
    level = 3
    def load(self, values):
        for key in values:
            if hasattr(self, key):
                setattr(self, key, values[key])
            else:
                print("unknown option", key)
c = Config()
c.load({"level": 7, "size": 2})
print(c.level, c.debug, Config.level)
for o in [A(), B()]:
    print([getattr(o, k) for k in ("n", "s") if hasattr(o, k)], hasattr(o, "ex" + "tra"))
class Lazy:
    def __getattr__(self, name): return "lazy " + name
l = Lazy()
for k in ["a", "b"]: print(getattr(l, k))
class T:
    def __init__(self): self._v = 1
    @property
    def v(self): return self._v
    @v.setter
    def v(self, x): self._v = x * 2
t = T()
for k in ["v"]:
    setattr(t, k, 21); print(getattr(t, k))
import sys
def read(o, k):
    return getattr(o, k, None)
print(read(A(), "n"), read(A(), "s"), read(A(), "q"))
class Base:
    def run(self, name, *args):
        if not hasattr(self, "cmd_" + name): return "no " + name
        return getattr(self, "cmd_" + name)(*args)
class App(Base):
    def cmd_add(self, a, b): return a + b
    def cmd_neg(self, a): return -a
print(App().run("add", 1, 2), App().run("neg", 5), App().run("zip"))
