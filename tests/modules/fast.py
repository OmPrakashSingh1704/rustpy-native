"""Functions of all kinds, which `tests/modules.py` calls compiled and from CPython."""
import json
import math
import sys
from dataclasses import dataclass

import shapes

calls = 0
OPTIONS = {"scale": 2}


class TooSmall(ValueError):
    pass


def total(xs: list[float]) -> float:
    """Adds all numbers."""
    result = 0.0
    for x in xs:
        result += x
    return result


def fib(n: int) -> int:
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a


def greet(name: str, times: int = 2, *, mark: str = "!") -> str:
    return " ".join([f"hé {name}{mark}"] * times)


def count() -> int:
    global calls
    calls += 1
    return calls


def nested(d: dict[str, list[tuple[int, float]]], keep: set[int] | None = None) -> dict:
    return {k: [(a, b * 2) for a, b in v if keep is None or a in keep] for k, v in d.items()}


def check(n: int):
    if n < 0:
        raise TooSmall("n is", n)
    if n == 0:
        return {"y": 1}["x"]
    return [1, "a", None, 2.5, (n, True), {n}, b"\x00\xff", frozenset([1])]


def either(x: int | str | list[int] | None) -> str:
    return f"{x!r}"


def grown(xs: list[int] = [], more: dict[str, int] = {}) -> tuple[int, int]:
    xs.append(1)
    return len(xs), len(more)


def say(x: str):
    print("say", x)
    print(math.sqrt(2.0))


def deep(n: int) -> int:
    return 0 if n == 0 else 1 + deep(n - 1)


def posonly(a: int, /, b: float = -1.5, c: str = "q\"é") -> tuple[int, float, str]:
    return a, b, c


@dataclass
class Point:
    x: int


def point(x: int):
    return Point(x)


def move(p: Point) -> int:
    return p.x


def area(sides: tuple[float, ...]) -> float:
    return shapes.area(*sides)


def read(text: str):
    return json.loads(text)


def squares(n: int):
    yield n * n


def stop(code: int):
    sys.exit(code)


def missing(path: str) -> str:
    with open(path) as f:
        return f.read()


def decode(data: bytes) -> str:
    return data.decode("ascii")


async def later(x: int) -> int:
    return x


def untyped(x):
    return x


def variadic(*xs: int):
    return xs


def _hidden(x: int):
    return x


if __name__ == "__main__":
    print("never")


print("loaded", __name__)
