
def find(xs, wanted):
    for i, x in enumerate(xs):
        if x == wanted:
            return i

def half(n):
    if n % 2 == 0:
        return n // 2
    return None

def name_of(flag):
    if flag:
        return "yes"

print(find([1, 2, 3], 3), find([1, 2, 3], 9))
i = find([5, 6], 6)
if i is not None:
    print(i + 1)
j = find([5, 6], 7)
print(j is None, j == None, j != None, not j, j)
for n in range(4):
    h = half(n)
    if h is None:
        print(n, "odd")
        continue
    print(n, h, h * 2)

d = {"a": 1, "b": 0}
print(d.get("a"), d.get("z"), d.pop("a", None), d.pop("a", None), d)
v = d.get("b")
if v is not None and v >= 0:
    print("found", v)
print(d.get("q") or 7, d.get("b") or 8)
w = {"x": 1.5}.get("y")
print(w, {"x": 1.5}.get("x"), {"x": True}.get("x"), {"x": True}.get("y"))
names = {1: "one", 2: "two"}
print(names.get(1), names.get(3), [names.get(k) for k in (1, 2, 3)])
g = {1: [1, 2]}
l = g.get(1)
if l:
    l.append(3)
print(g, g.get(2))

xs = [1, None, 3]
xs.append(None)
print(xs, xs.count(None), None in xs, 3 in xs, 2 in xs, xs.index(None))
print(sum([x for x in xs if x is not None]), [x if x else 0 for x in xs])
ys = [None, 1.5, None]
ys[0] = 2.5
print(ys, [None, True, False], [None, "a"], ["b", None, "c"], [[1], None, []])
z = {"k": None, "m": 3}
z["n"] = 4
z["m"] = None
print(z, z["k"], z["n"], z == {"k": None, "m": None, "n": 4})
t = (1, None, "x", None)
print(t, t[1], t[1] is None, (1, None) == (1, None), (1, None) == (1, 2))
for item in (3, None, 4):
    print(item, type(item).__name__, str(item), repr(item), f"{item}|")
best = None
for x in [3, 9, 2]:
    if best is None or x > best:
        best = x
print("best", best)

class Node:
    def __init__(self, value, label=None):
        self.value = value
        self.label = label
        self.cache = None

    def get(self):
        if self.cache is None:
            self.cache = self.value * 2
        return self.cache

nd = Node(4)
print(nd.get(), nd.get(), nd.label, nd.cache)
m = Node(5, "five")
print(m.label, m.get())
s: str | None = None
for c in "abc":
    if s is None:
        s = c
    else:
        s += c
print(s, name_of(True), name_of(False))
a = name_of(True)
print(a == "yes", a != "yes", "yes" == a, name_of(False) == "yes", name_of(False) == name_of(False))
b = 5 if len(xs) > 100 else None
print(b)
keys = {None: 1, "a": 2}
print(keys, keys[None], keys.get("a"), None in keys)
def swap(p, q):
    p, q = q, p
    return p, q
print(swap(1, None), swap(None, "x"))
flag = None
flag = True
while (k := half(best)) is not None:
    best = k
print(best, k)
print(xs == [1, None, 3, None], [1, 2] == [1, None])
r = [None] * 3
r[1] = 5
print(r)
grid = [[None] * 2 for _ in range(2)]
grid[0][1] = "X"
print(grid)
