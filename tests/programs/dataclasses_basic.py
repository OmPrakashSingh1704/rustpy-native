from dataclasses import dataclass, field, asdict, astuple, replace, fields
import dataclasses
@dataclass
class Point:
    x: int
    y: int = 0
    def norm(self):
        return self.x ** 2 + self.y ** 2
p = Point(3, 4)
print(p, p.norm(), p == Point(3, 4), p != Point(3), p == 5, p == (3, 4))
p.x = 10
print(p, Point(y=1, x=2))
@dataclass
class Item:
    name: str
    price: float = 1.5
    tags: list[str] = field(default_factory=list)
    data: dict = field(default_factory=lambda: {"a": 1}, repr=False)
    at: Point = field(default_factory=lambda: Point(1, 2))
a, b = Item("a"), Item("b", tags=["x"])
a.tags.append("t")
print(a, b, a == b, a.data, b.at.y)
print(asdict(a), astuple(b), asdict(Point(1, 2)))
@dataclass(frozen=True, order=True)
class V:
    major: int
    minor: int = 0
    note: str = field(default="", compare=False)
vs = [V(1, 2), V(1), V(0, 9, "n")]
print(sorted(vs), max(vs), V(1) < V(1, 1), V(1, 0, "a") == V(1), {V(1): "one"}[V(1)], len({V(1), V(1, 0, "z")}))
try:
    vs[0].major = 5
except dataclasses.FrozenInstanceError as e:
    print("frozen", e)
try:
    vs[0].major += 5
except AttributeError as e:
    print("frozen", e)
print(replace(vs[0], minor=7), dataclasses.replace(p, y=0), [f.name for f in fields(V)], [f.name for f in fields(p)])
@dataclass
class Base:
    a: int
    b: int = 2
@dataclass
class Derived(Base):
    c: list = field(default_factory=list)
    b: int = 5
    total: int = field(init=False, default=0)
    def __post_init__(self):
        self.total = self.a + self.b
print(Derived(1), Derived(1, 3, [4]), Derived(1) == Base(1, 5), isinstance(Derived(1), Base))
@dataclass(frozen=True)
class F:
    a: float
    area: float = field(init=False)
    def __post_init__(self):
        object.__setattr__(self, "area", self.a * self.a)
print(F(2.0), hash(F(1.0)) == hash(F(1.0)))
