# iteration, call, hash
class Count:
    def __init__(self, n):
        self.n = n
        self.i = 0
    def __iter__(self):
        return self
    def __next__(self):
        if self.i >= self.n:
            raise StopIteration
        self.i += 1
        return self.i
class Seq:
    def __getitem__(self, i):
        if i > 3:
            raise IndexError("end")
        return "s" + str(i)
for x in Count(3):
    print(x)
print([x * 2 for x in Count(4) if x % 2], list(Count(3)), sum(Count(4)), max(Count(5)), sorted(Count(3), reverse=True))
for s in Seq():
    print(s, end=" ")
print(list(Seq()), "s2" in Seq(), 3 in Count(5), 9 in Count(2))
for i, (a, b) in enumerate(zip(Count(3), Seq())):
    print(i, a, b)
p, q, r = Count(3)
print(p, q, r)
it = iter(Count(2))
print(next(it), next(it), next(it, -1))
try:
    next(it)
except StopIteration:
    print("stop")
print({x: x * x for x in Count(3)}, list(Count(2)), ",".join(Seq()), any([x > 2 for x in Count(3)]))
class P:
    def __init__(self, x, y):
        self.x = x
        self.y = y
    def __eq__(self, o):
        return self.x == o.x and self.y == o.y
    def __hash__(self):
        return hash((self.x, self.y))
    def __repr__(self):
        return f"P({self.x}, {self.y})"
d = {P(1, 2): "a", P(3, 4): "b"}
d[P(1, 2)] = "c"
print(d, d[P(3, 4)], P(1, 2) in d, P(9, 9) in d, d.get(P(3, 4), "z"), d.pop(P(1, 2)), len(d))
try:
    print(d[P(7, 7)])
except KeyError as e:
    print("KeyError", e)
d.setdefault(P(5, 5), "n")
d.update({P(5, 5): "m", P(6, 6): "k"})
print(d, hash(P(1, 2)) == hash(P(1, 2)), {(P(1, 1), 2): 3}[(P(1, 1), 2)])
print(hash(5), hash(-1), hash(True), hash(1.5), hash(-0.1), hash(2 ** 61), hash((1, 2)), hash(()), hash((1.5, (True, -1))), hash(1e300), hash(float("inf")))
class Adder:
    def __init__(self, n):
        self.n = n
    def __call__(self, x, y=1):
        return self.n + x + y
add = Adder(10)
print(add(1), add(1, y=5), [add(i) for i in range(3)], Adder(1)(2))
