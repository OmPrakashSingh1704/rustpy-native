# Properties, static methods, class methods and other decorators in classes.


class Temperature:
    count = 0
    unit = "C"

    def __init__(self, celsius):
        self._celsius = celsius
        Temperature.count += 1

    @property
    def celsius(self):
        return self._celsius

    @celsius.setter
    def celsius(self, value):
        if value < -273.15:
            raise ValueError(f"too cold: {value}")
        self._celsius = value

    @property
    def fahrenheit(self):
        return self._celsius * 9 / 5 + 32

    @fahrenheit.setter
    def fahrenheit(self, value):
        self.celsius = (value - 32) * 5 / 9

    @staticmethod
    def freezing():
        return 0.0

    @staticmethod
    def mix(a, b=10.0, *more):
        return (a + b + sum(more)) / (2 + len(more))

    @classmethod
    def from_fahrenheit(cls, value):
        return cls((value - 32) * 5 / 9)

    @classmethod
    def describe(cls, prefix="class"):
        return f"{prefix} {cls.__name__} in {cls.unit}, {cls.freezing()}"

    def __repr__(self):
        return f"{type(self).__name__}({self._celsius:.1f})"


class Kelvin(Temperature):
    unit = "K"

    @staticmethod
    def freezing():
        return 273.15

    @property
    def fahrenheit(self):
        return -1.0


t = Temperature(20.0)
print(t.celsius, t.fahrenheit)
t.celsius = 25.0
t.celsius += 5
print(t.celsius, t)
t.fahrenheit = 212.0
print(t)
t.fahrenheit += 18
print(t, t.fahrenheit)
try:
    t.celsius = -300.0
except ValueError as error:
    print("error:", error)
print(t.celsius)
print(Temperature.freezing(), t.freezing(), Temperature.mix(1.0), t.mix(1.0, 2.0), Temperature.mix(1.0, 2.0, 3.0, 4.0))
print(Temperature.from_fahrenheit(32.0), Kelvin.from_fahrenheit(212.0), t.from_fahrenheit(14.0))
print(Temperature.describe(), Kelvin.describe("sub"), Kelvin(1.0).describe(prefix="object"))
print(Temperature.count)
things = [Temperature(1.0), Kelvin(2.0)]
for thing in things:
    print(thing, thing.fahrenheit, thing.freezing(), thing.describe(), thing.from_fahrenheit(32.0))
make = Temperature.from_fahrenheit
print(make(50.0))
freeze = t.freezing
print(freeze(), [f() for f in [Temperature.freezing, Kelvin.freezing]])


def logged(function):
    def wrapper(*args, **kwargs):
        print("call", function.__name__, len(args), sorted(kwargs))
        return function(*args, **kwargs)
    return wrapper


def repeat(times):
    def decorator(function):
        def wrapper(self, *args):
            result = function(self, *args)
            for _ in range(times - 1):
                result = function(self, *args)
            return result
        return wrapper
    return decorator


class Account:
    def __init__(self, owner, balance=0):
        self.owner = owner
        self.balance = balance

    @logged
    def deposit(self, amount, note=""):
        self.balance += amount
        return f"{self.owner}: {self.balance} {note}"

    @repeat(3)
    @logged
    def step(self, by):
        self.balance += by
        return self.balance

    @property
    @logged
    def rich(self):
        return self.balance > 100

    @staticmethod
    @logged
    def rate(x):
        return x * 2

    @classmethod
    @logged
    def named(cls, name):
        return cls(name, 7)

    @logged
    def __len__(self):
        return self.balance


a = Account("Ann")
print(a.deposit(5))
print(a.deposit(6, note="hi"))
print(a.step(2), a.balance)
print(a.rich)
print(Account.rate(4), a.rate(1.5))
b = Account.named("Bob")
print(b.owner, b.balance, len(b))


def register(cls):
    print("register", cls.__name__)
    registry.append(cls)
    return cls


registry = []


@register
class First:
    label = "first"

    def __init__(self, x=1):
        self.x = x

    def show(self):
        return f"{self.label} {self.x}"


@register
class Second(First):
    label = "second"

    def copy(self):
        return Second(self.x + 1)


print(First().show(), Second(5).copy().show(), Second.label)
for cls in registry:
    print(cls.__name__, cls(3).show(), cls.label)
print(isinstance(Second(), First), isinstance(First(), Second))


class Shape:
    def area(self):
        return 0

    size = area
    twice = 3

    def _get(self):
        return self.area() + 1

    def _set(self, value):
        print("set", value)

    extra = property(_get, _set)


class Square(Shape):
    def __init__(self, side):
        self.side = side

    def area(self):
        return self.side * self.side


s = Square(3)
print(s.area(), s.size(), s.extra, s.twice)
s.extra = 5


class Private:
    __hidden = 1

    def __init__(self):
        self.__value = 2

    def __secret(self):
        return self.__value + self.__hidden

    def show(self):
        return self.__secret()


class Private2(Private):
    def __init__(self):
        super().__init__()
        self.__value = "other"

    def show2(self):
        return self.__value


p = Private2()
print(p.show(), p.show2(), p._Private__value)
