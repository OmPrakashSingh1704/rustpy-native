class Typed:
    def __init__(self, kind): self.kind = kind
    def __set_name__(self, owner, name): self.name = name
    def __get__(self, obj, owner):
        if obj is None: return self
        return obj.__dict__[self.name]
    def __set__(self, obj, value):
        if not isinstance(value, self.kind): raise TypeError(f"{self.name}: {self.kind.__name__}")
        obj.__dict__[self.name] = value
    def __delete__(self, obj): del obj.__dict__[self.name]
class C:
    n = Typed(int)
    s = Typed(str)
    def __init__(self, n, s): self.n = n; self.s = s
c = C(1, "a")
c.n += 1
print(c.n, c.s, C.n.name, C.s.kind is str)
for v in (3, "no"):
    try: c.n = v; print(c.n)
    except TypeError as e: print(e)
del c.n
try: c.n
except KeyError as e: print("gone", e)
class NonData:
    def __get__(self, obj, owner): return "from descriptor"
class K: x = NonData()
k = K(); print(k.x); k.__dict__["x"] = "own"; print(k.x, K.x)
