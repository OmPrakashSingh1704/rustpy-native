# x[a:b] = values and del x[a:b]
def fresh():
    return [0, 1, 2, 3, 4, 5, 6, 7]
for a, b in [(1, 3), (None, 2), (5, None), (-2, None), (6, 2), (3, 3), (None, None), (100, 200), (-100, 1)]:
    x = fresh()
    x[a:b] = [70, 80, 90]
    y = fresh()
    del y[a:b]
    print(a, b, x, y)
for s in [2, 3, -1, -2]:
    y = fresh()
    del y[::s]
    x = fresh()
    x[::s] = [9] * len(x[::s])
    z = fresh()
    del z[6:1:s]
    print(s, x, y, z)
x = fresh()
x[1:3] = (n * n for n in range(4))
print(x)
x[:] = x[:2]
print(x)
x[1:1] = x
print(x)
try:
    x[::2] = [1]
except ValueError as error:
    print(error)
words = ["a", "b"]
alias = words
words[:1] = "xyz"
print(alias)
