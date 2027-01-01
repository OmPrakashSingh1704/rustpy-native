# Tuples and lists of different lengths in one variable.
from collections import namedtuple
T = namedtuple("T", "a b")
class L:
    def __init__(self, v): self.v = v
    def __repr__(self): return "L"
def f(x):
    match x:
        case 2.5: return "f"
        case [a, b, "c"]: return a
        case [a, b, *c, 4]: return c
        case [1]: return "one"
        case "x" | 5: return "x"
        case (1, b): return b
        case [_]: return "single"
    return "no"
for v in [[1, 2, "c"], (1, 2), [1, 2, 3, 4], [1], 2.5, L(1), (5, 6)]: print(f(v))
print(f(T(1, 2)), f(T(2, 2)), f((1, 2, "c")), f((1, 2, 3, 4)), f((1, 2, 4)), f([1, 2]), f((9,)), f(L(2)), f(()), f((L(1),)), f([L(1), 3]))
def g(x):
    h = lambda: x
    match x:
        case [a, b, c]: return h
        case [1, b]: return b
    return h()
print([g(v) for v in [(1, 2), [1, 3], 4]])
