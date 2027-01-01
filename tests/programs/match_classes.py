# Class patterns, and how values of all types are told apart.
class E1(Exception):
    def __init__(self, code):
        super().__init__(code); self.code = code
def h(f):
    try: f()
    except Exception as e:
        match e:
            case E1(code=404): return "404"
            case E1(code=c) if c >= 500: return f"server {c}"
            case KeyError(args=(k,)): return f"key {k}"
            case ValueError() | TypeError(): return "value or type " + str(e)
            case OSError(errno=n): return "os"
            case _: return "other"
def r(e):
    def f(): raise e
    return f
for e in [E1(404), E1(503), E1(1), KeyError("zz"), ValueError("v"), TypeError("t"), RuntimeError()]:
    print(h(r(e)))
class Node:
    __match_args__ = ("value", "next")
    def __init__(self, value, next=None): self.value = value; self.next = next
def total(n):
    match n:
        case None: return 0
        case Node(v, rest): return v + total(rest)
print(total(Node(1, Node(2, Node(3)))))
class Num: 
    __match_args__ = ("v",)
    def __init__(self, v): self.v = v
class Add:
    __match_args__ = ("l", "r")
    def __init__(self, l, r): self.l = l; self.r = r
class Mul(Add): pass
class Neg:
    __match_args__ = ("e",)
    def __init__(self, e): self.e = e
def ev(e):
    match e:
        case Num(v): return v
        case Mul(Num(0), _) | Mul(_, Num(0)): return 0
        case Mul(l, r): return ev(l) * ev(r)
        case Add(l, r): return ev(l) + ev(r)
        case Neg(Neg(x)): return ev(x)
        case Neg(x): return -ev(x)
print(ev(Add(Num(2), Mul(Num(3), Neg(Num(4))))), ev(Neg(Neg(Num(7)))), ev(Mul(Add(Num(1), Num(2)), Num(0))))
class V:
    def __init__(self, x): self.x = x
    def __eq__(self, o): print("eq", self.x); return self.x == o
    __hash__ = None
def eqs(v):
    match v:
        case 1: return "one"
        case "a": return "a"
        case None: return "None"
        case _: return "rest"
print(eqs(V(1)), eqs(V("a")), eqs(V(3)), eqs(1.0), eqs(True), eqs(None), eqs([1]))
class S:
    def __init__(self): self.items = [1, 2]
    def __len__(self): return 2
    def __getitem__(self, i): return self.items[i]
def is_seq(x):
    match x:
        case [*_]: return "seq"
        case {}: return "map"
    return "neither"
print([is_seq(v) for v in [S(), [0], (), "ab", b"ab", {1: 2}, {1}, None, 4, range(3)]])
print(is_seq(bytearray(b"ab")), is_seq(memoryview(b"ab")))
class Base: pass
class WithName(Base):
    def __init__(self): self.name = "n"
class Other(Base): pass
for b in [WithName(), Other(), Base()]:
    match b:
        case Base(name=n): print("has", n)
        case Base(): print("without")
def builtin(x):
    match x:
        case bool(b): return ("bool", b)
        case int(i): return ("int", i)
        case float(f): return ("float", f)
        case str(s): return ("str", s)
        case bytes(s): return ("bytes", s)
        case list(s): return ("list", s)
        case tuple(s): return ("tuple", s)
        case dict(s): return ("dict", s)
        case set(s): return ("set", s)
        case frozenset(s): return ("frozenset", s)
        case complex(): return "complex"
        case object(): return "object"
for v in [True, 3, 10**30, 2.5, "s", b"b", [1], (1,), {1: 2}, {1}, frozenset([2]), 1j, None]:
    print(builtin(v))
def big(x):
    match x:
        case 100000000000000000000000: return "1e23"
        case -99999999999999999999999: return "-"
        case 0x10 | 0b1: return "hex"
        case "a" "b": return "joined"
        case b"x": return "bytes"
        case -0.0: return "zero"
        case -2j: return "im"
print(big(10**23), big(-10**23+1), big(16), big(1), big("ab"), big(b"x"), big(0), big(-2j), big(None))
def wide(d):
    match d:
        case {1: a, "b": b, None: c, 2.5: e}: return "?"
        case {1: a, "b": b, None: c}: return (a, b, c)
        case {-1: a}: return a
        case {1: a}: return [a]
    return 0
print(wide({1: 2, "b": 3, None: 4}), wide({-1: 5}), wide({1: 5}), wide({"1": 2}))
import json
def js(t):
    match json.loads(t):
        case {"type": "point", "at": [x, y]}: return f"point {x} {y}"
        case {"type": "name", "name": str(n), **rest}: return f"name {n} {rest}"
        case [{"id": int(i)}, *more]: return f"list {i} {more}"
        case {"v": None}: return "null"
        case {"v": True | False as b}: return f"bool {b}"
        case {"v": float(f)}: return f"float {f}"
        case str(s): return s
        case x: return repr(x)
for t in ['{"type":"point","at":[1,2.5]}', '{"type":"name","name":"q","z":[1]}', '{"type":"name","name":3}', '[{"id":4},5]', '{"v":null}', '{"v":false}', '{"v":1.0}', '{"v":1}', '"s"', '[1]', 'null']:
    print(js(t))

import math
import collections
from collections import namedtuple, deque
from dataclasses import dataclass, field
Two = namedtuple("Two", "a b")
@dataclass
class Box:
    w: int
    h: int
    extra: int = field(default=7, init=False)
    name: str = field(default="box", kw_only=True)
class Square(Box): pass
class Names:
    A = "a"
    class Inner:
        B = "b"
def dotted(x):
    match x:
        case math.pi: return "pi"
        case Names.A | Names.Inner.B as k: return f"name {k}"
        case [1, *rest] if isinstance(x, collections.deque): return f"deque {rest}"
        case deque(): return "other deque"
        case Square(w, h): return f"square {w} {h}"
        case Box(w, h, name="big"): return f"big {w * h}"
        case Box(w, name=n, extra=e): return f"box {w} {n} {e}"
        case Two(3, b) | Two(b, 3): return f"two {b}"
        case (a, b): return f"pair {a} {b}"
    return "nothing"
print(dotted(3.0), dotted(math.pi), dotted("a"), dotted("b"), dotted("c"), dotted(None))
print(dotted(Square(1, 2)), dotted(Box(2, 3)), dotted(Box(2, 3, name="big")))
print(dotted(deque([1, 2])), dotted(deque([2])))
print(dotted(Two(3, 4)), dotted(Two(5, 3)), dotted(Two(1, 2)), dotted((3, 4)))
