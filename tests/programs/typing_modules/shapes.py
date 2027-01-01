from __future__ import annotations
from typing import TYPE_CHECKING, Callable, Generic, NewType, Protocol, TypedDict, TypeVar, cast, runtime_checkable
if TYPE_CHECKING:
    from main import Thing
print("shapes runs")
T = TypeVar("T")
class Item:
    def __init__(self, n): self.n = n
    def __repr__(self): return f"Item({self.n})"
Items = list[Item]
Handler = Callable[[int], int]
Key = NewType("Key", int)
Either = int | str
type Row[A] = tuple[A, Item]
class Point(TypedDict):
    x: int
    at: Item
class Box(Generic[T]):
    def __init__(self, v: T): self.v = v
@runtime_checkable
class Sized2(Protocol):
    def size(self) -> int: ...
def use(t: Thing) -> int: return t.size()
