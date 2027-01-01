from __future__ import annotations
import copy, heapq, operator
from dataclasses import dataclass
from fractions import Fraction
from contextlib import contextmanager, suppress
from typing import Protocol, TypeVar, Generic, TypedDict
from collections.abc import Callable, Iterator
T = TypeVar("T")
type Pair[A] = tuple[A, A]
class Shape(Protocol):
    def area(self) -> float: ...
@dataclass
class Square:
    side: float
    def area(self) -> float: return self.side ** 2
@dataclass
class Circle:
    r: float
    def area(self) -> float: return 3 * self.r ** 2
class Box(Generic[T]):
    def __init__(self, item: T): self.item = item
    def get(self) -> T: return self.item
class Stack[U]:
    def __init__(self) -> None: self.items: list[U] = []
    def push(self, x: U) -> None: self.items.append(x)
def describe(shape: Square | Circle | None) -> str:
    match shape:
        case Square(side=s) if s > 2: return f"big {s}"
        case Square(s): return f"square {s}"
        case Circle(r=r): return f"circle {r}"
        case None: return "none"
for s in [Square(1.0), Square(3.0), Circle(2.0), None]: print(describe(s), describe(copy.deepcopy(s)))
def total(shapes: list[Square]) -> float: return sum([s.area() for s in shapes])
print(total([Square(1.0), Square(2.0)]), Box[int](3).get(), copy.copy(Box("a")).get())
st = Stack[int](); st.push(4); print(copy.deepcopy(st).items)
import sys
if len(sys.argv) < 100:
    def pick(x): return x * 2
    class Local: kind = "a"
else:
    def pick(x): return x * 3
    class Local: kind = "b"
print(pick(4), Local.kind)
try:
    from math import cbrt
except ImportError:
    def cbrt(x): return 0
def push(h, x): heapq.heappush(h, x)
h: list[int] = []
for x in [3, 1, 2]: push(h, x)
print(h)
@contextmanager
def tag(name: str) -> Iterator[str]:
    print("<", name); yield name; print(">", name)
with tag("a") as a:
    match a:
        case "a" | "b" as got: print("got", got)
        case _: print("no")
with suppress(KeyError):
    def inner(): raise KeyError("x")
    inner()
def num(x: int | Fraction) -> str:
    match x:
        case 0: return "zero"
        case int(): return "int"
        case Fraction(numerator=1): return "one over"
        case Fraction(): return "fraction"
print(num(0), num(5), num(Fraction(1, 3)), num(Fraction(2, 3)))
class P(TypedDict):
    x: int
p: P = {"x": 1}
q = copy.deepcopy(p); q["x"] = 2
match q:
    case {"x": v}: print(v, p)
match (1, [2, 3]):
    case (a1, [b1, *rest]): print(a1, b1, rest)
