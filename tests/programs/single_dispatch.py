# basic
from functools import singledispatch
@singledispatch
def show(x): print("other", x)
@show.register(int)
def _(x): print("int", x)
@show.register
def _(x: str): print("str", x)
@show.register(list)
@show.register(tuple)
def show_list(x, *rest, sep=","): print("seq", sep.join(map(str, x)), rest)
@show.register(type(None))
def _(x): print("none")
@show.register
def _(x: float | bytes): print("float or bytes", x)
show(1); show("a"); show([1, 2], sep="-"); show((1,), 5); show(None); show(2.5); show(b"x"); show({1: 2}); show(True); show_list([3])
for v in (1, "b", None, 2.5, [4]): show(v)

# classes
import functools
class A: pass
class B(A): pass
class C(B): pass
class D: pass
@functools.singledispatch
def name(x, suffix=""): return "object" + suffix
@name.register
def _(x: A, suffix=""): return "A" + suffix
@name.register
def _(x: C, suffix=""): return "C" + suffix
print(name(A()), name(B()), name(C()), name(D()), name(C(), "!"), name(B(), suffix="?"), [name(x) for x in (A(), C(), D(), 3)])
@name.register(bool)
def _(x, suffix=""): return "bool"
@name.register(int)
def _(x, suffix=""): return "int"
print(name(True), name(1), name("s"))
def lit(x): return "set"
name.register(set, lit); print(name({1}))

# order
from functools import singledispatch
@singledispatch
def f(x): return "base"
def call(x): return f(x)
print(call(1))
@f.register(int)
def _(x): return "int"
print(call(1), f(2.0))

# methods
from functools import singledispatchmethod
class N:
    def __init__(self): self.log = []
    @singledispatchmethod
    def add(self, x): raise NotImplementedError("cannot add " + type(x).__name__)
    @add.register
    def _(self, x: int): self.log.append(x); return self
    @add.register(str)
    def _(self, x): self.log.append(int(x)); return self
n = N(); n.add(1).add("2"); print(n.log)
try: n.add(1.5)
except NotImplementedError as e: print(e)
