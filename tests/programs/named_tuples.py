# namedtuple, NamedTuple and classes that derive from them.
from collections import namedtuple
import collections
from typing import NamedTuple
Point = namedtuple("Point", "x y")
Color = namedtuple("Color", ["name", "code"], defaults=[0])
P3 = collections.namedtuple("P3", "x, y, z")
p = Point(1, 2)
print(p, p.x, p.y, p[0], p[-1], len(p), Point(y=5, x=6), Color("red"), Color("blue", 3), repr(P3(1, 2.5, "a")))
x, y = p
print(x + y, p == Point(1, 2), p == (1, 2), (1, 2) == p, p != Point(2, 2), p < Point(1, 3), p + (3,), p * 2, 2 in p, p[:1])
print(Point._fields, p._replace(x=10), p._asdict(), Point._make([7, 8]), p.count(1), p.index(2), isinstance(p, tuple), isinstance(p, Point))
points = [Point(3, 1), Point(1, 2), Point(1, 1)]
for a, b in points: print(a, b, end=";")
for i, (a, b) in enumerate(points): print(i, a, b, end=";")
print()
print(sorted(points), max(points), min(points, key=lambda q: q.y), sum(q.x for q in points), [a * b for a, b in points if a > 1], {a: b for a, b in points})
print({Point(1, 2): "a"}[Point(1, 2)], len({Point(1, 2), Point(1, 2), p}), p in points, points.index(p), tuple(p), list(p), sum(p), max(p), "%d-%d" % p, "{}/{}".format(*p), f"{p}")
class Employee(NamedTuple):
    name: str
    age: int = 30
    tags: list[str] = []
    def older(self, n):
        return self._replace(age=self.age + n)
    @property
    def initial(self): return self.name[0]
e = Employee("Ann", 30, ["q"])
print(e, e.older(5), e.initial, Employee("Bob", 5, ["x"]), Employee._fields)
class Vec(namedtuple("Vec", "x y")):
    def __add__(self, other): return Vec(self.x + other.x, self.y + other.y)
    def norm(self): return (self.x ** 2 + self.y ** 2) ** 0.5
    def __str__(self): return f"<{self.x}, {self.y}>"
v = Vec(3, 4)
print(v + Vec(1, 1), v.norm(), repr(v), [v], v[1], v == (3, 4))
def dist(a, b): return abs(a.x - b.x) + abs(a.y - b.y)
print(dist(p, v), *p)
One = namedtuple("One", "a"); (q,) = One(5); print(One(5), q, One(5) == (5,), hash(One(5)) == hash((5,)))
Odd = namedtuple("Odd", "class x x", rename=True); print(Odd(1, 2, 3))
d = {"x": 1, "y": 2}; print(Point(**d), Point(*[4, 5]) if False else "")
grouped = {}
for r in [Color("a", 1), Color("b", 2), Color("a", 3)]: grouped.setdefault(r.name, []).append(r)
print(grouped, [n for n, _ in sorted(grouped.items())])
try: print({e: 1})
except TypeError as error: print("TypeError")
best = None
for r in points:
    if best is None or r > best: best = r
print(best); bx, by = best; print(bx, by)
for (a, b), c in zip(points, "abc"): print(a, b, c, end=" ")
print()
