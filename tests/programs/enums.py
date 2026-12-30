from enum import Enum, IntEnum, auto, unique, Flag, StrEnum
class Color(Enum):
    RED = 1
    GREEN = 2
    BLUE = auto()
    CRIMSON = 1
    def nice(self):
        return self.name.title()
    @classmethod
    def default(cls):
        return cls.GREEN
print(Color.RED, repr(Color.GREEN), Color.BLUE.value, Color.RED.name, Color.CRIMSON, Color.CRIMSON is Color.RED)
for c in Color:
    print(c, c.nice(), end=" ")
print(len(Color), list(Color), [c.value for c in Color], Color(2), Color["BLUE"], Color.default())
print(Color.RED == Color.RED, Color.RED != Color.BLUE, Color.RED == 1, Color.RED in Color, {Color.RED: "r"}[Color(1)], f"{Color.RED} {Color.RED!r:>20}")
try:
    Color(7)
except ValueError as e:
    print(e)
try:
    Color["X"]
except KeyError as e:
    print(e)
class P(IntEnum):
    LOW = 1
    HIGH = 10
print(P.LOW, repr(P.LOW), P.LOW < P.HIGH, P.HIGH + 1, 1 + P.HIGH, P.LOW == 1, sorted([P.HIGH, P.LOW]), max(P), int(P.HIGH), [0, 5][P.LOW], f"{P.HIGH:04d}", isinstance(P.LOW, int), sum(P))
class Planet(Enum):
    EARTH = (5.97, 6.37)
    MARS = (0.64, 3.39)
    def __init__(self, mass, radius):
        self.mass = mass
        self.radius = radius
    @property
    def density(self):
        return round(self.mass / self.radius ** 3, 5)
for p in Planet:
    print(p.name, p.value, p.mass, p.density)
class Perm(Flag):
    R = auto()
    W = auto()
    X = auto()
    RW = R | W
a = Perm.R | Perm.X
print(a, repr(a), Perm.R in a, Perm.W in a, Perm.RW, Perm.R | Perm.W, bool(a & Perm.W), a & Perm.W, ~Perm.R, list(Perm), a == Perm(5), [x.name for x in a])
class S(StrEnum):
    A = auto()
    B = "bee"
print(S.A, repr(S.B), S.A == "a", S.B + "s", S("bee"), f"{S.A:>3}", isinstance(S.A, str))
class M(str, Enum):
    ON = "on"
print(M.ON, M.ON == "on", M.ON.value, {"on": 1}.get("on"), M("on") is M.ON)
def f(c: Color) -> str:
    if c is Color.RED:
        return "stop"
    elif c == Color.GREEN:
        return "go"
    return "?"
print(f(Color.RED), f(Color.GREEN), f(Color.BLUE), type(Color.RED), isinstance(Color.RED, Color), isinstance(Color.RED, Enum), hash(Color.RED) == hash(Color.RED))
