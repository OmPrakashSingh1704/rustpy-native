# Sorting has a direct way for lists of numbers and texts. Equal items keep their order.
import random
from itertools import permutations

random.seed(5)
ints = [random.randint(-50, 50) for _ in range(300)]
bigs = [random.choice([-1, 1]) * 10 ** random.randint(0, 30) + random.randint(0, 3) for _ in range(300)]
floats = [round(random.uniform(-9, 9), 1) for _ in range(300)] + [0.0, -0.0, float("inf"), -float("inf"), 0.0, -0.0]
words = ["".join(random.choice("abé😀 Z") for _ in range(random.randint(0, 4))) for _ in range(300)]
for items in (ints, bigs, floats, words):
    for reverse in (False, True):
        a = sorted(items, reverse=reverse)
        b = list(items)
        b.sort(reverse=reverse)
        c = sorted(items, key=lambda x: x, reverse=reverse)
        print(a == b == c, str(a) == str(c), a)
print(sorted([]), sorted([5]), sorted([True, False, True]), sorted([2**62, -2**62, 2**63 - 1, -2**63], reverse=True))


# ---- Order of equal keys ----
class Item:
    def __init__(self, key, number):
        self.key = key
        self.number = number


for keys in (ints, floats, words, bigs):
    rows = [Item(key, i) for i, key in enumerate(keys)]
    print([row.number for row in sorted(rows, key=lambda row: row.key)])
    rows.sort(key=lambda row: row.key, reverse=True)
    print([row.number for row in rows])
pairs = [(word, len(word)) for word in words]
print(sorted(pairs, key=lambda pair: pair[1]) == sorted(pairs, key=lambda pair: (pair[1], 0)))
print([w for _, w in sorted(zip(ints, words))][:20])

# ---- What has no direct way ----
print(sorted([3, 1.5, True, 10**20, -2]), sorted([[2, 1], [1, 9], [1]]), sorted([b"b", b"a"]))
for items in ([1, None, 2], ["b", None]):
    for reverse in (False, True):
        try:
            print(sorted(items, reverse=reverse))
        except TypeError as error:
            print(error)
        try:
            print(sorted([0, 1], key=lambda i: items[i], reverse=reverse))
        except TypeError as error:
            print(error)

# ---- Tuples of slices ----
row = ["a", "b", "c", "d"]
print(tuple(row[1:3]), tuple(row[:]), tuple(row[-2:]), tuple(row[3:1]), tuple(row[:99]), tuple(row[::2]), row)
numbers = [10**20, 2, 3]
print(tuple(numbers[:2]), tuple([1.5, None][:1]), tuple("text"[1:3]), tuple((1, 2, 3)[1:]))
nested = tuple([[1], [2]][:1])
nested[0].append(5)
print(nested, len(list(permutations(range(6), 3))))

# ---- Single characters are never freed ----
text = "hello wörld"
kept = [text[i % 11] for i in range(40)]
print("".join(kept), sum(text[i % 11] == "o" for i in range(1000)), kept.count("ö"))
