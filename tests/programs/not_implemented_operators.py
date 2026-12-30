class M:
    def __init__(self, a): self.a = a
    def __eq__(self, o):
        return self.a == o.a if isinstance(o, M) else NotImplemented
    def __mul__(self, o):
        if isinstance(o, (int, float)):
            return M(self.a * o)
        return NotImplemented
    __rmul__ = __mul__
    def __iadd__(self, o):
        if isinstance(o, int):
            self.a += o
            return self
        return NotImplemented
    def __add__(self, o):
        if isinstance(o, str):
            return M(self.a + len(o))
        return NotImplemented
    def __gt__(self, o):
        if isinstance(o, int): return self.a > o
        return NotImplemented
class Sub(M):
    def __eq__(self, o):
        if isinstance(o, str): return True
        return super().__eq__(o)
class Vec:
    def __init__(self, *v): self.v = v
    def __rmul__(self, k): 
        return "vec" + str(k.a if isinstance(k, M) else k)
print((M(2) * 3).a, (3 * M(2)).a, (M(2) * 1.5).a, M(4) * Vec(1, 2))
m = M(1)
m += 5
print(m.a)
m += "abc"
print(m.a)
for f in (lambda: M(1) * "x", lambda: M(1) + 2, lambda: "x" * M(1), lambda: M(1) > "a", lambda: M(1) < M(2)):
    try:
        print(f())
    except TypeError as e:
        print("TypeError:", e)
print(M(5) > 3, 3 < M(5), 10 < M(5))
print(Sub(1) == "a", Sub(1) == M(1), M(1) == Sub(1), Sub(1) == 5, Sub(1) != 5, M(1) in [M(2), M(1)], [M(1)] == [M(1)])
print(M(1) == None, None != M(1), M(1) in [None])
vals = [M(1), 5, "a", None]
print([v == M(1) for v in vals])
print([M(1) == v for v in vals])
d = {"a": M(3)}
d["a"] *= 2
print(d["a"].a)
