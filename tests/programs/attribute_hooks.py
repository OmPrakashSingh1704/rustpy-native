class Frozen:
    def __init__(self, x, y):
        object.__setattr__(self, "x", x)
        object.__setattr__(self, "y", y)
    def __setattr__(self, name, value):
        raise AttributeError(f"cannot assign {name}")
    def __delattr__(self, name):
        raise AttributeError(f"cannot delete {name}")
f = Frozen(1, "a")
print(f.x, f.y)
try: f.x = 3
except AttributeError as e: print(e)
try: del f.y
except AttributeError as e: print(e)
class Logged:
    def __init__(self):
        self.a = 1
        self.b = "text"
    def __setattr__(self, name, value):
        print("set", name, value)
        super().__setattr__(name, value)
l = Logged()
l.a += 5
l.a, l.b = 7, "other"
print(l.a, l.b)
class Checked:
    def __setattr__(self, name, value):
        if name == "age":
            if value < 0: raise ValueError("age")
        elif name.startswith("_"):
            value = value + "!"
        self.__dict__[name] = value
c = Checked()
c.age = 4; c._s = "x"
print(c.age, c._s)
try: c.age = -4
except ValueError as e: print("bad", e)

class AttrDict:
    def __init__(self, **kw):
        super().__setattr__("_data", {})
        for k, v in kw.items():
            self._data[k] = v
    def __getattr__(self, name):
        try:
            return self._data[name]
        except KeyError:
            raise AttributeError(name) from None
    def __setattr__(self, name, value):
        self._data[name] = value
    def __delattr__(self, name):
        del self._data[name]
d = AttrDict(a=1, b=2)
d.c = 3
d.a += 10
print(d.a + d.b + d.c, sorted(d._data.items()))
del d.b
try: print(d.b)
except AttributeError as e: print("no", e)
for n in ["a", "zz"]: print(n, hasattr(d, n), getattr(d, n, -1))
class Immutable:
    __slots__ = ("x", "y")
    def __init__(self, x, y):
        super().__setattr__("x", x)
        super().__setattr__("y", y)
    def __setattr__(self, name, value):
        raise AttributeError(f"{type(self).__name__} is immutable")
i = Immutable(1, "two")
try: i.x = 5
except AttributeError as e: print(e)
print(i.x, i.y)
class Observed:
    def __init__(self): self.log = []; self.a = 1
    def __setattr__(self, key, value):
        if key != "log" and hasattr(self, "lo" + "g"):
            old = getattr(self, key, None)
            self.log.append(f"{key}: {old} -> {value}")
        object.__setattr__(self, key, value)
o = Observed()
o.a = 2; o.b = "x"
print(o.log, o.a, o.b)
