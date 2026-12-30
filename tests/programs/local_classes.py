def make(n, names):
    class Counter:
        step = 2
        def __init__(self, start=n):
            self.value = start
        def up(self):
            self.value += n * self.step
            return self
        def __repr__(self):
            return f"Counter({self.value}, {names})"
        def again(self):
            return Counter(self.value + 1)
    return Counter(1)
a = make(5, ["x"])
b = make(7, ["y"])
print(a.up(), b.up(), a.up().again(), b.again().up())

def shapes():
    class Shape:
        def area(self): return 0
        def name(self): return type(self).__name__
    class Square(Shape):
        def __init__(self, s): self.s = s
        def area(self): return self.s * self.s
    if True:
        class Unit(Square):
            def __init__(self): super().__init__(1)
    return [Shape(), Square(3), Unit()]
for s in shapes():
    print(s.name(), s.area())

def errors(limit):
    class TooBig(Exception):
        def __init__(self, n):
            super().__init__(f"{n} > {limit}")
    def check(n):
        if n > limit:
            raise TooBig(n)
        return n
    try:
        print(check(1))
        print(check(limit + 1))
    except TooBig as e:
        print("caught", e)
errors(10)
errors(3)

class Outer:
    def __init__(self, k): self.k = k
    def build(self):
        outer = self
        class Inner:
            def get(self): return outer.k
            class Deep:
                x = 3
        self.d = Inner.Deep()
        return Inner()
print(Outer(4).build().get(), Outer("s" and 5).build().get())

def sorted_by(items, sign):
    class Key:
        def __init__(self, v): self.v = v
        def __lt__(self, o): return self.v * sign < o.v * sign
    return sorted(items, key=Key)
print(sorted_by([3, 1, 2], 1), sorted_by([3, 1, 2], -1))
def helpers():
    def twice(x): return x * 2
    class H:
        def go(self, x): return twice(x)
    return [H().go(2), H().go("a")]
print(helpers()[0])
def factory(p):
    class P:
        def __init__(self, x): self.x = x
        def show(self): return f"{p}{self.x}"
    make = P
    return [make(i).show() for i in range(3)]
print(factory("a"), factory("b"))

def make_t(k):
    class T:
        def get(self): return k
    return T()
def other():
    class T:
        def get(self): return "other"
    return T()

class M:
    def go(self, n):
        for i in range(n):
            class L:
                def v(self): return self.w
            l = L()
            l.w = n + i
            print(l.v())
M().go(2)
print(make_t(1).get(), other().get(), make_t(2).get())
def outer(a):
    def inner(b):
        class Z:
            def s(self): return a + b
        return Z().s()
    return inner(1) + inner(2)
print(outer(10))
def annotated(q):
    class N:
        def __init__(self, v, nxt=None):
            self.v = v; self.nxt = nxt
        def total(self):
            return self.v * q + (self.nxt.total() if self.nxt else 0)
    n = None
    for i in range(4):
        n = N(i, n)
    return n.total()
print(annotated(2), annotated(3))
