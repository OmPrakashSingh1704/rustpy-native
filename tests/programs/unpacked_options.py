# print(..., **options), and dataclasses.replace() and _replace() with a dict.
import sys
from collections import namedtuple
from dataclasses import dataclass, replace

dash = {"sep": "-"}
print(1, "a", **dash)
print(**dash)
print(*[1, 2], 3, **dash, end="!\n")
print(1, 2, **{"sep": "+"})
print(1, 2, **{**dash, "end": "?\n"})
print(1, 2, **{"sep": None, "end": "!\n", "flush": True})
print(1, 2, file=sys.stdout, **dash)
for key in ["sep", "end"]:
    print("a", "b", **{key: "|\n"})


def log(*args, **kwargs):
    print("LOG", *args, **kwargs)


log(1, 2)
log(1, "b", sep="-")
log(3, sep="-", end="!\n", flush=True)
log(4, file=sys.stdout)
log(5, file=sys.stdout, sep="-", flush=True)
log(6, file=None, flush=False)


class Texts:
    def __init__(self):
        self.texts = []

    def write(self, text):
        self.texts.append(text)


texts = Texts()
print(1, 2, file=texts, **dash)
print(3, 4, **{"file": texts, "end": "."})
print("".join(texts.texts).split("\n"))


class Both:
    def __format__(self, spec):
        return "format"

    def __str__(self):
        return "str"


both = [Both(), Both()]
print(*both)
print(*both, Both(), **dash)
print(f"{both[0]}")


def attempt(f):
    try:
        print(f())
    except (TypeError, AttributeError) as error:
        print(error)


attempt(lambda: print(1, **{"se" + "p": 5}))
attempt(lambda: print(1, **{"co" + "lor": "red"}))
attempt(lambda: print(1, **{"fi" + "le": "x"}))
attempt(lambda: print(1, file=sys.stdout, **{"fi" + "le": sys.stdout}))


@dataclass
class Item:
    size: int
    name: str
    tags: list[int]
    weight: float = 1.5


item = Item(1, "a", [3, 1])
size = {"size": 5}
changed = replace(item, **size)
changed.tags.append(2)
changed.tags.sort()
print(changed, changed.size + 1, changed.name.upper(), sum(changed.tags), changed.weight * 2)
print(item, replace(item, name="b", **size), replace(item, **{"weight": 2.5}), replace(item, **size, **{"name": "c"}))
print(replace(item, **{"size": 7, "na" + "me": "d"}))
attempt(lambda: replace(item, **{"col" + "or": 5}))
attempt(lambda: replace(item, size=2, **size))


@dataclass(frozen=True)
class Point:
    x: int
    y: int

    def but(self, **changes):
        return replace(self, **changes)


print(Point(1, 2).but(x=3), Point(1, 2).but(x=3, y=4), Point(1, 2).but(), Point(1, 2).but(y=0) == Point(1, 0))


def shown(value):
    print("value", value)
    return value


# From left to right.
print(replace(Point(shown(1), 2), y=shown(3), **shown({"x": 4})))

Pair = namedtuple("Pair", "a b")
a = {"a": 5}
print(Pair(1, 2)._replace(**a), Pair(1, 2)._replace(**a, b=3), Pair(1, 2)._replace(**{"b": 8}))
attempt(lambda: Pair(1, 2)._replace(**{"c" + "d": 1}))
