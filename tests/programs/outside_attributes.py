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
