class Entered:
    def __enter__(self): return 7
    def __exit__(self, *details): pass

def f():
    x = [1]
    del x
    x = "a"
    for x in range(3): pass
    print(x)
    for i, (x, y) in enumerate([(5, 6)]): print(x)
    x, z = ["p", "q"]
    print(x, z)
    with Entered() as x: print(x)
    print(x + 1)
    x: int = 4
    x += 1
    if (x := x + 1) > 2: print(x)
    print([x for x in range(2)], x, {x: x for _ in "a"}, (lambda: 1)())
f()
x = [1]
del x
x = "s"
for x in [1, 2]: print(x)
print(x)
import math as m
del m
m = 5
print(m)
def g(x=3):
    del x
    x = "new"
    try: x += "!"
    finally: print(x)
    while x:
        x = x[1:]
    print(repr(x))
g()
