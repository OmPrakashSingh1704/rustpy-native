# Library functions with a quick way for the usual case, and what must not take it.
from collections import Counter, deque
from datetime import date, datetime, timedelta, timezone
from functools import lru_cache, cache
from itertools import permutations

# ---- divmod() with constants and variables ----
total = 0
for n in (0, 1, -1, 6, 7, -7, -8, 1461, -1462, 2**62, -2**62, 2**63 - 1, -2**63, 10**30, -10**30):
    q, r = divmod(n, 7)
    a, b = divmod(n, -7)
    c, d = divmod(n, 10**20)
    print(n, q, r, a, b, c, d, n // 7, n % 7, n // 1461, n % 1461)
    pair = divmod(n, 1461)
    print(pair, pair[0] * 1461 + pair[1] == n)
for x in (7.5, -7.5):
    q, r = divmod(x, 2)
    print(q, r)
q = [0, 1, 2, 3]
i = 0
i, q[i] = divmod(17, 5)
print(i, q)
try:
    q, r = divmod(5, total)
except ZeroDivisionError:
    print("division by zero", q)

# ---- permutations ----
items = ["a", "b", "c"]
print(list(permutations(items)), items)
print(list(permutations(items, 2)))
print(list(permutations(items, 0)), list(permutations(items, 4)), list(permutations([], 0)))
print(["".join(p) for p in permutations("abcd", 3)])
print(len(set(permutations(range(6)))), sum(p[0] * p[5] for p in permutations(range(6))))


# ---- Caches ----
calls = 0


@cache
def maybe(n):
    global calls
    calls += 1
    return None if n % 2 else str(n)


print([maybe(n) for n in (1, 2, 1, 2, 3, 3)], calls, maybe.cache_info())


@lru_cache(maxsize=2)
def square(n):
    global calls
    calls += 1
    return n * n


print([square(n) for n in (1, 2, 1, 3, 1, 2)], calls, square.cache_info())


@lru_cache(maxsize=None)
def ways(n, k=2):
    return 1 if n < 2 else ways(n - 1, k) + ways(n - 2, k)


print(ways(90), ways(90, 3), ways.cache_info().hits)

# ---- Counter ----
words = "the cat and the dog and the bird".split()
counts = Counter(words)
print(counts, counts.most_common(2), words)
counts.update(["cat", "emu"])
counts.update({"cat": 10**20})
counts.update(["cat"])
print(counts["cat"], counts["none"], list(counts))
print(Counter([3, 1, 3, 10**25, 10**25]), Counter([]), Counter("hello"), Counter([1.5, 1.5, 2.0]))
print(Counter([(1, 2), (1, 2)]), Counter([True, False, True]), Counter(["a", None, "a"]))
low = Counter([1, 1, 2])
low.subtract([1, 2, 2])
low.update([2, 2])
print(low)

# ---- deque ----
d = deque(range(40), maxlen=30)
for i in range(1000):
    d.append(i)
    if i % 3 == 0:
        d.appendleft(d.pop())
    if i % 7 == 0:
        d.popleft()
print(len(d), sum(d), d[0], d[-1])

# ---- Dates ----
for n in (1, 59, 60, 365, 366, 1461, 36524, 36525, 146097, 146098, 719163, 738000, 3652059):
    day = date.fromordinal(n)
    print(day, day.toordinal(), day.weekday(), day.isocalendar()[1])
start = datetime(2024, 2, 28, 23, 59, 59, 999999)
for step in (timedelta(microseconds=1), timedelta(days=1), timedelta(days=2), timedelta(weeks=-300), timedelta(hours=1.5),
             timedelta(days=0.1, seconds=0.3), timedelta(1, 2, 3, 4, 5, 6, 7), timedelta(milliseconds=-1)):
    moved = start + step
    print(moved, moved - start == step, step, start - step, step.total_seconds())
print(datetime(1, 1, 1), datetime.max, datetime.max - datetime.min)
print(datetime(2024, 1, 1, tzinfo=timezone.utc) - datetime(1969, 12, 31, 23, tzinfo=timezone.utc))
for fails in (lambda: str(datetime.max + timedelta(microseconds=1)), lambda: str(datetime.min - timedelta(microseconds=1)),
              lambda: str(date.max + timedelta(1)), lambda: str(timedelta(10**9)), lambda: str(timedelta.max + timedelta(1)),
              lambda: str(datetime.min + timedelta.max)):
    try:
        print(fails())
    except OverflowError as error:
        print(error)

# ---- Blocks of memory of every size, that grow and shrink ----
kept = []
for size in range(0, 200):
    row = [size]
    for i in range(size):
        row.append(i)
    kept.append(row[size // 2:])
    if size % 3 == 0:
        kept[size // 2] = kept[size // 2][:2]
print(sum(sum(row) for row in kept), sum(len(row) for row in kept))
