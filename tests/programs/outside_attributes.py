class Node:
    def __init__(self, v): self.v = v
class Leaf(Node): pass
class Other: pass
def link(a, b):
    a.next = b
    b.prev = a
    b.count = getattr_count(b) + 1
def getattr_count(n):
    try:
        return n.count
    except AttributeError as e:
        print(e)
        return 0
a, b = Node(1), Node(2)
link(a, b)
link(b, a)
link(a, b)
print(a.next.v, b.prev.v, a.count, b.count)
l = Leaf(3)
l.color = "red"
try:
    print(a.color)
except AttributeError as e:
    print(e)
o = Other()
o.items = []
o.items.append(3)
o.n = 1
o.n += 2
o.x, o.y = 1, "z"
print(o.items, o.n, o.x, o.y)
for o.i in range(3): pass
print(o.i)
objs = [Node(1), Leaf(2), Other()]
for i, x in enumerate(objs):
    x.index = i
print([x.index for x in objs])
class Counter:
    total = 0
c = Counter()
c.total += 1
c.extra = None
c.extra = 5
print(c.total, Counter.total, c.extra)
class E(Exception): pass
try:
    raise E("a")
except E as e:
    e.code = 5
    print(e, e.code)
def pick(text, o):
    print(text)
    return o
setattr(o, "x", "text")
setattr(pick("object", o), "n", pick("value", 7))
print(o.x, getattr(pick("read", o), "n") + 1)
def renew():
    global o
    o = Other()
    o.n = 0
    return 8
old = o
setattr(o, "n", renew())
print(old.n, o.n)
class Box:
    size = 1
    def __init__(self, v):
        setattr(self, "v", v)
        setattr(self, "__v", v + 1)
        self.__v = v + 2
    def show(self): print(self.v, getattr(self, "__v"), self.__v)
    @property
    def width(self): return self.v
    @width.setter
    def width(self, v): print("width", v); self.v = v
box = Box(1)
box.show()
setattr(box, "width", pick("new", 5))
setattr(box, "size", 2)
setattr(Box, "size", pick("class", 3))
setattr(pick, "calls", len("four"))
print(box.v, box.size, Box.size, pick.calls)
def late():
    try:
        setattr(missing, "x", pick("never", 1))
    except NameError:
        print("no object")
late()
missing = Other()
def own(setattr, getattr): setattr(1, "x", getattr(2, "y"))
own(print, lambda o, name: name * o)
try:
    getattr(a, "color")
except AttributeError as e:
    print(e)
def closing():
    try:
        yield 1
    finally:
        print("closed")
def holder():
    h = Other()
    h.steps = closing()
    next(h.steps)
    return h
setattr(holder(), "n", pick("set", 1))
try:
    setattr(holder(), "n", 1 // len(""))
except ZeroDivisionError:
    print("after")
class Base:
    count = 0
    @classmethod
    def add(cls, n): setattr(cls, "count", cls.count + n)
    def put(self, v): setattr(self, "b", v + 1)
class WithB(Base): b = 10
class WithoutB(Base): pass
Base.add(2)
Base.add(3)
with_b, without_b = WithB(), WithoutB()
with_b.put(1)
without_b.put(2)
print(Base.count, with_b.b, WithB.b, without_b.b)
def receive(o):
    setattr(o, "x", (yield 1))
    setattr(pick("receive", o), "y", (yield o.x))
    yield o.y
target = Other()
steps = receive(target)
print(next(steps), steps.send("a"), steps.send("b"))
def renewed(o):
    first, second = o, Other()
    def change():
        nonlocal o
        o = second
        return 1
    setattr(o, "n", change())
    setattr(o, "n", (o := first).n + 1)
    print(first.n, second.n, o is first)
renewed(Other())
