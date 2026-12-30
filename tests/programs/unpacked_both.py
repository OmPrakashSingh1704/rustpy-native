# A list and a dict unpacked in one call, and range(*x).
def f(a, b=2, *c, d=4, **e): return (a, b, c, d, e)
def g(a, b, c=3): return (a, b, c)
def h(a, /, b, *, k): return (a, b, k)


xs = [1, 2, 3]
d = {"d": 9, "z": 8}
print(f(*xs, **d), f(0, *xs, **d), f(*xs, x=5, **d), f(*xs[:1], **d), f(*[], **{"a": 1}))
b = {"b": 5}
print(g(*xs[:1], **b), g(*xs[:1], **{"b": 1}, **{"c": 7}), g(1, **b, **{"c": 0}))
c = {"c": 6}
print(g(1, **b, **c), g(*xs[:1], **b, **c), h(*xs[:2], **{"k": 1}), h(*xs[:1], **{"b": 1, "k": 1}))


def show(fn):
    try: print(fn())
    except TypeError as e: print(str(e).replace("__main__.", ""))


none = {}
none["q"] = 1
del none["q"]
show(lambda: g(*xs, **b))
show(lambda: g(*xs[:2], **b))
show(lambda: g(*xs[:1], **c))
show(lambda: g(*xs[:0], **c))
show(lambda: g(*xs, *xs, **none))
show(lambda: g(*xs[:2], **d))
show(lambda: h(*xs[:2], **none))
show(lambda: h(*xs[:1], **none))
show(lambda: g(*xs[:2], **none))


class P:
    def __init__(self, x, y=0, **k): self.x, self.y, self.k = x, y, k
    def move(self, dx, dy=0): return P(self.x + dx, self.y + dy, **self.k)
    def __repr__(self): return f"P({self.x}, {self.y}, {self.k})"


p = P(*xs[:1], **{"y": 3, "w": 1})
opts = {"dy": 4}
print(p, p.move(*xs[:1], **opts))


def wrap(fn):
    def inner(*args, **kwargs):
        print(len(args), sorted(kwargs))
        return fn(*args, **kwargs)
    return inner


@wrap
def area(w, h=2, *, scale=1): return w * h * scale


print(area(2), area(2, 3), area(2, h=5, scale=2), area(*[4], **{"h": 5}))
rng = [2, 10, 3]
print([i for i in range(*rng)], list(range(*rng[:2])), sum(range(*(1, 4))), list(range(5, *[8])), list(reversed(range(*rng))))
print(list(range(*slice(None, None, 2).indices(7))))
for i, k in enumerate(range(*rng[:1])): print(i, k)
show(lambda: list(range(*xs[:0])))
show(lambda: list(range(*[1] + xs)))
