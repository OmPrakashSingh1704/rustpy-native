# Functions and classes in if, try, with and loops
import asyncio
import sys
from enum import Enum
from functools import lru_cache


# Issue
try:
    from math import cbrt
except ImportError:
    def cbrt(x):
        return x ** (1 / 3)
print(round(cbrt(27), 6))


# If else
if len(sys.argv) > 5:
    def f_2(x): return x + 1
else:
    def f_2(x): return x + 2
print(f_2(1))
def g_2(): return f_2(5)
print(g_2(), f_2.__name__)


# If only
if len(sys.argv) > 0:
    def f_3(x): return x + 1
print(f_3(1))


# Recursion
if len(sys.argv) > 5:
    def f_4(n): return 0
else:
    def f_4(n): return 1 if n < 2 else n * f_4(n - 1)
print(f_4(5))


# Try def
try:
    def f_5(): return 1
    print(f_5())
    1 // 0
    def f_5(): return 2
except ZeroDivisionError:
    print(f_5())
print(f_5())


# Try except def
try:
    x_6 = 1 // 0
except ZeroDivisionError:
    def f_6(a, b=2): return a + b
else:
    def f_6(a, b=3): return a + b
print(f_6(1), f_6(1, b=5))


# Loop
fs_7 = []
for i_7 in range(3):
    def f_7(x): return x * i_7
    fs_7.append(f_7)
print([g(10) for g in fs_7], f_7(2))


# Loop default
fs_8 = []
for i_8 in range(3):
    def f_8(x, k=i_8): return x * k
    fs_8.append(f_8)
print([g(10) for g in fs_8], f_8(2))


# While
n_9 = 0
while n_9 < 3:
    def step_9(a): return a + 1
    n_9 = step_9(n_9)
print(n_9, step_9(5))


# Class if
if len(sys.argv) > 5:
    class A_10:
        kind = "a"
        def f(self): return 1
else:
    class A_10:
        kind = "b"
        def f(self): return 2
a_10 = A_10()
print(a_10.f(), a_10.kind, A_10.kind, type(a_10).__name__, a_10.__class__.__name__)


# Class if one
if len(sys.argv) > 0:
    class A_11:
        def __init__(self, x): self.x = x
        def __repr__(self): return f"A({self.x})"
        class B:
            y = 3
    print(A_11(3), A_11.B.y)
    class C_11(A_11):
        pass
    print(C_11(4))


# Class if used after
if len(sys.argv) > 0:
    class A_12:
        def __init__(self, x): self.x = x
    def make_12(): return A_12(7)
    print(make_12().x)
print(A_12(3).x)


# Enum in if
if len(sys.argv) > 0:
    class Color_13(Enum):
        RED = 1
        BLUE = 2
    print(Color_13.RED, Color_13(2), [c.name for c in Color_13])


# Function blocks
def outer_14(flag):
    if flag:
        def f(): return "yes"
    else:
        def f(): return "no"
    return f()
print(outer_14(True), outer_14(False))


# Function class blocks
def outer_15(flag):
    if flag:
        class A:
            def n(self): return "yes"
        return A().n()
    class B:
        def n(self): return "no"
    return B().n()
print(outer_15(True), outer_15(False))


# Function class either
def outer_16(flag):
    if flag:
        class A:
            def n(self): return 1
    else:
        class A:
            def n(self): return 2
    return A().n()
print(outer_16(True), outer_16(False))


# Function class unset
def outer_17(flag):
    if flag:
        class A:
            def n(self): return 1
    return A().n()
print(outer_17(True))
try:
    outer_17(False)
except UnboundLocalError:
    print("unbound")


# Nested if
if len(sys.argv) > 0:
    if len(sys.argv) > 5:
        def f_18(): return 1
    else:
        def f_18(): return 2
else:
    def f_18(): return 3
print(f_18())


# Different results
if len(sys.argv) > 5:
    def f_19(a): return "text"
else:
    def f_19(a): return 5
print(f_19(1))


# Attributes
if len(sys.argv) > 0:
    def f_20():
        f_20.calls += 1
        return f_20.calls
    f_20.calls = 0
    f_20()
print(f_20(), f_20.calls)


# Generator
if len(sys.argv) > 0:
    def g_21(n):
        for i in range(n): yield i
else:
    def g_21(n): yield 5
print(list(g_21(3)))


# Exceptions
if len(sys.argv) > 0:
    class MyError_22(Exception): pass
try:
    raise MyError_22("x")
