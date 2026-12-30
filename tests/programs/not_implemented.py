class V:
    def __init__(self, n): self.n = n
    def __eq__(self, o):
        if not isinstance(o, V):
            return NotImplemented
        return self.n == o.n
    def __hash__(self): return hash(self.n)
    def __lt__(self, o):
        if not isinstance(o, V):
            return NotImplemented
        return self.n < o.n
    def __repr__(self): return f"V{self.n}"
class W(V):
    def __lt__(self, o): return super().__lt__(o)
class Odd:
    def __init__(self, n): self.n = n
    def __radd__(self, o): return "odd"
    def __eq__(self, o): return True
class P:
    def __add__(self, o): return NotImplemented
    def __eq__(self, o): return NotImplemented
print(sorted([V(3), V(1), W(2)]), max(V(1), V(4)), {V(1): "a"}[V(1)], V(2) in {V(2)})
print(P() == P(), P() != P(), P() == 3, P() == None, P() + Odd(1))
p = P()
print(p == p, p != p)
try:
    p + p
except TypeError as e:
    print(e)
try:
    p + 1
except TypeError as e:
    print(e)
print(V(1) == Odd(1), Odd(1) == V(1), V(1) == P())
def find(items, x):
    for i in items:
        if i == x: return i
    return None
r = find([V(1), V(2)], V(2))
print(r == None, r != None, find([V(1)], V(3)) == None, r is None)
print([V(1), None] == [V(1), None], (V(1), 2) == (V(1), 2), V(1) == (1,))
try:
    print(V(1) > V(0), V(1) < W(2), W(1) > V(1))
except TypeError as e:
    print(e)
