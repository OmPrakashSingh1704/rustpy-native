# Tuples of any length in classes, generators and algorithms.

class Stack:
    empty = tuple([0][:0])
    def __init__(self, items=()):
        self.items = tuple(items)
    def push(self, x):
        return Stack(self.items + (x,))
    def __eq__(self, other):
        return self.items == other.items
    def __hash__(self):
        return hash(self.items)
    def __iter__(self):
        return iter(self.items)
s = Stack().push(1).push(2)
print(s.items, list(s), s == Stack([1, 2]), len({s, Stack([1, 2])}))
def chunks(xs, n):
    for i in range(0, len(xs), n):
        yield tuple(xs[i:i + n])
for c in chunks([1, 2, 3, 4, 5], 2):
    print(c, end=" ")
print()
print([a + b for a, b in chunks([1, 2, 3, 4], 2)])
def outer(xs):
    t = tuple(xs)
    def inner(i):
        return t[i]
    return inner
print(outer(["p", "q"])(1), (lambda t: t[0])(tuple([5])))
def combos(pool, r):
    pool = tuple(pool)
    n = len(pool)
    if r > n:
        return
    idx = list(range(r))
    yield tuple(pool[i] for i in idx)
    while True:
        for i in reversed(range(r)):
            if idx[i] != i + n - r:
                break
        else:
            return
        idx[i] += 1
        for j in range(i + 1, r):
            idx[j] = idx[j - 1] + 1
        yield tuple(pool[i] for i in idx)
for a, b in combos("abcd", 2):
    print(a + b, end=" ")
print()
def product(*args):
    pools = [tuple(p) for p in args]
    result = [()]
    for pool in pools:
        result = [x + (y,) for x in result for y in pool]
    return result
print(product([1, 2], [3, 4]))
print(product("ab", [1, 2]))
xs = [3, 1, 2]
print(tuple(sorted(xs)), tuple(reversed(xs)), tuple(x for x in xs if x > 1), sorted(tuple(xs)))
t = tuple(xs)
it = iter(t)
print(next(it), next(it), sum(it))
print(len(t), t[len(t) - 1], t[-len(t):])
a = b = tuple(xs)
a += (1,)
print(a, b)
def swap(t):
    x, y, z = t
    return z, y, x
print(swap(t), swap((1, 2, 3)))
words = ("to be or not to be").split()
counts = {}
for pair in zip(words, words[1:]):
    counts[pair] = counts.get(pair, 0) + 1
print(counts[tuple(["to", "be"])], max(counts, key=lambda k: counts[k]))
row = tuple([1.5, 2])
print(row, row * 2, [x * 2 for x in row])
print("%s and %s" % tuple(["x", "y"]), (1, 2)[-1:], tuple([]) == (), not tuple([]))
print(tuple([True, False]), tuple([None, 1]), tuple([b"x"]), tuple([1j]))

class Node:
    def __init__(self, name, parts=()):
        self.name = name
        self.parts = parts
        self.up = None
    def add(self, node):
        self.parts = self.parts + (node,)
        node.up = self
        return self
    def __repr__(self):
        return f"{self.name}{list(self.parts)}"
root = Node("a").add(Node("b").add(Node("c"))).add(Node("d"))
print(root, len(root.parts), root.parts[0].parts[0].up.name)
class Key:
    def __init__(self, k): self.k = k
    def __eq__(self, o): return self.k == o.k
    def __hash__(self): return hash(self.k)
    def __repr__(self): return f"K{self.k}"
t = tuple([Key(1), Key(2)])
print(Key(2) in t, t.index(Key(2)), t == (Key(1), Key(2)), {t: 1}[(Key(1), Key(2))], frozenset(t) == {Key(2), Key(1)})
s = {frozenset([Key(1)]), frozenset([Key(1)])}
print(s, len(s))
def powerset(xs):
    out = [()]
    for x in xs:
        out += [t + (x,) for t in out]
    return out
print(powerset([1, 2, 3]))
def perms(xs):
    if len(xs) == 0:
        return [tuple(xs)]
    return [(x,) + rest for i, x in enumerate(xs) for rest in perms(xs[:i] + xs[i + 1:])]
print(perms([1, 2, 3]))
memo = {}
def ways(state):
    if state in memo:
        return memo[state]
    if sum(state) == 0:
        return 1
    n = 0
    for i in range(len(state)):
        if state[i] > 0:
            n += ways(state[:i] + (state[i] - 1,) + state[i + 1:])
    memo[state] = n
    return n
print(ways(tuple([2, 2, 2])), len(memo))
grid = tuple(tuple(0 for _ in range(3)) for _ in range(2))
print(grid, grid[1][2])
graph = {frozenset((1, 2)): 5, frozenset((2, 3)): 7}
for e, w in graph.items():
    u, v = sorted(e)
    print(u, v, w)
for e in graph:
    a, b = e
    print(a, b)

class N:
    def __init__(self): self.t = (); self.f = frozenset()
for i in range(3000):
    a = N(); b = N()
    a.t = tuple([b, a]); b.f = frozenset([a])
print("done")

def area(width, height=1, depth=1):
    return width * height * depth
print(area(*tuple([2, 3])), area(*tuple([2])), area(*tuple(range(1, 4))))
try:
    print(abs(area(*tuple([0][:0]))))
except TypeError as e:
    print("TypeError")
