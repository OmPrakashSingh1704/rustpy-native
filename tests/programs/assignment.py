# Chained and starred assignment, del, := and slices.
x = y = 5
x += 1
print(x, y)
a = b = []
a.append("s")
print(a, b, a is b)
first = (second, third) = d = "p", "q"
print(first, second, third, d)
data = {}
data["k"] = z = items = [1.5]
z.append(2.5)
print(data, items)
order = [0, 0, 0]
i = order[i := 1] = 2
print(i, order)


class Node:
    count = 0

    def __init__(self, value):
        self.left = self.right = None
        self.value = self.original = value
        self.first, *self.rest = [value, value + 1, value + 2]


n = Node(1)
n.left = m = Node(2)
print(n.left.value, n.right is None, m.original, n.first, n.rest)
p = q = None
p = n
print(p.value, q is None)

a1, *b1 = [1, 2, 3]
*a2, b2 = [1, 2, 3]
a3, *b3, c3 = (1, "x", "y", 2.5)
a4, *b4 = [1]
a5, (b5, *c5), *d5 = 1, (2, 3), "x", "y"
*a6, b6, c6 = "a b c d".split()
print(a1, b1, a2, b2, a3, b3, c3, a4, b4, a5, b5, c5, d5, a6, b6, c6)
(e1, *e2) = (1, 2)
print(e1, e2)
*everything, = (1, 2)
print(everything)
for h, *t in [[1, 2, 3], [4]]:
    print(h, t)
for i, (word, *more) in enumerate([("a", "b", "c"), ("d", "e", "f")]):
    print(i, word, more)
print([t for h, *t in ["a b c".split(), ["d"]]])
low, *_, high = sorted([3, 1, 2])
low, high = high, low
print(low, high)
a1, *b1 = b1[1], a1, 8
print(a1, b1)

value = "a" + "b"
del value
value = "c" * 2
print(value)
for k in range(3):
    temp = [k]
    if k == 1:
        del temp
        continue
    print(temp)
one, two, table = "1" + "", "2", {"a": 1, "b": 2}
del one, table["a"], (two)
print(table)


def consume(text, n):
    copy = text + "!"
    del text
    while n > 0:
        text = str(n)
        n -= 1
        del text
    return copy


print(consume("a" * 3, 2))
shared = [1]


def drop():
    global shared
    del shared
    shared = [2, 3]


drop()
print(shared)

if (n1 := len("hello")) > 3:
    print(n1)
numbers = [5, 3, 8]
while numbers and (last := numbers.pop()) > 3:
    print("popped", last)
print(last, numbers)
print([half for v in [1, 2, 3, 4] if (half := v // 2) > 0], half)
print((w := "ab" + "c") + w, [t1 := "x" * 2, t1 + t1], (t2 := 3, t2))
s = "old" + "er"
print(s + (s := "new" + "er") + s)
lst = ["one" + "x"]
print(lst[0], (lst := ["two" + "y"])[0], lst[0], sep=(lst := ["-"])[0])
flag = False
if flag and (never := 1) or (other := 2):
    print(other)


def chunks(text):
    parts = []
    while (piece := text[:2]) != "":
        parts.append(piece)
        text = text[2:]
    return parts


print(chunks("abcdefg"), f"{(fs := 5)} {fs:>3}")
node = n
total = 0
while node := node.left:
    total += node.value
print(total)

letters = "abcdefgh"
number = list(range(8))
for lo, hi, step in [(0, 8, 2), (1, 7, 3), (7, 0, -1), (-1, -9, -2), (2, 5, -1), (-100, 100, 5), (100, -100, -3), (0, 8, 9223372036854775807)]:
    print(letters[lo:hi:step], number[lo:hi:step], end=" ")
print()
print(letters[::-1], letters[::2], letters[5::-1], letters[:5:-1], letters[1::3], letters[::], letters[2:4:], "añb"[::-1], ""[::-1])
print(number[::-1], number[::-3], [[1], [2], [3]][::2], [][::1] == [])
tup = (1, "a", 2.5, [3])
print(tup[1:], tup[:2], tup[::-1], tup[::2], tup[-2:], tup[5:], tup[:-1], tup[2:1])
print(tup + (4,), () + tup[:1], (1, 2) + (3, 4), tup[:1] + ("z" + "z",) + tup[3:])
pair = ("p" + "q", [1])
pair2 = pair + pair
pair2[1].append(2)
print(pair2, pair)
empty = ([], 1) + ({}, 2)
empty[0].append(1)
empty[2]["k"] = "v"
print(empty)
