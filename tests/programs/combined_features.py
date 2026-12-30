from dataclasses import dataclass, field, replace, asdict
from enum import Enum, IntEnum, auto
from functools import lru_cache, reduce, partial


class Color(Enum):
    RED = auto()
    GREEN = auto()


class Level(IntEnum):
    LOW = 1
    HIGH = 2


@dataclass
class Node:
    name: str
    kids: list = field(default_factory=list)
    color: Color = Color.RED


@dataclass(order=True)
class P:
    x: int
    y: int = 0


def walk(node, out, seen=[]):
    out.append(node.name)
    seen.append(node.name)
    for kid in node.kids: walk(kid, out)
    return len(seen)


tree = Node("a", [Node("b"), Node("c", color=Color.GREEN)])
names = []
print(walk(tree, names), names)
tree.kids += (Node("d"),)
tree.kids[0:1] = []
print([k.name for k in tree.kids], tree.kids[0].color)
args, options = [1], {"y": 5}
p = P(*args, **options)
print(p, replace(p, x=9), P(*[3, 4]) < p)
p.x += 2
q = P(1)
q.x, names[0:2] = 7, ["z"]
print(q, names)
by_color = {}
by_color |= {Color.RED: [1]}
by_color.update([(Color.GREEN, [2])])
by_color[Color.RED] += (3,)
print(by_color)
table = asdict(q)
table.update(z=1)
print(table)


@lru_cache(maxsize=None)
def fib(n): return n if n < 2 else fib(n - 1) + fib(n - 2)


print(fib(50), reduce(lambda a, b: a + b, [1, 2, 3], 10))


def show(a, *rest, sep="-", **more): return sep.join(str(v) for v in (a, *rest)), more


s = partial(show, 1, sep="+")
print(s(2, 3), s(*[4], **{"k": 1}))
levels = [Level.LOW]
levels += [Level.HIGH]
print(levels, max(levels), list(range(*levels)), sum(levels))
found = set()


def collect(items, into):
    for i in items: into.add(i)


collect(Color, found)
print(len(found), Color.RED in found)
