import json
d = json.loads('[{"a": 1, "b": 2.5}, {"a": 2, "b": 1e3}, {"a": true, "b": 99999999999999999999}, {"a": -3, "b": 4611686018427387903}]')
def f():
    n = 0
    seen = []
    for e in d:
        old = n
        n += e["a"]
        seen.append(n)
        n = n + e["b"] * 2 - n * 0 + (n + 1)
        n += e["b"]
        seen.append(old)
        n = n if e["a"] == 2 else -n
        seen += [n, n]
        m = n
        m += 1
        n -= 1
        seen.append((m, n))
    return seen, n
total = 0
def g(n, x):
    n += x
    n *= 2
    return n, x
for e in d:
    keep = total
    total += e["b"]
    total = total + total
    print(keep, total, g(e["a"], e["b"]), g(total, total), total)
print(f(), d)
def h():
    n = 0
    def add(x):
        nonlocal n
        n += x
        return n
    return [add(e["b"]) for e in d], n
print(h())
def gen():
    n = 0
    for e in d:
        n += e["b"]
        yield n
        n += 1
print(list(gen()), [x for x in gen()])
class T:
    def __init__(self): self.n = 0
    def add(self, x): self.n += x
t = T()
for e in d: t.add(e["b"])
r = {"s": 0}
for e in d: r["s"] += e["b"]
print(t.n, r, sum(e["b"] for e in d), sum([e["a"] for e in d]))
n = d[0]["a"]
for i in range(70): n = n * 2 if i % 9 else n + 0.5 if i == 63 else n * 3
print(n, d[0])
s = d[1]["a"]
for x in ["a", 1, None, 2.5, True]:
    s = x
    s2 = s
    if isinstance(s, (int, float)): s = s + 1
    print(s, s2)


# A parameter that can hold any of them
def plus(n, x):
    n += x
    return n
xs = json.loads('[1, [2], "a", 2.5, true, null, {"k": [1]}]')
ys = xs[1]
print(plus(xs[0], xs[3]), plus(xs[1], xs[1]), plus(xs[2], xs[2]), plus(xs[4], xs[0]), xs, ys)
for a, b in [(0, 2), (1, 0), (5, 0), (6, 1), (2, 1)]:
    try:
        print(plus(xs[a], xs[b]))
    except TypeError:
        print("not possible")
d = xs[6]
d["k"] += [5]
d["k"] += ys
v = d["k"]
v += [7]
print(d, v == d["k"])
values = json.loads('[1, 1.0, true, 2, 2.5, 99999999999999999999, 1e20, "a", "b"]')
for a in values[:7]:
    print([a < b for b in values[:7]], [a == b for b in values], [a >= b for b in values[:7]])
print("a" < values[8], max(values[:7]), sorted(values[:7]), {"a": 1, "é long enough for chunks": 2}[json.loads('"\\u00e9 long enough for chunks"')])
