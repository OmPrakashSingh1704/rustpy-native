class Node:
    def __init__(self, v):
        self.v = v
        self.links = []
        self.any = 0
class P:
    def __init__(self, x): self.x = x
    def __eq__(self, o): return isinstance(o, P) and self.x == o.x
    def __hash__(self): return hash(self.x)
    def __lt__(self, o): return self.x < o.x
    def __str__(self): return "P" + str(self.x)
    def __repr__(self): return "<P>"
    def __iadd__(self, n):
        self.x += n
        return self
    def __getitem__(self, i): return self.x + i
    def __len__(self): return 0
    def __bool__(self): return self.x > 1
for i in range(30000):
    a, b = Node(1), Node("x")
    a.any = b
    b.any = [a, 1, "z"]
    a.links.append(b); a.links.append(3)
print(a.v, b.v, len(a.links), a.any.any[1:])
ps = [P(1), 2, "s", P(3)]
print(ps, ps[0], P(1) in ps, P(9) in ps, ps.index(P(3)), 2 in ps, ps.count("s"))
print([bool(p) for p in ps], [str(p) for p in ps])
d = {P(1): "p", 1: "one", "1": P(5)}
print(d[P(1)], d[1], d["1"], P(2) in d, len(d))
q = ps[0]
q += 5
print(q, ps[0], q[2])
n = 5
n += 1
q = n if len(ps) == 0 else ps[1]
q += 1
print(q)
xs: list[int | str] = []
xs.append("a"); xs.append(2)
print(xs)
def f(x: int | str | None = None) -> str | int:
    if x is None: return "none"
    return x
print(f(), f(1), f("q"))
print([1, 2, "3"] + ["4", 5], ["a"] + [1], [None, 1] + ["b"])
def deep(v, level=0):
    if isinstance(v, dict):
        for key in v:
            print("  " * level + str(key))
            deep(v[key], level + 1)
    elif isinstance(v, list):
        for item in v:
            deep(item, level + 1)
    else:
        print("  " * level + repr(v))
deep({"a": [1, "b", {"c": 2.5}], "d": {"e": None, "f": [True]}})
for thing in ["abc", [1, 2], (3, "x"), {"k": 1}, {7}]:
    for part in thing:
        print(part, end=";")
    first, *rest = thing
    print(first, rest)
print(type([1, "a"][1]) .__name__)
class A:
    def go(self): return 1
class B:
    def go(self): return "b"
    def only(self): return 2
for o in (A(), B()):
    print(o.go())
    try: print(o.only())
    except AttributeError as e: print(e)
big = [2 ** 70, 1, "x", 2 ** 3]
print(big, big[0] + 1, big[1] + 1, sum([2 ** 70, 1, 2.5]))
stack = [1, "+", 2, "*", 3.5]
out = []
while stack:
    top = stack.pop()
    if isinstance(top, str): out.append(top)
    elif top == 2: out.append(top * 10)
    else: out.insert(0, top)
print(out, out[::-1], out[1:3], out * 2)
