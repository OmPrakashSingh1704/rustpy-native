# Lists, tuples and others that are unpacked in calls.
def g(*a): return a
def k(first, *rest, last="z"): return (first, rest, last)
def opt(a, b="x", *c): return (a, b, c)
xs = [1, 2, 3]
print(g(*xs), g(0, *xs), g("s", *xs), g(*[]), k(*xs), k(*xs, last=1), k("q", *xs), k(7, 8, *xs))
print(opt(*xs), opt(*["p", "q"]), len(g(*range(100))))
try:
    k(*xs[:0])
except TypeError as error:
    print(error)
def total(*a):
    s = 0
    for x in a: s += x
    return s
print(total(*xs), total(1, *xs, 5), max(g(*xs)))
class C:
    def __init__(self, *parts): self.parts = parts
    def join(self, *more): return [*self.parts, *more]
names = ["a", "b"]
print(C(*names).join(*names, "c"), C("x", *names).parts)
def log(f, *args, **kw): return f(*args, **kw)
print(log(k, *xs, last=5), log(total, *xs))
import os.path
print(os.path.join(*names).replace("\\", "/"))
print(g(*{5}), g(*"ab"), g(*{"k": 1}), g(*(n for n in range(3))), opt(*range(2)))


def label(size, name="n", *, unit="cm"): return f"{size}{unit} {name}"


print(label(*[1, 2]), label(*[1]), label(1, **{"unit": "m"}), label(*xs[:1], **{"unit": "m"}))
def f(a, b, c=0): return (a, b, c)
def h(a, b=2, **k): return (a, b, k)
xs = [1, 2]
t = (1, 2)
print(f(*xs, 3), f(0, *xs), f(*t, c=9), g(0, *xs, 3), g(*xs, *xs), g(*t, *xs, 7))
d = {"b": 5}
print(h(1, **d, c=7), h(1, **{**d, "z": 1}))
class P:
    def __init__(self, *xs): self.xs = xs
    def m(self, *a): return a + self.xs
print(P(*xs, 9).m(*t, 5))
print(*xs, *t, "end", sep="-")
print("{} {} {}".format(*xs, 3))
w = lambda *a: sum(a)
print(w(*xs, 4))
