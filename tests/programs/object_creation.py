class Singleton:
    _instance = None
    def __new__(cls, *args, **kwargs):
        if cls._instance is None:
            print("creating")
            cls._instance = super().__new__(cls)
        return cls._instance
    def __init__(self, value=0):
        self.value = value
a = Singleton(1)
b = Singleton(2)
print(a is b, a.value, b.value)
class Temp:
    def __new__(cls, degrees):
        self = object.__new__(cls)
        self.degrees = degrees
        return self
    def __repr__(self): return f"Temp({self.degrees})"
class Hot(Temp): pass
print(Temp(4), Hot(5).degrees)
class Shape:
    def __new__(cls, kind, size):
        if kind == "square":
            return super().__new__(Square)
        return super().__new__(Round)
    def __init__(self, kind, size): self.size = size
    def area(self): return 0
class Square(Shape):
    def area(self): return self.size ** 2
class Round(Shape):
    def area(self): return 3 * self.size ** 2
print(Shape("square", 3).area(), Shape("round", 3).area())

class Cached:
    cache = {}
    def __new__(cls, key):
        if key in cls.cache:
            return cls.cache[key]
        self = super().__new__(cls)
        cls.cache[key] = self
        self.made = len(cls.cache)
        return self
    def __init__(self, key): self.key = key
a, b, c = Cached("a"), Cached("b"), Cached("a")
print(a is c, a is b, a.made, b.made, c.key)
class Base:
    def __new__(cls, *args, **kwargs):
        obj = super().__new__(cls)
        obj.created_by = cls.__name__
        return obj
class Child(Base):
    def __init__(self, n, scale=1): self.n = n * scale
print(Child(2, scale=3).n, Child(1).created_by, Base().created_by)
class Meters:
    def __new__(cls, v):
        if v < 0: return None
        return object.__new__(cls)
    def __init__(self, v): self.v = v
m = Meters(3)
print(m.v, Meters(-1))
class Even:
    def __new__(cls, n):
        if n % 2: raise ValueError("odd")
        return super().__new__(cls)
    def __init__(self, n): self.n = n
try: Even(3)
except ValueError as e: print(e)
print(Even(4).n)
make = Even
print(make(6).n, [e.n for e in map(Even, [2, 4])])
