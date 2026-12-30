# del of attributes, slices as targets, and dict |= dict.
class Node:
    kind = "class"

    def __init__(self, v):
        self.v = v
        self.tags = ["a", v]
        self.kind = "own"


def missing(n, name):
    try:
        if name == "v": print(n.v)
        elif name == "tags": print(n.tags)
        else: print(n.kind)
    except AttributeError as e: print(e)


n, m = Node(1), Node(2)
del n.v, n.tags
missing(n, "v")
missing(n, "tags")
missing(m, "tags")
del n.kind
missing(n, "kind")
try: del n.v
except AttributeError as e: print("again", type(e).__name__)
n.v = 5
missing(n, "v")
for node in (n, m):
    del node.v
    node.v = 7
print(n.v + m.v)

x = [1, 2, 3, 4, 5]
x[1:2], y = [7, 8], 6
print(x, y)
x[0:1], x[-1:] = x[-1:], x[0:1]
print(x)
a = x[::2] = [0, 0, 0]
print(a, x)
x[1:3] += [9, 9]
print(x)
x[:2] *= 2
print(x)
x[:1] += (4, 5)
for x[0:1] in [[1], [2, 3]]: print(x)
grid = [[1, 2], [3, 4]]
grid[0][:], (grid[1][1:], z) = [5], ([6, 7], 8)
print(grid, z)
try: x[::2], y = [1], 2
except ValueError as e: print(e)

d = {"a": 1}
e = d
d |= {"b": 2}
d |= [("c", 3)]
print(d, e is d)


class Box:
    def __init__(self): self.d = {}


b = Box()
b.d |= {1: "x"}
b.d |= {1: "y", 2: "z"}
table = {"k": {}}
table["k"] |= {"n": 1}
rows = [{1: 1}, {2: 2}]
rows[0] |= rows[1]
print(b.d, table, rows)


def update(target, extra):
    target |= extra
    return target


print(update({1: 2}, {3: 4}), update({1}, {2}), update(4, 3))
d = {"a": 1}
d.update(b=2)
d.update({"c": 3}, e=5, **{"f": 6})
d.update([("g", 7)], h=8)
d.update(zip("xy", [1, 2]))
print(d)
x = [1]
x += (2, 3)
x += {4: 0}
x += range(2)
x += (i * i for i in x[:2])
b.items = ["a"]
b.items += "bc"
rows = [[1], [2]]
rows[0] += (5,)
print(x, b.items, rows)
