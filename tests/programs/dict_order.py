import copy, json


class Positive:
    def __set_name__(self, owner, name):
        self.key = "_" + name

    def __get__(self, obj, owner):
        return getattr(obj, self.key)

    def __set__(self, obj, value):
        setattr(obj, self.key, value)


class Box:
    width = Positive()
    height = Positive()

    def __init__(self, width, height, label=None):
        self.width = width
        if label is not None:
            self.label = label
        self.height = height


print(Box(1, 2).__dict__, Box(1, 2, "b").__dict__)


class Late:
    def __init__(self, first):
        if first:
            self.b = 1
            self.a = 2
        else:
            self.a = 3
            self.b = 4
        self.start()

    def start(self):
        self.c = 5


print(Late(True).__dict__, Late(False).__dict__)
x = Late(True)
del x.b
print(x.__dict__)
x.b = 7
x.a = 8
x.d = "new"
print(x.__dict__, list(x.__dict__), copy.copy(x).__dict__, copy.deepcopy(x).__dict__)


class Base:
    def __init__(self):
        self.base = 1.5


class Child(Base):
    def __init__(self):
        self.child = [1]
        super().__init__()
        self.other = self.child


class Second(Base):
    def __init__(self):
        super().__init__()
        self.second = "x"


def show(obj):
    return ", ".join(f"{k}={v!r}" for k, v in obj.__dict__.items())


for obj in [Base(), Child(), Second()]:
    print(type(obj).__name__, show(obj))


class Loaded:
    def __init__(self, **values):
        for key, value in values.items():
            setattr(self, key, value)


print(Loaded(z=1, y=2, x=3).__dict__, Loaded(x=1, z=2).__dict__)
print(json.dumps(Loaded(y="a", x="b").__dict__))


class Empty:
    def set(self):
        self.q = 1
        self.p = 2
        return self


print(Empty().__dict__, Empty().set().__dict__)


class Left:
    def left(self): self.l = 1


class Right:
    def right(self): self.r = 2


class Both(Left, Right):
    def __init__(self):
        self.right()
        self.left()
        self.own = 3


print(Both().__dict__)
r = Right()
r.right()
print(r.r)


class Failure(Exception):
    def __init__(self, text, code):
        super().__init__(text)
        self.text = text
        self.code = code


try:
    raise Failure("t", 3)
except Failure as error:
    print(error.code, error)


def f(): f.calls += 1


f.name = "f"
f.calls = 0
f()
print(f.__dict__)

def deco(fn):
    def inner(): inner.calls += 1
    inner.original = 5
    inner.calls = 0
    return inner
@deco
def h(): pass
h()
print(h.__dict__)
def z(): pass
z.z = 1; z.b = 2; z.a = 3; z.z = 4
print(z.__dict__, list(z.__dict__))
