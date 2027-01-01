import copy, enum
from dataclasses import dataclass, field
from collections import namedtuple
class Node:
    def __init__(self, v): self.v = v; self.next = None; self.tags = [v]
a = Node(1); b = Node(2); a.next = b; b.next = a
c = copy.deepcopy(a)
print(c.v, c.next.v, c.next.next is c, c is a, c.next is b, c.tags is a.tags)
d = copy.copy(a); print(d.next is b, d.tags is a.tags, d is a); d.v = 10; print(a.v)
head = None
for i in range(200):
    n = Node(i); n.next = head; head = n
new = copy.deepcopy(head); k = 0
while new is not None: k += new.v; new = new.next
print(k)
class Key:
    def __init__(self, a): self.a = a; self.more = []
    def __hash__(self): return hash(self.a[0])
    def __eq__(self, o): return self.a == o.a
k = Key([3]); k.more.append(k)
m = {k: [1], Key([4]): [2]}
r = copy.deepcopy(m)
print(len(r), r[Key([3])], r[Key([4])], Key([5]) in r, list(r)[0] is k, list(r)[0].more[0] is list(r)[0])
s = {Key([1]), Key([2])}; t = copy.deepcopy(s); print(Key([1]) in t, Key([9]) in t, len(t))
x = {(1, Key([6])): "a"}; y = copy.deepcopy(x); print(y[(1, Key([6]))])
z = [frozenset([Key([1])]), {frozenset([Key([1])]): 5}]
zz = copy.deepcopy(z); print(frozenset([Key([1])]) == zz[0])
inner = frozenset([Key([7])]); o = {"l": {inner: 1}, "m": {inner: 2}}; oo = copy.deepcopy(o)
print(oo["l"][frozenset([Key([7])])], oo["m"][inner], list(oo["l"])[0] is list(oo["m"])[0])
class C(enum.Enum): RED = 1; BLUE = 2
@dataclass
class P:
    x: int
    y: list = field(default_factory=list)
    c: C = C.RED
p = P(1, [2], C.BLUE); q = copy.deepcopy(p); p.y.append(3); print(p, q, q.c is C.BLUE, q == p)
T = namedtuple("T", ["a", "b"]); t = T([1], 2); u = copy.deepcopy(t); t.a.append(2); print(t, u, copy.copy(t))
f = [print, len]; 
g = {"f": lambda v: v + 1}; h = copy.deepcopy(g); print(h["f"](2), h["f"] is g["f"])
class Base:
    def __init__(self): self.items = {}
class Sub(Base):
    def __init__(self): super().__init__(); self.extra = (1, [2])
v: Base = Sub(); v.items["a"] = [1]; w = copy.deepcopy(v); v.items["a"].append(2); print(type(w).__name__, w.items, v.items, w.extra, w.extra[1] is v.extra[1])
