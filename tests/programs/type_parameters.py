# Type parameters of functions and classes, and the statement `type`.
from typing import Callable


def first[T](items: list[T]) -> T:
    return items[0]


def pair[A, B](a: A, b: B) -> tuple[A, B]:
    return a, b


def apply[**P, R](f: Callable[P, R], *args: P.args, **kwargs: P.kwargs) -> R:
    return f(*args)


def total[*Ts](*args: *Ts) -> int:
    return len(args)


def largest[T: (int, float, str)](items: list[T]) -> T:
    return max(items)


def default[T: int = int](value: T = 3) -> T:
    return value


print(first([1, 2]), first(["a"]), pair(1, "x"), apply(pow, 2, 5), total(1, "b", None))
print(largest([3, 1]), largest(["a", "c"]), default(), default(7))


class Box[T]:
    def __init__(self, value: T) -> None:
        self.value = value
        self.old: list[T] = []

    def set(self, value: T) -> None:
        self.old.append(self.value)
        self.value = value

    def map[U](self, f: Callable[[T], U]) -> "Box[U]":
        return Box(f(self.value))

    @classmethod
    def of(cls, value: T) -> "Box[T]":
        return cls(value)

    def __repr__(self) -> str:
        return f"Box({self.value!r})"


class Named[T](Box[T]):
    def __init__(self, name: str, value: T):
        super().__init__(value)
        self.name = name


box = Box[int](1)
box.set(5)
print(box, box.old, box.map(lambda x: x + 1), Box[int].of(3), Named[int]("n", 4).name)
print(isinstance(box, Box), type(box).__name__, isinstance(Named("a", 2), Box))

type Pair = tuple[int, int]
type Pairs[T] = list[tuple[T, T]]
type Tree = dict[str, Tree] | None

pairs: Pairs[int] = []
print(pairs)
pairs.append((1, 2))


def swap(p: Pair) -> Pair:
    a, b = p
    return b, a


print([swap(p) for p in pairs])


def outer[T](items: list[T]) -> list[T]:
    found: list[T] = []

    def inner(item: T) -> None:
        found.append(item)

    for item in items:
        inner(item)
    return found


print(outer([1, 2, 3]))

# It is also an ordinary name.
def ordinary(type):
    print(type)
    type = [1, 2]
    print(type[0])


ordinary("kind")
