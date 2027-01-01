# Names with several definitions, one after the other
import sys
from collections import namedtuple
from dataclasses import dataclass


# Twice
def f_1(x): return "one"
print(f_1(1))
def f_1(x): return "two"
print(f_1(1))


# Twice used inside
def f_2(): return 1
def g_2(): return f_2()
def f_2(): return 2
print(g_2())


# Twice inside called between
def f_3(): return 1
def g_3(): return f_3()
print(g_3())
def f_3(): return 2
print(g_3())


# Class twice
class A_4:
    def f(self): return 1
a_4 = A_4()
class A_4:
    def f(self): return 2
    def me(self): return A_4().f()
b_4 = A_4()
print(a_4.f(), b_4.f(), b_4.me(), type(a_4) is type(b_4), isinstance(a_4, A_4), isinstance(b_4, A_4), type(b_4).__qualname__, repr(a_4)[:17])


# Class twice derive
class A_5:
    x = 1
class A_5(A_5):
    y = 2
print(A_5.x, A_5.y, A_5().x)


# Dataclass twice
@dataclass
class P_6:
    x: int
p_6 = P_6(1)
@dataclass
class P_6:
    x: int
    y: int = 5
print(p_6, P_6(2), P_6(2) == P_6(2), p_6 == P_6(1))
@dataclass
class Q_6(P_6):
    z: int = 0
print(Q_6(1, 2, 3))


# Dataclass base between
@dataclass
class P_7:
    x: int
@dataclass
class Q_7(P_7):
    z: int = 0
@dataclass
class P_7:
    a: str
print(Q_7(1, 2), P_7("s"))


# Dataclass chain
@dataclass
class A_8:
    x: int
@dataclass
class A_8(A_8):
    y: int
@dataclass
class A_8(A_8):
    z: int
print(A_8(1, 2, 3))


# Function class twice
def outer_9():
    class A:
        def n(self): return 1
    a = A()
    class A:
        def n(self): return 2
    return a.n(), A().n(), type(a).__qualname__
print(outer_9())


# Def then deco
def deco_10(f):
    def inner(x): return f(x) + 1
    return inner
def f_10(x): return x
f_10 = deco_10(f_10)
print(f_10(1))


# Def then assign
def f_11(x): return x
print(f_11(1))
f_11 = 5
print(f_11)


# Assign then def
f_12 = 5
print(f_12)
def f_12(x): return x
print(f_12(1))


# Def global assign
def f_13(x): return x
def change_13():
    global f_13
    f_13 = lambda x: x * 10
print(f_13(2))
change_13()
print(f_13(2))


# Del twice def
def f_14(): return 1
def f_14(): return 2
print(f_14())
del f_14
def f_14(): return 3
print(f_14())


# Del not in branch
def f_15(): return 1
if len(sys.argv) > 5:
    del f_15
print(f_15())


# Value of twice
def f_16(): return 1
g_16 = f_16
def f_16(): return 2
print(g_16(), f_16(), g_16 is f_16, f_16.__name__, g_16.__qualname__)


# Namedtuple twice
P_17 = namedtuple("P", "x")
p_17 = P_17(1)
P_17 = namedtuple("P", "x y")
print(p_17, P_17(1, 2))


# Repr fn
def f_18(): pass
def f_18(): pass
print(repr(f_18).split(" at ")[0])


# Closure uses later version
def outer_19():
    def f(): return 1
    def g(): return f()
    a = g()
    def f(): return 2
    return a, g()
print(outer_19())


# Dup function in function used by nested
def outer_20():
    class P:
        v = 1
    def get(): return P.v
    a = get()
    class P:
        v = 2
    return a, get()
print(outer_20())


# Typing overload like
def f_21(a): return a
def f_21(a, b): return a + b
print(f_21(1, 2))


# Class then assign
class A_22:
    def f(self): return 1
a_22 = A_22()
print(a_22.f())
A_22 = 5
print(A_22, a_22.f())


# Assign then class
A_23 = 5
print(A_23)
class A_23:
    def f(self): return 1
print(A_23().f())


# Class and asyncio
def f_24():
    if 1:
        class run:
            def g(self): return "class"
        print(run().g())
    from asyncio import run
    async def main(): return 3
    return run(main())
print(f_24())


# Function then class
def A_25(): return 1
print(A_25())
class A_25:
    def f(self): return 2
print(A_25().f())
