class A:
    def __init__(self, v): self.v = v
def f(x):
    if isinstance(x, A): return x.v
    return x + 1
print(f(A(3)), f(4), f(2.5))
class B:
    def __init__(self, v): self.v = v
    def __add__(self, o):
        if isinstance(o, B): return B(self.v + o.v)
        return B(self.v + o)
print((B(1) + B(2)).v, (B(1) + 5).v)
def g(x=None):
    if isinstance(x, A): return "A"
    if x is None: return "none"
    return x * 2
print(g(A(1)), g(), g(4))

def several(x):
    if isinstance(x, A):
        return x.v
    y = x * 2
    if y > 3:
        return y
    total = 0
    for i in range(x): total += i
    return total + y
print(several(A(1)), several(1), several(5))
def opt(x=None):
    if x is not None and not isinstance(x, A): return x + 1
    return 0
print(opt(A(1)), opt(3), opt())
def early(x):
    try:
        if isinstance(x, A): return "A"
        return x["k"]
    except KeyError: return "missing"
print(early(A(1)), early({"k": 1}), early({"j": 2}))
def loop(items):
    out = []
    for x in items:
        if isinstance(x, A):
            out.append(x.v); continue
        out.append(x + 1)
    return out
print(loop([A(1)]), loop([1, 2]), loop([A(1), 5]))
def w(x):
    while not isinstance(x, A):
        x = A(1)
    return x.v
print(w(A(1)))
def expr(x): return x.v if isinstance(x, A) else x + 1
print(expr(A(1)), expr(3))
def both(x): return isinstance(x, A) and x.v == 1 or not isinstance(x, A) and x + 1 > 3
print(both(A(1)), both(5))
