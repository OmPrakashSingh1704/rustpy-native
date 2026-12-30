from dataclasses import dataclass, FrozenInstanceError
from enum import Enum, IntEnum
from functools import cached_property

@dataclass(frozen=True)
class A:
    xs: list
    d: dict[str, int]
a = A([1], {})
a.xs.append(2)
try:
    a.xs += [3]
except FrozenInstanceError as e: print(e)
print(a, a == A([1, 2, 3], {}))
try:
    print(hash(a))
except TypeError as e: print(e)
try:
    print({a: 1})
except TypeError as e: print(e)
class E(str, Enum):
    A = "a"
    B = "b"
print("-".join(E), "-".join([E.A]), "-".join(e for e in E), "x".join(e.value for e in E))
xs = []
print(",".join(xs), [xs])
def parts(): return []
print(",".join(parts()))

@dataclass(frozen=True)
class C:
    a: int
    @cached_property
    def dbl(self):
        print("calc")
        return self.a * 2
c = C(4)
print(c.dbl, c.dbl, c)
