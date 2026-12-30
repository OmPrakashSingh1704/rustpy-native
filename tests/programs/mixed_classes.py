class A:
    kind = "a"
    def __init__(self): self.n = 1; self.next = None
    def who(self): return "A" + str(self.n)
class B(A):
    def who(self): return "B" + super().who()
class C:
    kind = 3
    def __init__(self): self.n = "text"; self.next = None
    def who(self): return 7
    @property
    def size(self): return 2
class D:
    size = "large"
objs = [A(), B(), C(), None, 5, "s"]
for o in objs:
    if o is None: print("none"); continue
    if isinstance(o, B): print("b", o.who(), o.kind)
    elif isinstance(o, A): print("a", o.who(), o.n + 1)
    elif isinstance(o, (C, int)):
        if isinstance(o, C): print("c", o.who(), o.size, o.n.upper())
        else: print("int", o - 1)
    else: print(o)
objs[0].next = objs[2]
objs[2].next = "end"
print(objs[0].next.next, objs[2].kind)
for o in [C(), D()]: print(o.size)
for o in objs[:3]:
    o.n += o.n; print(o.n)
class Tree:
    def __init__(self, value, kids=()):
        self.value = value
        self.kids = list(kids)
    def total(self):
        t = 0
        for k in self.kids:
            t += k.total() if isinstance(k, Tree) else k
        return t + self.value
print(Tree(1, [Tree(2.5), 3, Tree(4, [5])]).total())
class Num:
    def __init__(self, v): self.v = v
    def eval(self, env): return self.v
class Var:
    def __init__(self, name): self.name = name
    def eval(self, env): return env[self.name]
class Op:
    def __init__(self, f, l, r): self.f, self.l, self.r = f, l, r
    def eval(self, env): return self.f(self.l.eval(env), self.r.eval(env))
e = Op(lambda a, b: a + b, Num(1), Op(lambda a, b: a * b, Var("x"), Num(2.5)))
print(e.eval({"x": 4}), e.eval({"x": 2}))
class Seq:
    def __init__(self, *items): self.items = items; self.i = 0
    def __iter__(self): return iter(self.items)
    def __getitem__(self, i): return self.items[i]
    def __len__(self): return len(self.items)
    def __contains__(self, x): return x in self.items
s = Seq(1, "a", None)
print([i for i in s], s[1], len(s), "a" in s, 5 in s)
class Ctx:
    def __enter__(self): return 1
    def __exit__(self, *a): return False
with Ctx() as c: print(c)
class Memo:
    def __init__(self): self.cache = {}
    def get(self, k):
        if k not in self.cache: self.cache[k] = k * 2
        return self.cache[k]
m = Memo(); print(m.get(1), m.get("a"), m.cache)
