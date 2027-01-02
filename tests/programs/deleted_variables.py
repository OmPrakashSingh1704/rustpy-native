x = 5
print(x)
del x
x = "a"
print(x.upper())
def f():
    y = [1]
    del y
    y = "text"
    return y.upper()
print(f())

def f(flag):
    x = 5
    print(x + 1)
    del x
    x = "a"
    print(x.upper())
    for i in range(2):
        y = i
        del y
        y = str(i)
        print(y + "!")
    return x
print(f(True))
n = 3
def g():
    return n
del n
n = "s"
print(g())
def h():
    v = 1
    k = lambda: v
    del v
    v = "q"
    return k()
print(h())
data = [1, 2]
total = sum(data)
del data
data = {"a": total}
print(data["a"])

def f(items):
    for x in items:
        y = [x]
        print(y)
        del y
        y = {str(x): 1}
        print(y)
    del items
    items = {"a": [1]}
    for k in items: print(k, items[k])
    z = [1]
    w = [z[0] + i for i in z]
    del z, w
    z, w = "a", "b"
    z = z + w
    return z
print(f([1, 2]))
q = [1]
del q
q = ["a"]
print(q)

from dataclasses import dataclass, field
@dataclass
class P:
    x: int
    y: int = 7
    name: str = "n"
    tags: list = field(default_factory=list)
p = P(1, 2, "q")
print(p, P.y)
del p.y
print(p.y, p)
p.y = 3
print(p.y, P(1).y, P.name)
del p.x
try: print(p.x)
except AttributeError as e: print(e)
