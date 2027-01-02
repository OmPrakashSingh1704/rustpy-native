# Loops in which lists are looked up once, and small functions inside of others.
def row_sum(a, i, n):
    s = 0
    for k in range(n):
        s += a[i][k]
    return s


rows = [[1, 2, 3], [4, 5, 6]]
print(row_sum(rows, 0, 3), row_sum(rows, -1, 3), row_sum(rows, 7, 0), row_sum(rows[:0], 7, 0))


def first_error(a, i, n):
    seen = []
    k = -1
    try:
        for k in range(n):
            a[1][0] += 1
            seen.append(k)
            a[i][k] = 0
    except IndexError as e:
        return k, seen, str(e)
    return k, seen, "fine"


print(first_error([[1, 2], [3, 4]], 0, 2), first_error([[1, 2], [3, 4]], 0, 3), first_error([[1], [2]], 5, 3))


def last_index(a, i, n):
    k = 100
    total = 0
    try:
        for k in range(5, 5 + n):
            total += a[i][k - 5]
    except IndexError as e:
        return k, total, str(e)
    return k, total


print(last_index(rows, 1, 3), last_index(rows, 1, 4), last_index(rows, 2, 1), last_index(rows, 2, 0))


def replace_rows(a, n):
    # The rows change while the loop runs.
    total = 0
    for k in range(n):
        total += a[0][k]
        a[0] = [total] * n
    return total, a


print(replace_rows([[1, 2, 3], [0]], 3))


def grow(a):
    for k in range(3):
        a.append(a[0] + k)
        a[-1] += a[len(a) - 2]
    return a


print(grow([1]), grow([5, 6]))


def shrink(a):
    try:
        for k in range(10):
            a.pop()
            a[1] += 1
    except IndexError as e:
        return a, str(e)


print(shrink([1, 2, 3, 4]))


def negative(a):
    out = []
    for k in range(3, -4, -1):
        out.append(a[k])
    for k in range(-len(a), len(a)):
        a[k] += k
    return out, a


print(negative([1, 2, 3, 4]))


def while_loop(a, n):
    i = 0
    total = 0
    while i < n and a[0][i] != 3:
        j = 0
        while j < n:
            if j % 2:
                total += a[1][j] * a[0][i]
            else:
                total -= a[1][j]
            j += 1
        i += 1
    return i, j if i else None, total


print(while_loop(rows, 3), while_loop([[3], [1]], 1))


def assigned_later(n):
    for k in range(n):
        if k > 0:
            total += items[0]
        else:
            items = [7, 8]
            total = 0
    return total


print(assigned_later(4))
try:
    print(assigned_later(0))
except UnboundLocalError as e:
    print(type(e).__name__)


def maybe(n, items):
    total = 0
    for k in range(n):
        if items is not None:
            total += items[1]
    return total


print(maybe(3, None), maybe(3, [1, 2]), maybe(0, [1]))


class Grid:
    def __init__(self, n):
        self.cells = [[i * n + j for j in range(n)] for i in range(n)]
        self.n = n

    def column(self, j):
        total = 0
        for i in range(self.n):
            total += self.cells[i][j]
        return total

    def swap(self, other):
        for i in range(self.n):
            self.cells[0][i], other.cells[0][i] = other.cells[0][i], self.cells[0][i]
            if i == 1:
                self.cells = other.cells
        return self.cells[0], other.cells[0]


print([Grid(4).column(j) for j in range(4)], Grid(3).swap(Grid(3)))


def multiply(a, b):
    n = len(a)
    out = [[0.0] * n for _ in range(n)]
    for i in range(n):
        for j in range(n):
            for k in range(n):
                out[i][j] += a[i][k] * b[k][j]
    return out


print(multiply([[1.5, 2.0], [0.5, 3.0]], [[2.0, 1.0], [4.0, 0.5]]))


# Small functions that call each other and themselves.
def is_even(n):
    return True if n == 0 else is_odd(n - 1)


def is_odd(n):
    return False if n == 0 else is_even(n - 1)


def fib(n):
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)


def power(x, n):
    return 1 if n == 0 else x * power(x, n - 1)


def deep(n):
    return 0 if n < 0 else 1 + deep(n + 1)


print([is_even(n) for n in range(7)], fib(20), power(7, 40), power(1.5, 9), power(-3, 41))
try:
    deep(0)
except RecursionError as e:
    print(type(e).__name__)


def checked(x):
    if x > 2:
        raise ValueError(f"{x} is too large")
    return [x]


def twice(x):
    return checked(x) + checked(x + 1)


def caught(x):
    try:
        return twice(x)
    except ValueError as e:
        return str(e)
    finally:
        print("done", x)


print(caught(1), caught(2), caught(3))


def pick(x):
    for i in range(3):
        if i == x:
            return "found " + str(i)
    return "none"


for x in range(2, 5):
    print(pick(x), pick(x - 2))

print(2 ** 62 % 8, -7 % 8, -7 // 8, -2 ** 70 % 1024, (2 ** 70 + 5) // 64, [n % 4 for n in range(-5, 5)], [n // 4 for n in range(-5, 5)])
big = 2 ** 61
print([big * 2 - 1 + i for i in range(3)], [-big * 2 - i for i in range(3)], big * 4 - 1, -big * 3, (big * 2 - 1) >> 3, -big >> 70)


def rounds(start, stop, step):
    count = 0
    last = 0
    for i in range(start, stop, step):
        count += 1
        last = i
        if count == 3:
            break
    return count, last


def ones(start, stop):
    count = 0
    for i in range(start, stop):
        count += 1
        if count == 3:
            break
    return count


low, high = -2 ** 63, 2 ** 63 - 1
for start, stop in [(0, 0), (0, 2), (5, 1), (low, high), (high - 2, high), (high, low), (low, low + 1), (-4, -2)]:
    print(ones(start, stop), [rounds(start, stop, step) for step in (1, 2, -1, -3, high, low + 1)])
try:
    rounds(1, 2, 0)
except ValueError as e:
    print(e)


def every_round(a, n):
    seen = []
    for k in range(n):
        try:
            a[5] = k
        except IndexError as e:
            seen.append(str(e) + str(k))
    return seen


def held_value(x, n):
    total = 2 ** 64
    for j in range(n):
        try:
            for k in range(n):
                x[1] = j * total
        except IndexError as e:
            total += j
    return x, total


def handled_in_round(x, n):
    total = 2 ** 64 - 2 ** 64
    for j in range(n):
        for k in range(n):
            try:
                x[3] = total
                total += x[0]
            except IndexError:
                x.append(k)
                total += 1
    return x, total


print(every_round([1], 3), held_value([1, 2], 3), held_value([1], 3), handled_in_round([1], 3))


def held_number(x, n):
    for j in range(n):
        try:
            for k in range(n):
                x[1] = j
        except IndexError as e:
            x[0] += j
    return x


print(held_number([2 ** 64, 2], 3), held_number([2 ** 64], 3))


def failing_rounds(a, n):
    failed = 0
    last = 0
    for k in range(n):
        try:
            last = a[5]
        except IndexError:
            failed += 1
    return failed, last


print(failing_rounds([1], 3), failing_rounds([1, 2, 3, 4, 5, 6], 3), failing_rounds([1], 0))
