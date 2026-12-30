from abc import ABC, abstractmethod
import functools
from functools import reduce, partial, total_ordering, cmp_to_key

class Shape(ABC):
    def __init__(self, name):
        self.name = name
    @abstractmethod
    def area(self) -> float:
        pass
    @property
    @abstractmethod
    def sides(self):
        ...
    def show(self):
        return f"{self.name} {self.area()} {self.sides}"
class Square(Shape):
    def __init__(self, a):
        super().__init__("square")
        self.a = a
    def area(self):
        return self.a ** 2
    @property
    def sides(self):
        return 4
print(Square(2).show())
try:
    Shape("x")
except TypeError as e:
    print(e)
class Half(Shape):
    def area(self):
        return 1
try:
    print(Half("h"))
except TypeError as e:
    print(e)
print(reduce(lambda a, b: a + b, [1, 2, 3]), reduce(lambda a, b: a * b, [1, 2, 3], 10), functools.reduce(max, [3, 9, 2]), reduce(lambda s, x: s + str(x), [1, 2], ""))
try:
    empty: list[int] = []
    reduce(lambda a, b: a + b, empty)
except TypeError as e:
    print(e)
@total_ordering
class N:
    def __init__(self, n):
        self.n = n
    def __eq__(self, o):
        return self.n == o.n
    def __lt__(self, o):
        return self.n < o.n
print(N(1) <= N(1), N(2) > N(1), N(1) >= N(2), max([N(1), N(5)]).n)
print([x for x in sorted([3, 1, 2], key=cmp_to_key(lambda a, b: b - a))])
def power(b, e):
    return b ** e
print(partial(power, 2)(5), partial(power, e=3)(2))

def f(a, b, c=0): return a * 100 + b * 10 + c
g = partial(f, 1)
print(g(2), g(2, 3), partial(f, 1, 2)(3), partial(f, c=9)(1, 2), partial(g, 5)())
def c(a, b): return (a > b) - (a < b)
print(sorted(["b", "a"], key=cmp_to_key(c)), max([1, 5, 2], key=cmp_to_key(c)))
xs = [(1, 2), (0, 5)]
xs.sort(key=cmp_to_key(lambda a, b: a[1] - b[1]), reverse=True)
print(xs)

@total_ordering
class V:
    def __init__(s, a): s.a = a
    def __eq__(s, o):
        if not isinstance(o, V): return NotImplemented
        return s.a == o.a
    def __gt__(s, o):
        if not isinstance(o, V): return NotImplemented
        return s.a > o.a
print(V(1) < V(2), V(1) >= V(1), V(3) <= V(2), sorted([V(3), V(1)])[0].a)
try:
    V(1) < 3
except TypeError as e: print(e)
