# multiple inheritance, operators
class A:
    def __init__(self, **kw):
        print("A", sorted(kw))
        self.a = 1
    def who(self):
        return "A"
    def base(self):
        return "base"
class B(A):
    def __init__(self, b, **kw):
        print("B")
        super().__init__(**kw)
        self.b = b
    def who(self):
        return "B" + super().who()
class C(A):
    def __init__(self, c, **kw):
        print("C")
        super().__init__(**kw)
        self.c = c
    def who(self):
        return "C" + super().who()
class D(B, C):
    def __init__(self):
        super().__init__(b=2, c=3)
        self.d = 4
    def who(self):
        return "D" + super().who()
d = D()
print(d.a, d.b, d.c, d.d, d.who(), d.base())
for x in [B(5), D(), C(7)]:
    print(x.who(), isinstance(x, B), isinstance(x, C), type(x).__name__)
class Named:
    def __init__(self, name):
        self.name = name
    def hello(self):
        return "hi " + self.name
class Sized:
    size = 3
    def area(self):
        return self.size * 2
class Box(Named, Sized):
    pass
b = Box("box")
print(b.hello(), b.area())
b.size = 10
print(b.area(), Sized().area(), issubclass(Box, Sized), issubclass(Named, Sized))
class MyError(ValueError, KeyError):
    pass
try:
    raise MyError("x")
except KeyError as e:
    print("caught", type(e).__name__)
class M:
    def __init__(self, v):
        self.v = v
    def __matmul__(self, o):
        return M(self.v * 10 + o.v)
    def __imatmul__(self, o):
        self.v += o.v
        return self
    def __mod__(self, n):
        return self.v % n
    def __neg__(self):
        return M(-self.v)
    def __pos__(self):
        return M(self.v + 100)
    def __invert__(self):
        return M(~self.v)
    def __abs__(self):
        return abs(self.v)
    def __int__(self):
        return self.v
    def __float__(self):
        return self.v + 0.5
    def __round__(self, n=0):
        return self.v + n
    def __radd__(self, n):
        return n + self.v
    def __and__(self, o):
        return self.v & o.v
    def __lshift__(self, n):
        return self.v << n
    def __format__(self, spec):
        return f"<{spec}:{self.v}>"
    def __ne__(self, o):
        return self.v != o.v
    def __delitem__(self, i):
        print("del", i)
    def __contains__(self, x):
        return x == self.v
    def __bool__(self):
        return self.v != 0
    def __divmod__(self, n):
        return (self.v // n, self.v % n)
    def __getattr__(self, name):
        return "attr " + name
    def __reversed__(self):
        return [self.v, 2, 1]
m = M(3) @ M(4)
print(m.v, m % 5, (-m).v, (+m).v, (~m).v, abs(-m), int(m), float(m), round(m), round(m, 2), 5 + m, m & M(6), m << 2)
m @= M(1)
print(m.v, f"{m:x}", format(m, "q"), f"{m}", m != M(35), m != M(1), 35 in m, bool(M(0)), divmod(m, 4))
del m[3]
print(m.other, list(reversed(m)))
class Ctx:
    def __enter__(self):
        print("in")
        return self
    def __exit__(self, a, b, c):
        print("out", a is None)
        return True
with Ctx() as c:
    raise ValueError("x")
