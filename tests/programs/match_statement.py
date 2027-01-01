# Every kind of pattern.
import re
from dataclasses import dataclass
from collections import namedtuple, deque, Counter, defaultdict, OrderedDict
from enum import Enum, IntEnum

class Color(Enum):
    RED = 1
    GREEN = 2

class Level(IntEnum):
    LOW = 1
    HIGH = 5

@dataclass
class Point:
    x: int
    y: int

class Old:
    __match_args__ = ("a", "b")
    def __init__(self, a, b):
        self.a = a
        self.b = b

Pair = namedtuple("Pair", "left right")

def command(c):
    match c:
        case ["go", direction]:
            return "go " + direction
        case ["take", *things] if len(things) > 1:
            return f"many {things}"
        case ["take", thing]:
            return "one " + thing
        case {"quit": True} | "quit":
            return "bye"
        case Point(x=0, y=y) if y > 0:
            return f"up {y}"
        case Point(a, b):
            return f"point {a} {b}"
        case Old(1, b):
            return f"old {b}"
        case None:
            return "none"
        case Color.RED:
            return "red"
        case Level.HIGH:
            return "high"
        case -1 | 1.5 | 2+3j:
            return "number"
        case True:
            return "true"
        case int(n):
            return f"int {n}"
        case str() as s:
            return "text " + s.upper()
        case (1, (2, [3, *rest])) | {"rest": rest}:
            return f"nested {rest}"
        case {"a": a, **others}:
            return f"a={a} {others}"
        case {}:
            return "dict"
        case []:
            return "empty"
        case [_]:
            return "single"
        case _:
            return "?"

print(command(["go", "north"]), command(["take", "a", "b"]), command(["take", "a"]))
print(command({"quit": True}), command("quit"), command({"quit": False}))
print(command(Point(0, 3)), command(Point(0, -3)), command(Point(2, 3)))
print(command(Old(1, "z")), command(Old(2, "z")))
print(command(None), command(Color.RED), command(Color.GREEN), command(Level.HIGH), command(Level.LOW), command(5))
print(command(-1), command(1.5), command(2+3j), command(True), command(False), command(77), command(-1.0))
print(command("hello"), command(b"hi"), command([]), command(()), command([0]), command((0,)))
print(command((1, (2, [3, 4, 5]))), command({"rest": 5}), command({"a": 1, "b": 2}), command({"b": 2}), command({}))
things = [["go", "x"], "quit", Point(0, 1), None, 3, Color.RED, {"a": 1}, (1, 2), 2.5, {1, 2}]
for t in things:
    print(command(t))

match = 5
print(match + 1, match)
case = {"match": match}
match -= 1
print(match, case["match"])
m = re.match("a+", "aab")
print(m.group())
def match_it(match, case):
    match (match, case):
        case (1, x): return x
        case (x, 1): return -x
        case (x, y): return x * y
print(match_it(1, 5), match_it(5, 1), match_it(3, 4))

def seq(s):
    match s:
        case [a, b, *_, c]: return (a, b, c)
        case [a, *rest]: return (a, rest)
        case _: return None
print(seq([1, 2, 3, 4]), seq((1, 2)), seq(range(5)), seq("abcd"), seq(b"abcd"), seq(deque([1, 2, 3])), seq(Pair(1, 2)), seq(deque([7, 8])), seq(range(1)), seq([]))

def pair(p):
    match p:
        case Pair(1, r): return r
        case Pair(left=l): return l
        case (a, b): return a + b
print(pair(Pair(1, 9)), pair(Pair(3, 4)), pair((5, 6)))

def maps(d):
    match d:
        case {"x": x, "y": [y, *_], **rest}: return f"{x} {y} {rest}"
        case {"x": int() | str() as x}: return f"x {x}"
        case dict(z): return f"dict {len(z)}"
    return "none"
print(maps({"x": 1, "y": [5, 6], "z": [1]}), maps({"x": 1}), maps({"x": "q"}), maps({"x": 1.5}), maps({1: 2}), maps(5))
print(maps(Counter("xxy")))
d = defaultdict(list)
match d:
    case {"a": v}: print("no", v)
    case _: print(len(d))

def guards(x, limit):
    match x:
        case n if n > limit: return "big"
        case n if (k := n * 2) > limit: return f"half {n} {k}"
    return n
print(guards(5, 3), guards(2, 3), guards(1, 3))

def order(a, b):
    match a, b:
        case int(), int(): return a + b
        case str(), str(): return a + "," + b
        case [first, *_], _: return first
        case x, None: return x
    return "no"
print(order(1, 2), order("a", "b"), order([7], 0), order(2.5, None), order(1, "a"))