except MyError_22 as e:
    print("caught", e, type(e).__name__)


# Exceptions either
if len(sys.argv) > 5:
    class MyError_23(Exception): pass
else:
    class MyError_23(ValueError): pass
try:
    raise MyError_23("x")
except ValueError as e:
    print("caught", e, type(e).__name__)


# Decorated in if
def d_24(f):
    return lambda x: f(x) + 100
if len(sys.argv) > 0:
    @d_24
    def f_24(x): return x
print(f_24(1))


# Cached in if
if len(sys.argv) > 0:
    @lru_cache(maxsize=None)
    def fib_25(n): return n if n < 2 else fib_25(n - 1) + fib_25(n - 2)
print(fib_25(50))


# Annotation
if len(sys.argv) > 0:
    class A_26: 
        v = 1
def f_26(a: A_26) -> "A": return a
print(f_26(A_26()).v)


# Isinstance either
if len(sys.argv) > 5:
    class A_27: pass
else:
    class A_27: pass
a_27 = A_27()
print(isinstance(a_27, A_27))


# Class attr order
def v_28(s):
    print("make", s)
    return s
print("a")
if len(sys.argv) > 0:
    class A_28:
        x = v_28("x")
    print("b")
print(A_28.x)


# Method default in if
if len(sys.argv) > 0:
    n_29 = 5
    class A_29:
        def f(self, k=n_29): return k
    n_29 = 6
    print(A_29().f())
    def g_29(k=n_29): return k
    n_29 = 7
    print(g_29())


# Loop class
made_30 = []
for i_30 in range(2):
    class A_30:
        def __init__(self): self.i = i_30
    made_30.append(A_30())
print([a.i for a in made_30])


# Async in if
if len(sys.argv) > 0:
    async def f_31():
        await asyncio.sleep(0)
        return 4
print(asyncio.run(f_31()))


# Finally
try:
    pass
finally:
    def f_32(): return 1
print(f_32())


# Version check
if sys.version_info >= (3, 9):
    def f_33(): return "new"
else:
    def f_33(): return "old"
print(f_33())


# Methods of versions
if len(sys.argv) > 0:
    class Shape_34:
        sides = 0
        @classmethod
        def make(cls): return cls()
        @property
        def area(self): return 12
        @staticmethod
        def helper(): return "h"
        def name(self): return type(self).__name__
class Square_34(Shape_34):
    sides = 4
    def name(self): return "sq " + super().name()
s_34 = Square_34.make()
print(s_34.area, s_34.sides, s_34.name(), Shape_34.helper(), Shape_34.make.__name__, s_34.name.__qualname__ if False else "")


# Super and repr
def outer_35(flag):
    if flag:
        class E(Exception):
            def __str__(self): return "one"
    else:
        class E(Exception):
            def __str__(self): return "two"
    try:
        raise E()
    except E as e:
        return str(e)
print(outer_35(True), outer_35(False))


# Mutual
if len(sys.argv) > 0:
    def even_36(n): return n == 0 or odd_36(n - 1)
    def odd_36(n): return n != 0 and even_36(n - 1)
print(even_36(10), odd_36(7))


# Annotations either
if len(sys.argv) > 5:
    class A_37:
        v = 1
else:
    class A_37:
        v = 2
def f_37(a: A_37) -> int: return a.v
def g_37(x: "list[A]" = []) -> None: return None
print(f_37(A_37()), g_37())


# Class in with and loop
for k_38 in range(2):
    class T_38:
        z = k_38
    print(T_38.z, T_38().z)
print(T_38.z)


# While else
while False:
    pass
else:
    def f_39(): return "else"
print(f_39())


# Match name in comprehension
if len(sys.argv) > 5:
    def f_40(x): return x
else:
    def f_40(x): return -x
print([f_40(i) for i in range(3)], list(map(f_40, [1, 2])), sorted([3, 1], key=f_40))


# Subclass unset
if len(sys.argv) > 5:
    class A_41: pass
try:
    class B_41(A_41): pass
    print("made")
except NameError:
    print("no base")


# Subclass in function
def outer_42(flag):
    if flag:
        class A:
            def f(self): return 5
    class B(A): pass
    return B().f()
print(outer_42(True))
try:
    outer_42(False)
except UnboundLocalError:
    print("no base")


# Exception base in if
if len(sys.argv) > 0:
    class Base_43(Exception): pass
class Sub_43(Base_43): pass
try:
    raise Sub_43("s")
except Base_43 as e:
    print(type(e).__name__, e)
