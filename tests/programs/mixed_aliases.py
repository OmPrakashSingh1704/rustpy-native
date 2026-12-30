# aliasing
a = [1, 2]
b = a
b.append("x")
print(a, b, a is b)
def ident(v): return v
c = [1.5]
d = ident(c)
d.append(None); d.append("k")
print(c)
class H:
    def __init__(self, items): self.items = items
base = [1]
h = H(base)
h.items.append("late")
print(base)
m = {"l": base, "n": 1}
m["l"].append(2.5)
print(base, m)
t = (base, 1)
t[0].append(None)
print(base, t)
nested = [[1], [2]]
first = nested[0]
nested.append(["s"])
first.append("t")
print(nested, first)
g = [0, base]
x = g[1]
if isinstance(x, list): x.append(9)
print(base, g)
s1 = {1, 2}
s2 = s1
s2.add("q")
print(len(s1), 1 in s1, "q" in s1)
e = {"a": {}}
e["a"]["b"] = 1
e["a"]["c"] = "z"
e["d"] = 5
print(e)
r = [1, "a"] * 2
r2 = r[1:] + r[:1]
r2.sort(key=str)
print(r, r2, r[::-1])
rows = [["n", 1], ["m", 2]]
rows.sort(key=lambda row: row[1], reverse=True)
print(rows, dict(rows), {k: v for k, v in rows})
q = [(1, "a"), (2, None)]
for i, (n, w) in enumerate(q): print(i, n, w)
print([n for n, w in q if w], max(q[:1]), sorted([(2, "b"), (1, 5)]))
