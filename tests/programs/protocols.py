from abc import abstractmethod
from typing import Protocol, TypeVar, runtime_checkable

T = TypeVar("T", covariant=True)


class Shape(Protocol):
    name: str

    def area(self) -> float: ...

    def describe(self) -> str:
        return f"{self.name} with {self.area()}"


@runtime_checkable
class Closable(Protocol):
    def shut(self) -> None: ...


@runtime_checkable
class Named(Protocol):
    name: str


@runtime_checkable
class Both(Closable, Named, Protocol):
    pass


class Source(Protocol[T]):
    @abstractmethod
    def read(self) -> T: ...


class Square:
    def __init__(self, side):
        self.name = "square"
        self.side = side

    def area(self):
        return self.side ** 2


class Circle(Shape):
    def __init__(self, r):
        self.name = "circle"
        self.r = r

    def area(self):
        return self.r * 3


class Door:
    def shut(self):
        print("shut")


class NamedDoor(Door):
    name = "front"


class Text(Source[str]):
    def read(self):
        return "text"


class Broken(Source[int]):
    pass


def total(shapes: list[Shape]) -> float:
    return sum(shape.area() for shape in shapes)


print(total([Square(2), Circle(1)]), Circle(2).describe(), Text().read())
for thing in [Square(1), Circle(1), Door(), NamedDoor()]:
    print(type(thing).__name__, isinstance(thing, Closable), isinstance(thing, Named), isinstance(thing, Both), isinstance(thing, Door))


def close(thing):
    if isinstance(thing, Closable):
        thing.shut()
    else:
        print("nothing to shut")


close(Door())
close(Square(1))
close(3)
close("text")
for make in (lambda: Shape(), lambda: Broken(), lambda: Source()):
    try:
        make()
    except TypeError as e:
        print(e)
