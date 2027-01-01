# The older way to write the same, with names from `typing`.
import typing
import typing as t
from collections import defaultdict, deque
from collections.abc import Callable, Iterable, Iterator, Mapping
from typing import Any, Final, Generic, Literal, NamedTuple, NewType, Optional, ParamSpec, TypeAlias, TypeVar, Union, cast
from typing import Annotated, ClassVar, final, overload

T = TypeVar("T")
K = TypeVar("K", bound="Base")
N = TypeVar("N", int, float)
V_co = TypeVar("V_co", covariant=True)
P = ParamSpec("P")
U = t.TypeVar("U")

Handler = Callable[[int], int]
Callback = Callable[..., Any]
Number = Union[int, float]
Maybe = Optional[int]
Short = int | str
Pairs = list[tuple[T, T]]
Table: TypeAlias = "dict[str, list[int]]"
Ints = list[int]
Anything = Any
Mode = Literal["r", "w"]
Positive = Annotated[int, max(0, 1)]
UserId = NewType("UserId", int)


class Base:
    limit: ClassVar[int] = 3


class Stack(Generic[T]):
    def __init__(self) -> None:
        self.items: list[T] = []

    def push(self, item: T) -> "Stack[T]":
        self.items.append(item)
        return self

    def pop(self) -> T:
        return self.items.pop()

    def __iter__(self) -> Iterator[T]:
        return iter(self.items)


class IntStack(Stack[int]):
    def total(self) -> int:
        return sum(self.items)


class Keyed(t.Generic[K, U]):
    def __init__(self, key, value):
        self.key, self.value = key, value


@final
class Point(NamedTuple):
    x: int
    y: Maybe = None


@overload
def double(x: int) -> int: ...
@overload
def double(x: str) -> str: ...
def double(x):
    return x * 2


def run(handler: Handler, value: int) -> int:
    return handler(value)


def call(f: Callable[P, T], *args: P.args) -> T:
    return f(*args)


def show(value: Short) -> str:
    if isinstance(value, Short):
        return f"{value} is short"
    return "no"


print(run(lambda x: x + 1, 2), call(len, "abc"), double(2), double("a"))
stack = Stack[int]()
print(stack.push(1).push(2).pop(), list(stack))
numbers = IntStack()
numbers.push(4).push(5)
print(numbers.total(), isinstance(numbers, Stack), Keyed[int, str](1, "a").value)

empty: Pairs[int] = []
print(empty, Ints(), Ints((1, 2)), list[int](), dict[str, int]())
queue = deque[int]([1, 2])
counts = defaultdict[str, int](int)
counts["a"] += 1
print(queue, dict(counts))

x = cast(int, 5) + 1
y = typing.cast("list[int]", [x])
z = t.cast(Callable[..., int], lambda: 4)()
print(x, y, z)

user = UserId(5)
print(user + 1, [UserId(n) for n in (1, 2)], list(map(UserId, [7, 8])))
users: dict[UserId, str] = {}
users[user] = "me"
print(users)

print(show(1), show("b"), isinstance(None, int | None), isinstance(2.5, Number), isinstance("a", Maybe), isinstance([1], list | tuple))
SIZE: Final = 10
LIMIT: Final[int] = 20
print(SIZE + LIMIT, Point(1), Base.limit)


def local(items):
    S = TypeVar("S")
    Local = dict[str, S]
    found: Local[int] = {}
    for item in items:
        found[item] = len(item)
    return found


print(local(["a", "bc"]))




def shadow(Handler, T):
    return Handler(T)


print(shadow(str, 5))
