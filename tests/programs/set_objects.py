

class P:
    def __init__(self, x, y):
        self.x = x
        self.y = y

    def __eq__(self, other):
        return isinstance(other, P) and self.x == other.x and self.y == other.y

    def __hash__(self):
        return hash((self.x, self.y))

    def __repr__(self):
        return f"P({self.x}, {self.y})"


s = {P(1, 2), P(3, 4), P(1, 2)}
print(len(s), P(3, 4) in s, P(4, 3) in s, P(4, 3) not in s)
s.add(P(3, 4))
s.add(P(5, 6))
s.discard(P(1, 2))
print(sorted([p.x for p in s]), len(s))
t = {P(5, 6), P(7, 8)}
print(s & t, len(s | t), len(s - t), len(s ^ t), s <= t, s.isdisjoint(t))
s |= t
print(len(s))
try:
    s.remove(P(0, 0))
except KeyError as e:
    print("KeyError", e)
d = {P(1, 1): None, P(2, 2): 5}
print(d.get(P(2, 2)), d.get(P(1, 1)), d.get(P(9, 9)), P(1, 1) in d)
e = {(P(1, 1), None): "a"}
print(e.get((P(1, 1), None)), e.get((P(1, 2), None)))


class Bad:
    def __init__(self, n):
        self.n = n

    def __hash__(self):
        if self.n == 3:
            raise ValueError("no hash")
        return 1

    def __eq__(self, other):
        if self.n == 2 and other.n == 1:
            raise RuntimeError("no eq")
        return self.n == other.n


b = {Bad(1)}
for n in [1, 2, 3]:
    try:
        b.add(Bad(n))
        print("added", len(b))
    except Exception as x:
        print(type(x).__name__, x)
    try:
        print(Bad(n) in b)
    except Exception as x:
        print(type(x).__name__, x)
try:
    print(len({Bad(i) for i in [5, 6, 3]}))
except ValueError as x:
    print("comp", x)
try:
    print(len(b | {Bad(2)}))
except RuntimeError as x:
    print("union", x)


class Node:
    def __init__(self, name):
        self.name = name
        self.friends = set()
        self.best = None
        self.maybe = [None]

def circle():
    a, b = Node("a"), Node("b")
    a.friends.add(b)
    b.friends.add(a)
    a.best = b
    b.maybe.append(a)
    return len(a.friends)


print(circle())


class I:
    def __init__(self, v):
        self.v = v

    def __iadd__(self, o):
        self.v += o
        return self

    def __format__(self, spec):
        return "<" + spec + str(self.v) + ">"

    @staticmethod
    def make(v=None):
        return I(v if v is not None else 7)


i = I.make()
i += 3
print(f"{i:x}", format(i, "q"), I.make(2).v)
opt = {"a": I(4)}
g = opt.get("a")
if g is not None:
    g += 1
    print(g.v)
h = opt.get("b")
print(h is None, hash(None) == hash(None), hash((1, None)) == hash((1, None)))
print(hash((1, 2)), hash(1.5), hash((1.0, True, (2, 3))))


class It:
    def __init__(self, n):
        self.n = n

    def __iter__(self):
        return iter(range(self.n)) if False else self.gen()

    def gen(self):
        for k in range(self.n):
            yield k


print({x for x in It(4)}, set(It(3)), sorted(It(3)))


class Eraser:
    def __init__(self, n):
        self.n = n

    def __hash__(self):
        return 5

    def __eq__(self, other):
        global erased
        if len(erased) > 2:
            erased.clear()
        return self.n == other.n


erased = set()
for k in range(5):
    erased.add(Eraser(k))
    print(sorted([e.n for e in erased]))
print(Eraser(4) in erased, Eraser(9) in erased)
