# Removing the first and the last items of dicts, as caches and stacks do.
d = {"a": 1, "b": 2, "c": 3}
print(d.popitem(), d, len(d))
d["d"] = 4
key, value = d.popitem()
print(key, value, d)
del d["a"]
print(next(iter(d)), d.popitem(), d)
try:
    d.popitem()
except KeyError as e:
    print("KeyError", e)
d["x"] = 5
print(d, d.popitem())

lists = {1: [1], 2: [2]}
_, last = lists.popitem()
last.append(3)
print(last, lists)

cache = {}
for i in range(20000):
    cache[i] = str(i)
    if len(cache) > 5000:
        cache.pop(next(iter(cache)))
print(len(cache), next(iter(cache)), cache.popitem())

stack = {i: i * i for i in range(10)}
for i in (9, 7, 8, 3):
    del stack[i]
total = 0
for i in range(20000):
    stack[100 + i] = i
    total += stack.popitem()[1]
print(total, stack)
copied = stack.copy()
while stack:
    print(stack.popitem(), end=" ")
print(copied, stack)
for i in list(copied):
    if i % 2 == 0:
        del copied[i]
print(copied, next(iter(copied)), copied.popitem(), list(copied))
copied.clear()
copied[1] = 2
print(copied)

mixed = {1: "a", "b": 2.5, (1, 2): None}
while mixed:
    k, v = mixed.popitem()
    print(k, v)
