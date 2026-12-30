def make(tag):
    class T:
        def __init__(self, x): self.x = x
        def show(self): return tag + str(self.x)
    return T
A = make("a")
B = make("b")
print(A(1).show(), B(2).show(), A(3).show())
seen = []
def deco(c):
    seen.append(c.__name__)
    return c
def f():
    @deco
    class C:
        tag = 1
    return C.tag
print(f(), f(), seen)
def tree(depth, tag):
    class Node:
        count = 0
        def __init__(self, d):
            self.kids = [Node(d - 1) for _ in range(2)] if d > 0 else []
        def size(self): return 1 + sum([k.size() for k in self.kids])
        def __str__(self): return f"{tag}:{self.size()}"
        def __len__(self): return len(tag) + depth
        def __eq__(self, o): return tag == "x"
        def __getitem__(self, i): return self.kids[i]
    return Node(depth)
t, u = tree(2, "x"), tree(1, "yy")
print(t, u, len(t), len(u), t == u, u == t, t[0], [t, u][1][0])
class Reg:
    items = []
def register(name):
    class Handler:
        def run(self): return name.upper()
    Reg.items.append(Handler())
register("a"); register("b")
print([h.run() for h in Reg.items])
def cb(f):
    class Call:
        def __call__(self, x): return f(x) + f(x)
    return Call()
print(cb(lambda x: x * 2)(3))
def ctx(log):
    class C:
        def __enter__(self): log.append("in"); return self
        def __exit__(self, *a): log.append("out")
    with C() as c: log.append("body")
    return log
print(ctx(["a"]))
def base(k):
    class A:
        def f(self): return k
    class B(A):
        def g(self): return self.f() + k
    b = B()
    b.extra = [k]
    return b.g(), b.extra
print(base(2), base(3))
