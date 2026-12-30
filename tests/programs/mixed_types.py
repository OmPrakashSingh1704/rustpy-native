def number(text):
    try:
        return int(text)
    except ValueError:
        return text
values = [number(t) for t in "1 b 3 d".split()]
print(values)
total = 0
for v in values:
    if isinstance(v, int):
        total += v
    else:
        total += len(v)
print(total)
total = 0
for v in [1, 2.5, 3]:
    total += v
print(total)
def gen():
    yield 1
    yield "a"
    yield [1, "b"]
for g in gen():
    print(g)
print(list(gen()), next(gen()), next(iter([1][1:]), "none"))
g = gen()
print(next(g), next(g, None), next(g), next(g, "end"))
count = 0
def bump(by):
    global count
    count += by
bump(1); bump(2.5)
print(count)
def counter():
    state = "start"
    def step(x):
        nonlocal state
        old = state
        state = x
        return old
    return step
s = counter()
print(s(1), s("two"), s(None), s(3.5))
def kw(**options):
    return [(k, v) for k, v in options.items()]
print(kw(a=1, b="x", c=None))
def args(*a):
    for x in a:
        print(x, end=" ")
    print(a)
args(1, "a", 2.5)
t = (1, "a", 2.5)
for i in range(3):
    print(t[i])
a, *b = t
print(a, b)
x = 5 if len(values) > 2 else "five"
y = values and "yes" or 0
z = None or 3
print(x, y, z, x == 5, y != 0)
while True:
    x = "done" if x == 0 else (x - 1 if isinstance(x, int) else x)
    if x == "done":
        break
print(x)
ops = {"add": lambda a, b: a + b, "name": "calc", "n": 3}
print(ops["add"](1, 2), ops["name"], ops["n"])
data = {"users": [{"name": "A", "age": 3, "tags": ["x"]}, {"name": "B", "age": None, "tags": []}], "count": 2}
for u in data["users"]:
    print(u["name"], u["age"], u["tags"])
data["users"].append({"name": "C", "age": 1, "tags": ["q"]})
data["count"] += 1
print(data)
matrix = [[1, "a"], [2.5, None]]
print([[str(c) for c in row] for row in matrix], matrix[1][0] + 1)
s = {1, "a", 2.5}
s.add("b"); s.discard(1)
print(len(s), "b" in s, 1 in s, sorted(str(q) for q in s))
print(1 if "a" == 1 else 2, [1] == ["a"], {"a": 1} == {1: "a"}, (1,) == ("a",), {1} == {"a"}, [1, 2] == [1.0, 2.0])
print(max([3, 2.5], key=lambda q: -q), sorted([3, 2.5, 1], reverse=True))
print("%s %s" % (values[0], values[1]), str(values[1]) + "!")
