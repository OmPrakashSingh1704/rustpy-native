# errors, hooks that raise, change dicts, unhashable
class Bad:
    def __init__(self, n):
        self.n = n
    def __hash__(self):
        if self.n > 5:
            raise ValueError("hash " + str(self.n))
        return self.n % 2
    def __eq__(self, o):
        if self.n == 4 and o.n == 2:
            raise RuntimeError("eq")
        return self.n == o.n
d = {}
d[Bad(1)] = "one" + str(1)
d[Bad(2)] = "two" + str(2)
def attempt(f):
    try:
        print(f())
    except Exception as e:
        print(type(e).__name__, e)
attempt(lambda: d[Bad(1)])
attempt(lambda: d[Bad(7)])
attempt(lambda: d[Bad(3)] if Bad(3) in d else "no")
attempt(lambda: d.get(Bad(9), "x" + str(1)))
attempt(lambda: d.pop(Bad(8), "y" + str(1)))
attempt(lambda: d.setdefault(Bad(8), "y" + str(1)))
attempt(lambda: Bad(9) in d)
attempt(lambda: {Bad(9): "q" + str(3)})
attempt(lambda: len({Bad(i): "q" + str(i) for i in range(8)}))
attempt(lambda: d[Bad(2)])
attempt(lambda: Bad(4) in d)
def store():
    d[Bad(4)] = "s" + str(4)
    return "stored"
attempt(store)
def up():
    d[Bad(1)] += "!"
    d[Bad(11)] += "!"
    return "x"
attempt(up)
print(len(d), d[Bad(1)])
class Chain:
    def __init__(self, n):
        self.n = n
    def __iter__(self):
        return Steps(self.n)
class Steps:
    def __init__(self, n):
        self.n = n
    def __next__(self):
        self.n -= 1
        if self.n == 0:
            raise StopIteration()
        if self.n < 0:
            raise ValueError("below")
        return "n" + str(self.n)
    def __iter__(self):
        return self
def run(n):
    for s in Chain(n):
        if s == "n2":
            continue
        for t in Steps(3):
            if t == "n1":
                break
        else:
            print("never")
        print(s, t)
    else:
        print("done")
    return [a + b for a, b in zip(Chain(4), Steps(3))] + [a + b for a, b in zip(["x", "y"], Chain(5))]
attempt(lambda: run(4))
attempt(lambda: run(0))
def early():
    for s in Chain(5):
        return s
    return ""
print(early())
def fin():
    for s in Chain(4):
        try:
            if s == "n3":
                continue
            break
        finally:
            print("fin", s)
fin()
class Prop:
    def __init__(self):
        self._v = [1]
    @property
    def v(self):
        if len(self._v) > 2:
            raise ValueError("long")
        return self._v
    @v.setter
    def v(self, x):
        self._v = x
p = Prop()
p.v.append(5)
print(p.v, p.v[1])
p.v = p.v + [1]
attempt(lambda: p.v)
class Tree:
    def __init__(self, v, *kids):
        self.v = v
        self.kids = list(kids)
    def __iter__(self):
        out = [self.v]
        for k in self.kids:
            out.extend(list(k))
        return iter(out)
    def __getitem__(self, i):
        return self.kids[i]
    def __setitem__(self, i, k):
        self.kids[i] = k
    def __call__(self):
        return self
t = Tree(1, Tree(2, Tree(3)), Tree(4))
print(list(t), t[0][0].v, t()()[1].v)
t[1] = Tree(9)
print([x for x in t], sum(t))
class Num:
    def __init__(self, v):
        self.v = v
    @property
    def double(self):
        return self.v * 2
    @double.setter
    def double(self, x):
        self.v = x // 2
class Holder:
    def __init__(self):
        self.items = {}
    def __getitem__(self, k):
        return self.items.get(k, 0)
    def __setitem__(self, k, v):
        self.items[k] = v
    def __contains__(self, k):
        return k in self.items
h = Holder()
h["a"] += 3
h["a"] *= 2
n = Num(4)
n.double += 6
print(h["a"], "a" in h, "b" not in h, n.v, h.items)
class NoHash:
    __hash__ = None
class Sub:
    x = 1
    def __eq__(self, o):
        return True
s = Sub()
s2 = {1: s}
print(s2[1].x, s == s, s != s)
