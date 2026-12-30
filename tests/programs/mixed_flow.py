def f(v, n):
    if isinstance(v, int):
        v = v + 1
        print(v)
        v = "now text"
        print(v.upper())
        for i in range(n):
            print(v)
            v = i if isinstance(v, str) else "s"
    else:
        while not isinstance(v, int):
            print("w", v)
            v = 3
    return v
print(f(1, 3), f("a", 1), f([1], 0))
x = [1, "a", None]
def side():
    global y
    y = "changed"
    return True
y = x[0]
if isinstance(y, int) and side():
    print(y)
y = x[0]
if isinstance(y, int):
    side()
    try: print(y + 1)
    except TypeError as e: print(e)
def outer(v):
    def inner():
        nonlocal v
        v = "inner"
    if isinstance(v, int):
        inner()
        return v
    return "no"
print(outer(x[0]))
z = x[1]
z = z if z is not None else 0
print(z)
for item in x:
    if item is None: continue
    if isinstance(item, str):
        print(item * 2); continue
    print(item * 2)
def early(v):
    if v is None or isinstance(v, str): return "early"
    return v + 1
print([early(i) for i in x])
def early2(v):
    if not isinstance(v, (int, float)): return v
    try:
        v = v / 0
    except ZeroDivisionError:
        v = "div"
    return v
print([early2(i) for i in x])
k = 0
while k != "stop":
    k = k + 1 if k < 3 else "stop"
print(k)
def opt(v=None, w="d"):
    v = v or w
    return v
print(opt(), opt(5), opt(0), opt([1][1:], [1]))
n = x[0] if len(x) == 3 else x[1]
n = n and "t"
print(n, not x[2], bool(x[1]))
with_walrus = [w for i in x if (w := i)]
print(with_walrus)
del n
try: print(n)
except NameError as e: print("deleted")
print(isinstance(True, int), isinstance(x[0], bool), isinstance([True, "a"][0], int), [True, 1.0, "z"][0] + 1)
