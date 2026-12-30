# Programs that use many parts of the compiler and the library together.
from collections import Counter, defaultdict, deque, OrderedDict
c = Counter("mississippi")
print(c.most_common(2), sum(c.values(), 100), frozenset(c) == frozenset("misp"))
print(sum([Counter("ab"), Counter("bc")], Counter()))
d = defaultdict(list)
for word in "apple avocado banana blueberry cherry".split():
    first, *rest = word
    d[first].append("".join(rest))
print(dict(d), "b" in d)
q = deque(range(5), maxlen=3)
q.append(2 ** 70)
print(tuple(q), 3 in q, sum(q, 1))
o = OrderedDict([("x", 1), ("y", 2)])
o.move_to_end("x")
print(list(o), o.popitem())
groups = defaultdict(set)
for k, v in [("a", 1), ("b", 2), ("a", 3)]:
    groups[k].add(v)
print({k: frozenset(v) for k, v in groups.items()})
from itertools import *
print(list(combinations("abc", 2)), list(permutations(range(3), 2))[:3])
print([sum(row, 10) for row in combinations([1, 2, 3], 2)])
print(["".join(p) for p in product("ab", repeat=2)], list(batched("abcde", 2)))
print({frozenset(p) for p in permutations([1, 2])} == {frozenset([1, 2])})
print([k + str(len(list(g))) for k, g in groupby("aaabbc")], list(islice(count(2 ** 64), 2)))
print(list(zip_longest("ab", [1], fillvalue=0)), list(accumulate([1, 2, 3])), list(chain("ab", "cd")))
print([x for x in takewhile(lambda x: x in range(4), count())])
a, b = tee([1, 2, 3])
print(list(a), sum(b, 0.5))
print(max(combinations([3, 1, 2], 2)), tuple(chain.from_iterable([(1, 2), (3,)])))
from datetime import date, datetime, timedelta, timezone
import cmath
d = date(2024, 2, 28)
days = [d + timedelta(days=n) for n in range(3)]
print([str(x) for x in days], days[2] - days[0], sum([timedelta(hours=1), timedelta(hours=2)], timedelta()))
print("{:%Y-%m-%d} {}".format(d, d.isoformat()), f"{datetime(2024, 1, 2, 3, 4):%H:%M}")
print(frozenset(days) == frozenset(days), max(days), {d: "x"}[date(2024, 2, 28)])
y, m, *rest = str(d).split("-")
print(y, m, rest, "2024-02-28".startswith((y, m)), str(d).translate(str.maketrans("-", "/")))
print(datetime.strptime("2024-05-06 07:08", "%Y-%m-%d %H:%M"), datetime(2024, 1, 1, tzinfo=timezone.utc))
print(cmath.polar(1j)[0], round(10 ** -d.month, 3), d.year in range(2000, 2100))
class Shape:
    def __str__(self):
        raise NotImplementedError("sub")
class Point:
    def __init__(self, *xs): self.xs = xs
    def __eq__(self, o): return self.xs == o.xs
    def __hash__(self): return hash(self.xs)
    def __format__(self, spec): return "<" + spec + ">"
    def __radd__(self, o): return o + self.xs[0]
print("{:abc}".format(Point(1)), len({Point(1, 2), Point(1, 2)}), Point(1) in frozenset([Point(1)]))
try:
    print(str(Shape()))
except NotImplementedError as e:
    print("E", e)
print(sum([Point(1), Point(2)], 5))
def f(*args): return len(args)
print(f(*tuple([1, 2, 3])), min((3, 1), (2, 5)), isinstance((1,), tuple), sorted({"b": 1, "a": 2}.items()))
x = tuple(int(c) for c in "123")
print(x, x[::-1], x == (1, 2, 3), {x: 1}[(1, 2, 3)], "%d-%d-%d" % x, " ".join(map(str, x)))
