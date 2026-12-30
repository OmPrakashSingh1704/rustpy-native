# Named tuples, re, stars, slices and local classes used together.
from collections import namedtuple, Counter
import re
P = namedtuple("P", "x y")
Q = namedtuple("Q", "x y")


def f(*a): return a


def g(a, b=0, *c): return (a, b, c)


p = P(1, 2)
print(p[0:1], p[slice(0, 2)], P(1, 2) == Q(1, 2), p == (1, 2), [*p, 3], f(*p), g(*p, 5), (*p, *p), {**p._asdict(), "z": 3})
a, b = p
print(a, b, max(*p), list(zip(*[p, P(3, 4)])), {**Counter("aab")}["a"])
row = P(*map(int, re.findall(r"\d+", "10 x 20")))
print(row, row < (11, 0), p == None)


def word_kinds(text):
    class Kind:
        def __init__(self, name): self.name = name
        def __repr__(self): return self.name
        def __add__(self, other): return NotImplemented if isinstance(other, int) else Kind(self.name + other.name)
    kinds = [Kind(m.group("w") or "") for m in re.finditer(r"(?P<w>[a-z]+)", text)]
    kinds[0:1] = [kinds[0] + kinds[1]]
    return kinds


print(word_kinds("ab cd ef"))
