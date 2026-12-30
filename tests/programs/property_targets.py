class T:
    def __init__(self, x):
        self._x = x
        self.items = {}
    @property
    def x(self): return self._x
    @x.setter
    def x(self, v):
        print("set", v)
        self._x = v
    def __setitem__(self, k, v): 
        print("item", k, v)
        self.items[k] = v
t = T(0)
t.x, b = 1, 2
print(t.x, b)
t.x, *rest = [5, 6, 7]
for t.x in range(2):
    print(t.x)
for i, t.x in enumerate("ab"):
    print(i, t.x)
a = t.x = 9
print(a, t.x)
t[0], t["a"] = "p", "q"
for t[1] in ["r"]: pass
print(t.items)
u = T(1)
t.x, u.x = u.x, t.x
print(t.x, u.x)
class U:
    def __init__(self): self._x = 1
    @property
    def x(self):
        if self._x is None: raise AttributeError("gone")
        return self._x
    @x.setter
    def x(self, v): self._x = v
    @x.deleter
    def x(self):
        print("deleting")
        self._x = None
class S(U):
    def gx(self): return 5
    def sx(self, v): print("s", v)
    def dx(self): print("d")
    y = property(gx, sx, dx)
t = U()
del t.x
try:
    print(t.x)
except AttributeError as e:
    print(e)
t.x = 4
print(t.x)
s = S()
s.y = 3
d = [1, 2]
del s.y, d[0], s.x
print(d, s.y)
