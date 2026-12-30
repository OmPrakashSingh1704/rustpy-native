import random


class Key:
    def __init__(self, n):
        self.n = n

    def __hash__(self):
        return self.n % 3

    def __eq__(self, other):
        return self.n == other.n


# Small dicts have no hash table, so what matters is what happens around that size.
def change(keys, rounds):
    d = {}
    log = 0
    for i in range(rounds):
        key = keys[random.randrange(len(keys))]
        what = random.randrange(6)
        if what < 3:
            d[key] = i
        elif what == 3:
            log = log * 31 % 1000003 + d.pop(key, -1)
        elif what == 4 and key in d:
            del d[key]
        elif what == 5 and d and i % 5 == 0:
            log += d.popitem()[1]
        log = (log * 7 + len(d) + d.get(key, 5)) % 1000003
    return log, list(d.values()), sum(1 for key in keys if key in d)


random.seed(3)
for size in (3, 7, 8, 9, 12, 17, 40):
    print(size, change(list(range(size)), 3000))
    print(size, change([f"key {i}" for i in range(size)], 3000))
    print(size, change([i / 2 for i in range(size)], 1000))
    print(size, change([(i, str(i)) for i in range(size)], 1000))
    print(size, change([Key(i) for i in range(size)], 1000))
    print(size, change([None if i == 0 else str(i) for i in range(size)], 1000))
    print(size, change([i if i % 2 else str(i) for i in range(size)], 1000))

d = {i: i for i in range(8)}
copy = dict(d)
d[8] = 8
print(d == copy, len(copy), 8 in copy, 8 in d, list(d) == list(range(9)), {**copy, 8: 8} == d)
for i in range(9):
    del d[i]
    d[i + 100] = i
print(d)
d.clear()
d[1] = 1
print(d, d | {2: 2}, d.setdefault(3, 4), d)
try:
    for key in copy:
        copy[key + 100] = 1
except RuntimeError as error:
    print(error)


# The value of a variable before it changes in the same expression
def order(x, y):
    a = x + (x := y)
    b = [x, y][0] * 2 + y
    items = [x, (x := 1), x]
    return a, b, items, x


print(order(1, 2.5), order(2.5, 1), order("a", "b"))
