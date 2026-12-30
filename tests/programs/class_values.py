# decorators of classes, classes as values, class methods through instances and factories
from_registry = {}
def reg(name):
    def deco(cls):
        from_registry[name] = cls
        return cls
    return deco
class Base:
    kinds = []
    def __init__(self, v):
        self.v = v
    @classmethod
    def make(cls, v):
        cls.kinds.append(cls.__name__)
        return cls(v)
    @classmethod
    def pair(cls, a, b):
        return [cls.make(a), cls.make(b)]
    @staticmethod
    def check(v):
        return v > 0
    def valid(self):
        return self.check(self.v)
    def show(self):
        return f"{type(self).__name__}:{self.v}"
@reg("one")
class One(Base):
    def show(self):
        return "one-" + super().show()
@reg("two")
class Two(Base):
    @classmethod
    def make(cls, v):
        x = super().make(v * 2)
        return x
    @staticmethod
    def check(v):
        return v > 100
for k, c in from_registry.items():
    print(k, c.__name__, c(3).show(), [x.show() for x in c.pair(1, 60)], [x.valid() for x in c.pair(1, 60)])
print(Base.kinds, One.pair(1, 2)[1].show())
print(from_registry["one"] is One, from_registry["two"] is One, type(One(1)) is One, type(One(1)) == Two)
def apply(cls, n):
    return cls.make(n).show()
print(apply(One, 1), apply(Two, 2), apply(Base, 3))
class Singleton:
    inst = None
    @classmethod
    def get(cls):
        if cls.inst is None:
            cls.inst = cls()
        return cls.inst
    def __init__(self):
        self.n = 0
Singleton.get().n += 1
Singleton.get().n += 1
print(Singleton.get().n, Singleton.get() is Singleton.get())
class Stack:
    class Item:
        def __init__(self, v, below):
            self.v = v
            self.below = below
    def __init__(self):
        self.top = None
        self.size = 0
    def push(self, v):
        self.top = self.Item(v, self.top)
        self.size += 1
        return self
    def __iter__(self):
        at = self.top
        out = []
        while at is not None:
            out.append(at.v)
            at = at.below
        return iter(out)
    def __len__(self):
        return self.size
s = Stack().push(1).push(2).push(3)
print(list(s), len(s), [x for x in s if x != 2], bool(s), bool(Stack()))
class memo:
    def __init__(self, f):
        self.f = f
        self.cache = {}
    def __call__(self, n):
        if n not in self.cache:
            self.cache[n] = self.f(n)
        return self.cache[n]
@memo
def fib(n):
    return n if n < 2 else fib(n - 1) + fib(n - 2)
print(fib(80), len(fib.cache))
