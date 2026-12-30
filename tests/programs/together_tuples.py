# Named tuples with methods of their own, and compared with other objects.
from typing import NamedTuple
import re


class Item(NamedTuple):
    name: str
    price: float = 1.5

    def __getitem__(self, i): return ("item", i)


class Pt(NamedTuple):
    x: int
    y: int

    def __add__(self, o):
        if not isinstance(o, Pt): return NotImplemented
        return Pt(self.x + o.x, self.y + o.y)


it = Item("pen")
print(it, it[0], it[1:2], len(it), [*it])
p = Pt(1, 2) + Pt(3, 4)
print(p, p == None, p[slice(1)], p[::-1], max(*p), min(*p))
try: print(p + (1,))
except TypeError as e: print("TypeError")
points = [Pt(3, 1), Pt(1, 2)]
points[1:] = [Pt(0, 0), Pt(5, 5)]
xs, ys = zip(*points)
print(xs, ys, sorted(points), sum(xs, 0))
a, b = map(int, re.split(r"\s*,\s*", "4 , 5"))
print(a, b)


class Vec:
    def __init__(self, x, y): self.x, self.y = x, y
    def __eq__(self, o): return self.x == o.x


class Plain:
    def __init__(self): self.x, self.y = 4, 6


print(p == Vec(4, 0), p != Vec(5, 0), Vec(4, 1) == p, p == Plain(), p != None, None == p, p in [None, p])


def find(ps, x):
    for q in ps:
        if q.x == x: return q
    return None


print(find(points, 0) == None, find(points, 9) == None, find(points, 9) != p, find(points, 3) == Pt(3, 1))
