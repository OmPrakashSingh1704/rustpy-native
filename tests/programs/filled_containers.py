# Functions that fill containers, also those that are defaults.
class Tree:
    def __init__(self, v, kids=()): self.v, self.kids = v, list(kids)


def walk(node, out):
    out.append(node.v)
    for kid in node.kids: walk(kid, out)


found = []
walk(Tree(1, [Tree(2), Tree(3, [Tree(4)])]), found)
print(found)


def f(x, seen=[]):
    seen.append(x)
    return seen


print(f(1), f(2), f(3, []))


def count(words, table):
    for w in words: table[w] = table.get(w, 0) + 1
    return table


print(count("a b a".split(), {}))


def memo(n, cache={}):
    if n < 2: return n
    if n not in cache: cache[n] = memo(n - 1) + memo(n - 2)
    return cache[n]


print(memo(50))


def size(x, seen=[]): return len(seen) + x


print(size(1), size(2, [3]))


def fill(a, b, c):
    a.add("x")
    b.append((1, a))
    c.update({1: [2]})


a, b, c = set(), [], {}
fill(a, b, c)
print(a, b, c)


def nothing(xs):
    for x in xs: print(x)
    return len(xs)


print(nothing([]), nothing([]))


def outer():
    result = []

    def go(n, acc):
        if n == 0:
            result.append(acc[:])
            return
        acc.append(n)
        go(n - 1, acc)
        acc.pop()
    go(3, [])
    return result


print(outer())


class Stack:
    def __init__(self, items=[]): self.items = items
    def push(self, x): self.items.append(x)


s = Stack()
s.push("a")
print(s.items, Stack().items)


def perms(xs, cur, out):
    if not xs:
        out.append(cur)
        return
    for i in range(len(xs)): perms(xs[:i] + xs[i + 1:], cur + [xs[i]], out)


r = []
perms([1, 2, 3], [], r)
print(r)


def add(table, key, word): table.setdefault(key, []).append(word)


groups = {}
for w in ["a", "bb", "c"]: add(groups, len(w), w)
print(groups)


def put(xs): xs.append(1)
def put_text(xs): xs.append("a")


both = []
put(both)
put_text(both)
print(both)


def yields(xs):
    xs.append(1)
    yield xs


empty = []
for x in yields(empty): print(x)
