# Tuples with items of different types.

t = (1, "a", 2.5, None)
for i in range(4):
    print(t[i])
for x in t:
    print(x, x == 1)
print([x for x in t], "a" in t, list(t))
for i, x in enumerate(t):
    print(i, x)

t = (1, [2], "x", (3, 4))
i = 1
x = t[i]
if isinstance(x, list):
    x.append(9)
print(t)
for y in t:
    print(y)

a = (1, "a")
b = (1, (2, "b"), (3, 4, 5))
for x in b:
    print(x)
for x, y in zip(a, b):
    print(x, y)
print(sorted((3, 1, 2)), max((1, 2.5)), a.count("a"), a.index("a"))
