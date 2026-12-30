# Tuples whose length is only known when the program runs.

def words(ws):
    groups = {}
    for w in ws:
        groups.setdefault(tuple(sorted(w)), []).append(w)
    return groups
found = words(["eat", "tea", "tan", "ate", "nat", "bat"])
print(found)
print(found[("a", "e", "t")], ("a", "b") in found, ("a", "b", "t") in found)
xs = [1, 2, 3]
t = tuple(xs)
print(t, len(t), t[0], t[-1], t == (1, 2, 3), t != (1, 2), t < (1, 3), hash(t) == hash((1, 2, 3)))
xs.append(4)
print(t, tuple(xs), t + (9,), (0,) + t, t * 2, 2 * t, t[1:], t[::-1], t.count(2), t.index(3))
a, b, c = t
print(a, b, c)
a, *r = t
print(a, r)
for x, y in [tuple([1, 2]), tuple([3, 4])]:
    print(x + y)
print(tuple(range(5)), tuple("abc"), tuple(x * x for x in range(4)), tuple({1: 2}), tuple(), tuple([]))
print(type(t).__name__, isinstance(t, tuple), isinstance(t, list), 2 in t, bool(t), f"{t}", str(t), repr(t))
try:
    a, b = t
except ValueError as e:
    print(e)
try:
    print(t[7])
except IndexError as e:
    print(e)
try:
    t.index(77)
except ValueError as e:
    print(e)
print("%d-%d-%d" % t, sum(t), max(t), sorted(t, reverse=True), list(t), set(t))
s = {t, (1, 2, 3), tuple([1])}
print(len(s), (1,) in s)

t = ()
for i in range(10):
    t = t + (i,)
print(t)
t2 = ()
for i in range(10):
    t2 += (str(i), i)
print(t2, t2[0], t2[1] + 1)
def f(n) -> tuple[int, ...]:
    if n == 0:
        return ()
    return f(n - 1) + (n,)
print(f(6))
i = 2
u = (1, "a", 2.5, None, [3])
print(u[i:], u[:i], u[::i], u * i, u[i:][0])
r = tuple([1, 2.5, "x"])
for v in r:
    print(v, end=" ")
print(r)
def g(flag, xs):
    if flag:
        return (1, 2)
    return tuple(xs)
print(g(True, [3]), g(False, [3, 4, 5]))
x = (1, 2) if i > 2 else tuple([10 ** 30, 1])
print(x)
o = None
if i > 1:
    o = tuple(["q"])
print(o, o is None)
pts = [(1, 2), (3, 4)]
pts.append(tuple([5, 6]))
print(pts, sorted(pts, key=lambda p: -p[0]))
for a, b in pts:
    print(a + b)
d = {(1, 2): "a"}
d[tuple([3])] = "b"
print(d, d[(3,)], d.get((9,), "no"))
nested = tuple(tuple(range(k)) for k in range(4))
print(nested, len(nested[3]))
m = tuple([[1], [2]])
m[0].append(5)
print(m)
class P:
    def __init__(self, *args):
        self.args = tuple(args)
print(P(1, 2).args)
print(tuple(map(str, (1, 2))), tuple(zip([1, 2], "ab")), tuple(enumerate("ab")))
print(tuple(reversed((1, 2, 3))), ((1, 2) + tuple([3]))[1:])

def pick(n):
    if n == 0:
        return tuple([1, 2])
    if n == 1:
        return tuple(["a"])
    return None
for i in range(3):
    print(pick(i))
xs = [tuple([1]), tuple(["b", "c"]), (2.5, None)]
print(xs, xs[1][1])
xs.append(())
for x in xs:
    print(len(x), x, end="; ")
print()
v = tuple([1, 2])
v = tuple([1.5])
print(v)
big = tuple([1, 2])
big += (10 ** 25,)
print(big, sum(big), big[0] + big[2])
k = {tuple([1, 2]): "x", (1, "z"): "y"}
print(k[(1, 2)], k[(1, "z")], (1, 2) in k)
def total(*args):
    return sum(args)
print(total(*(1, 2)))
print(*tuple([1, 2, 3]), sep="-")
def gen():
    t = tuple(range(3))
    for i in range(3):
        yield t[i:]
for t in gen():
    print(t)
p = tuple([(1, "a"), (2, "b")])
for n, s in p:
    print(n * s)
print(dict(p), [s for _, s in p])
q = tuple([1, None, 3])
print(q, q[1] is None, q.count(None), q.index(3), None in q)
for i, (a, b) in enumerate([tuple([1, 2]), (3, 4)]):
    print(i, a, b)
mixed = [1, "a", tuple([1, 2]), (1, 2, 3), {1}]
for m in mixed:
    if isinstance(m, tuple):
        print("tuple", m, len(m), m[0])
print((1, 2, 3) == tuple([1, 2, 3]), tuple([1, 2]) < (1, 2, 0), tuple("ab") >= ("a", "b"))
print(max(tuple([1, 5]), (1, 6)), sorted([(3,), tuple([1, 2]), (1,)]))
a = tuple([1, 2, 3])
print(a[-2:], a[5:], a[::-2], a[1], a * 0, a * -1)

t = (1, 2, 3, 4)
i = 1
print(t[i:], t[:i], t[i:3], t[::i])
