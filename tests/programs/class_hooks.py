class Plugin:
    registry = {}
    def __init_subclass__(cls, name=None, **kwargs):
        super().__init_subclass__(**kwargs)
        cls.label = name or cls.__name__.lower()
        Plugin.registry[cls.label] = cls
    def run(self): return "base"
class Csv(Plugin, name="csv"):
    def run(self): return "reading csv"
class Json(Plugin):
    def run(self): return "reading json"
for key in sorted(Plugin.registry):
    print(key, Plugin.registry[key]().run())
print(Csv.label, Json.label, Csv().label)
class Base:
    count = 0
    def __init_subclass__(cls):
        Base.count += 1
        print("new subclass", cls.__name__)
class A(Base): pass
class B(A): pass
print(Base.count, B.count)

class Meta:
    def __init_subclass__(cls, /, prefix="", **kw):
        super().__init_subclass__(**kw)
        cls.prefix = prefix
        cls.commands = [n[4:] for n in ("cmd_add", "cmd_mul", "cmd_neg") if hasattr(cls, n)]
class Calc(Meta, prefix="calc> "):
    def cmd_add(self, a, b): return a + b
    def cmd_mul(self, a, b): return a * b
    def run(self, line):
        name, *args = line.split()
        f = getattr(self, "cmd_" + name, None)
        if f is None:
            return self.prefix + "unknown " + name
        return self.prefix + str(f(*[int(a) for a in args]))
c = Calc()
print(Calc.commands, Calc.prefix)
for line in ["add 1 2", "mul 4 5", "zap"]: print(c.run(line))
class Shape:
    kinds = {}
    def __init_subclass__(cls, kind):
        cls.kind = kind
        Shape.kinds[kind] = cls
    @staticmethod
    def make(kind, *args): return Shape.kinds[kind](*args)
class Sq(Shape, kind="sq"):
    def __init__(self, a): self.a = a
    def area(self): return self.a ** 2
class Re(Shape, kind="re"):
    def __init__(self, a, b): self.a = a; self.b = b
    def area(self): return self.a * self.b
print(Shape.make("sq", 3).area(), Shape.make("re", 3, 4).area(), Sq.kind, Re(1, 2).kind)

class A:
    count = 0
class B(A): pass
class C(B): pass
print(B.count, C.count)
B.count = 5
print(A.count, B.count, C.count, C().count)
A.count = 1
C.count += 1
print(A.count, B.count, C.count)
class T:
    @classmethod
    def setup(cls, n): cls.size = n
T.setup(4)
print(T.size, T().size)

class A:
    count = 0
class B(A): pass
B.count = 5
print(A.count, B.count)
