# A variable that gets an object or None, and has values of other types elsewhere.
from collections import namedtuple
T = namedtuple('T', 'a b')
class A:
    def hi(self): return "hi"
def f(v):
    v = v
    if v: return type(v).__name__
    return "none"
for v in [1, None]: print(f(v))
for v in [A(), None]: print(f(v))
def g(n):
    v = A()
    r = v.hi()
    v = n
    return r, v
print(g(3), g("a"))
def h(n):
    v = n
    if isinstance(v, (int, str)): del v; return "gone"
    return "kept"
print(h(1), h([1]), h("s"))
def first(x):
    v = x
    if v: return f"c1 {v!r}"
    if x is not None:
        v = x[0]
        return f"c2 {v!r}"
print(first(None))
print(first(T('a', True)))
def true(x):
    v = x
    if v: return "c1"
    v = 1
    return v
print(true(None))
print(true(A()))
def empty(x):
    v = x
    if v is None: return "c1"
    v = 1
    return v
print(empty(None))
print(empty(A()))
