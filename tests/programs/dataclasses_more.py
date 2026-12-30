from __future__ import annotations
import enum, dataclasses
from dataclasses import dataclass, field
from typing import Optional
from enum import IntEnum
from dataclasses import FrozenInstanceError

class Level(enum.IntEnum):
    LOW = enum.auto()
    HIGH = enum.auto()
@dataclass
class Tree:
    value: int
    left: Optional[Tree] = None
    right: Tree | None = None
    level: Level = Level.LOW
t = Tree(1, Tree(2), Tree(3, level=Level.HIGH))
print(t)
class Shop:
    class Kind(enum.Enum):
        A = "a"
        B = "b"
    @dataclass
    class Item:
        n: int
        kind: str = "x"
    def make(self):
        return [Shop.Item(1), Shop.Kind.B, Shop.Kind("a")]
print(Shop().make(), [k.name for k in Shop.Kind])
def local():
    @dataclass(order=True)
    class P:
        x: int
        y: float = 2.5
    class E(enum.Enum):
        ONE = 1
        TWO = 2
    return P(1), P(1) < P(2), [e for e in E], E(2)
print(local())
@dataclass
class Emp:
    pass
print(Emp(), Emp() == Emp())
@dataclass(eq=False)
class NoEq:
    a: int
print(NoEq(1) == NoEq(1), NoEq(2))
@dataclass
class KW:
    a: int
    _: dataclasses.KW_ONLY
    b: int = 3
    c: str
print(KW(1, c="z"), KW(a=2, c="q", b=5))
@dataclass
class IV:
    a: int
    scale: dataclasses.InitVar[int] = 2
    r: int = field(init=False)
    def __post_init__(self, scale):
        self.r = self.a * scale
print(IV(3), IV(3, 5))
print(Level.HIGH in [Level.LOW], [Level.LOW, 2, Level.HIGH].count(2), {Level.LOW: 1}[1] if False else 0, Level["LOW"].value, Level(2) is Level.HIGH)
d = {k: 0 for k in Level}
d[Level.LOW] += 3
print(d, sorted(Level, reverse=True), list(reversed(Level)), min(Level), dict(zip(Level, "ab")))
for i, k in enumerate(Level): print(i, k)
print(Level.LOW.__class__.__name__ if False else type(Level.LOW).__name__)
@dataclass
class Box:
    items: list[int] = field(default_factory=list)
    def __len__(self): return len(self.items)
    def add(self, x): self.items.append(x); return self
print(len(Box().add(1)), Box(), Box([1]) == Box([1]))

class L(IntEnum):
    A = 1
    B = 2
print(sum(L), sum([L.B, L.B], 0) if False else 1)
@dataclass(frozen=True)
class P:
    x: int
    y: int = 0
    def moved(self, other):
        other.x = 5
p = P(1)
try:
    p.moved(P(2))
except FrozenInstanceError as e:
    print(e)
try:
    p.new = 3
except FrozenInstanceError as e:
    print(e)
class Q(P):
    def set(self):
        self.x = 9
try:
    Q(1).set()
except FrozenInstanceError as e:
    print(e)
print(Q(1), Q(1) == P(1), P(1) == P(1, 0), hash(P(1)) == hash(P(1)), {P(1), P(1)})
print(sorted([L.B, L.A]), L.A in L, 3 in L, 2 in L, 2 not in L)
