class Matrix:
    def __new__(cls, rows):
        self = super().__new__(cls)
        self.made = len(rows)
        return self

    def __init__(self, rows):
        self.rows = rows

    def __matmul__(self, other):
        columns = list(zip(*other.rows))
        return Matrix([[sum(a * b for a, b in zip(row, column)) for column in columns] for row in self.rows])

    def trace(self):
        total = 0
        for i in range(len(self.rows)):
            total += self.rows[i][i]
        return total


class Logged:
    def __init__(self):
        self.changes = 0
        self.value = 0

    def __setattr__(self, name, value):
        object.__setattr__(self, name, value)
        if name == "value":
            object.__setattr__(self, "changes", self.changes + 1)


m = Matrix([[1, 2], [3, 4]])
print((m @ m).rows, (m @ m).trace(), m.made, [*zip(*m.rows)])
log = Logged()
for i in range(4):
    for j in range(i):
        log.value += m.rows[i % 2][j % 2]
print(log.value, log.changes)


def numbers(n):
    for i in range(n):
        yield i if i % 2 else str(i)
    return n * 2


it = numbers(4)
print(next(it), 3 in it, next(it, None), list(zip(*[[1, 2], [3, 4]])))
g = numbers(1)
next(g)
try:
    next(g)
except StopIteration as e:
    print("value", e.value)
items = [5, 6, 7]
ends = iter(items.pop, 5)
print(list(ends), items)
del items
items = "now text"
print(items.upper(), [0, *range(3), *"ab"], {*"aab"} == {"a", "b"}, id(m) == id(m), ascii("é"))


def describe(x):
    if isinstance(x, Matrix):
        return x.trace()
    if isinstance(x, (int, float)):
        return x + 1
    return callable(x)


print(describe(m), describe(2), describe(2.5), describe(len), describe("s"))
for template in ("{0.made}-{1[0]}", "{1}{0.rows[0]}"):
    print(template.format(m, [8, 9]))
match m.__dict__:
    case {"made": n, **rest}:
        print(n, rest)
