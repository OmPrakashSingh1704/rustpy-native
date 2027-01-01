# Comparing objects, tuples that hold them, and other values.
from collections import namedtuple
T = namedtuple("T", "a b")
class A:
    def __init__(self, x): self.x = x
    def __eq__(self, o):
        if isinstance(o, A): return self.x == o.x
        return NotImplemented
def f(x, y): return (x == y, x != y, y == x)
vals = [3, "a", T(1, 2), A(1), [A(1)], 2.5]
for v1 in vals: print(f(v1, 3), f(v1, "a"), f(v1, A(1)), f(v1, None), f(v1, T(1, 2)), f(v1, [A(1)]))
for v2 in [3, (1, 2), "x"]: print(f(v2, T(1, 2)))
for v3 in [3, T(1, 2), None]: print(f(v3, (1, 2)), f(v3, (1, 3)), f(v3, None))
print(f((A(1), 2), (A(1), 2)), f([A(1)], [A(2)]))
for v4 in [(A(1), 2), {A: 1}.get(3), 4]: print(f(v4, (A(1), 2)), f(v4, 4))
def g(x):
    match x:
        case "a" | 5: return "lit"
        case T(a, 2): return a
        case A(x=1): return "A"
        case (1, b): return b
    return None
print(g("a"), g(T(7, 2)), g(T(1, 3)), g(A(1)), g(A(2)), [g(v) for v in vals])

class Plain: pass
def is_any(x): return isinstance(x, object)
for w in [Plain(), None]: print(is_any(w))
def kept(x):
    if isinstance(x, object): return x
print(kept(None), isinstance(None, object), isinstance(len("a"), object))

def half(x): return x == 2.5
class Shown:
    def __init__(self, v): self.v = v
    def __repr__(self): return "shown"
print([half(u) for u in [A(1), Shown(2)]], [half(u) for u in [(A(1), 2), A(1), 2.5]])
