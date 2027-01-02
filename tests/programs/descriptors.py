class Positive:
    def __set_name__(self, owner, name):
        self.name = name
        self.private = "_" + name
    def __get__(self, obj, objtype=None):
        if obj is None:
            return self
        return getattr(obj, self.private)
    def __set__(self, obj, value):
        if value < 0:
            raise ValueError(f"{self.name} must be positive")
        setattr(obj, self.private, value)
class Order:
    price = Positive()
    count = Positive()
    def __init__(self, price, count):
        self.price = price
        self.count = count
    def total(self):
        return self.price * self.count
o = Order(5, 3)
print(o.total())
o.count += 2
print(o.count, o.total())
try:
    o.price = -1
except ValueError as e:
    print("error:", e)
print(Order.price.name, Order.count.private)

class Typed:
    def __init__(self, kind, default=None):
        self.kind = kind
        self.default = default
    def __set_name__(self, owner, name):
        self.name = name
        print("named", name, "in", owner.__name__)
    def __get__(self, instance, owner):
        if instance is None:
            return self
        return instance.__dict__.get(self.name, self.default)
    def __set__(self, instance, value):
        instance.__dict__[self.name] = value
    def __delete__(self, instance):
        print("delete", self.name)
        del instance.__dict__[self.name]
class Item:
    size = Typed("int", 0)
    weight = Typed("int", 1)
i = Item()
print(i.size, i.weight)
i.size = 4
print(i.size, i.weight)
del i.size
print(i.size)
print(Item.size.kind)

class lazy:
    def __init__(self, function):
        self.function = function
        self.name = function.__name__
    def __get__(self, obj, owner=None):
        if obj is None:
            return self
        value = self.function(obj)
        obj.__dict__[self.name] = value
        return value
class Circle:
    def __init__(self, r): self.r = r
    @lazy
    def area(self):
        print("computing")
        return 3 * self.r * self.r
c = Circle(2)
print(c.area, c.area)
d = Circle(3)
print(d.area)
d.area = 5
print(d.area, c.area)

class NonNeg:
    def __init__(self, default): self.default = default
    def __set_name__(self, owner, name): self.key = name
    def __set__(self, instance, value):
        if value < 0: raise ValueError("negative " + self.key)
        instance.__dict__[self.key] = value
class Acc:
    balance = NonNeg(0)
    def __init__(self, b): self.balance = b
a = Acc(5)
a.balance -= 3
print(a.balance, a.__dict__)
try: a.balance -= 3
except ValueError as e: print(e)
class Celsius:
    def __get__(self, obj, cls): return (obj.fahrenheit - 32) * 5 / 9
    def __set__(self, obj, value): obj.fahrenheit = value * 9 / 5 + 32
class Temp:
    celsius = Celsius()
    def __init__(self, f): self.fahrenheit = f
t = Temp(212)
print(t.celsius); t.celsius = 0; print(t.fahrenheit)
class Sub(Temp): pass
s = Sub(50.0); print(s.celsius)
class Method:
    def __init__(self, f): self.f = f
    def __get__(self, obj, cls):
        return lambda *args: self.f(obj, *args)
class K:
    def __init__(self, v): self.v = v
    @Method
    def add(self, x): return self.v + x
print(K(4).add(5))
class Count:
    def __init__(self): self.n = 0
    def __get__(self, obj, cls=None):
        self.n += 1
        return self.n
class W: hits = Count()
print(W().hits, W().hits, W.hits)

# A small ORM-like model
class Field:
    def __init__(self, default=None, required=False):
        self.default = default
        self.required = required
    def __set_name__(self, owner, name):
        self.name = name
        self.storage = "_" + name
        owner._fields.append(name)
    def __get__(self, obj, owner):
        if obj is None: return self
        return getattr(obj, self.storage, self.default)
    def __set__(self, obj, value):
        self.validate(value)
        setattr(obj, self.storage, value)
    def validate(self, value):
        if self.required and value is None:
            raise ValueError(f"{self.name} is required")
class Integer(Field):
    def validate(self, value):
        super().validate(value)
        if not isinstance(value, int):
            raise TypeError(f"{self.name} must be int")
class Text(Field):
    def validate(self, value):
        super().validate(value)
        if not isinstance(value, str):
            raise TypeError(f"{self.name} must be str")
class User:
    _fields = []
    name = Text(required=True)
    age = Integer(0)
    def __init__(self, **values):
        for key, value in values.items():
            setattr(self, key, value)
    def as_dict(self):
        return {f: getattr(self, f) for f in self._fields}
u = User(name="Ann", age=30)
print(u.name, u.age, u.as_dict(), User._fields)
for bad in [5, "x"]:
    try:
        u.age = bad
        print("ok", u.age)
    except TypeError as e:
        print(e)
print(User(name="Bob").age)
