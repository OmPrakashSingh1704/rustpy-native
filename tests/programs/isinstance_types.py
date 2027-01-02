class A:
    def __init__(self): self.v = 3
def f(x):
    if isinstance(x, A):
        return 1
    return x + 1
print(f(A()), f(5))
def g(x):
    if not isinstance(x, A):
        return x * 2
    return x.v
print(g(A()), g(5))
class V:
    def __init__(self, x): self.x = x
    def __add__(self, other):
        if isinstance(other, V):
            return V(self.x + other.x)
        return V(self.x + other)
    def __mul__(self, o):
        k = o.x if isinstance(o, V) else o
        return V(self.x * k)
print((V(1) + V(2)).x, (V(1) + 5).x, (V(2)*V(4)).x, (V(3)*3).x)
class Item:
    def __init__(self): self.v = 3
class H:
    def __init__(self, item): self.item = item
    def get(self):
        if isinstance(self.item, Item):
            return self.item.v
        return self.item + 1
print(H(Item()).get(), H(4).get())
def total(items):
    s = 0
    for it in items:
        if isinstance(it, Item):
            s += it.v
        else:
            s += it
    return s
print(total([Item(), 1, 2]), total([1, 2]), total([Item()]))
class Q: pass
class R(Q): pass
def kind(x):
    if isinstance(x, (Q, int)):
        return "a or int"
    elif isinstance(x, str):
        return x.upper()
    else:
        return x[0]
print(kind(Q()), kind(R()), kind(3), kind("s"), kind([1.5]))
def loop(x):
    while isinstance(x, R):
        x = 5
    return x
def more(x):
    return x + 1 if not isinstance(x, Q) else 0
print(more(Q()), more(2))
def k(x):
    return isinstance(x, Q) or x > 3
print(k(Q()), k(4))
