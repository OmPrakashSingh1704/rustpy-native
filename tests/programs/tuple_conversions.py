# Where tuples with a fixed and with any length meet.

def add(l, t):
    l.append(t)
l = [(1, 2)]
add(l, tuple([3, 4]))
add(l, tuple([10 ** 20]))
print(l, l[2][0] + 1, l[0][0] + 1)
m = [tuple([1])]
m.append(tuple([2, 10 ** 20]))
print(m, m[0][0] + m[1][1])
a = tuple([1, 2])
ls = [a]
ls.append((2.5, "x"))
print(ls, a, a[0] + 1, ls[0][0])
d = {}
d["a"] = tuple([1])
d["b"] = (None, 2)
print(d, d["b"][0] is None)
deep = [tuple([(1, 2)]), tuple([(3, "x")])]
print(deep, deep[0][0][1])
deep.append(tuple([tuple([1, 2, 3])]))
print(deep)
def h(t):
    return t[0] if t else None
print(h(tuple([[1, 2]])), h(()), h((3,)), h(tuple([10 ** 20])))
v = [1, 2]
w = tuple([v, v])
w[0].append("s")
print(v, w)
sets = {frozenset([1]), frozenset([10 ** 20])}
sets.add(frozenset(["a"]))
print(len(sets), frozenset(["a"]) in sets, frozenset([1.0]) in sets)
fd = {frozenset([1]): [1]}
fd[frozenset([1])].append(2.5)
print(fd)
def both(x):
    return x | {100}
print(both({1}), both(frozenset([1])))
y = frozenset([1]) if len(v) > 1 else {2}
print(y, len(y), 1 in y, sorted(y))
for e in y:
    print(e)
print(y == {1}, y == frozenset([1]))
z = tuple([1, 2]) if len(v) > 1 else [3]
print(z, z[0], len(z), [q for q in z])
r1 = tuple([(1, 2), (3, 4)])
print(r1 + ((5, "x"),), (r1 + ((5, "x"),))[0][1])
print(tuple([1, 2])[0:1] + (None,), (tuple([1]) + (None,))[1] is None)
i = 1
n = ((1, 2), ("a", None), [3])
print(n[i:], n[:i][0][0], n[i])

t = (1, 2, 3)
def f(k, n):
    return t[k:n] + t[:k]
print(f(1, 3))
import random
ts = tuple(random.sample(range(10), 3))
print(len(ts), len(tuple(set([1, 1, 2]))))
def fib(n, memo=()):
    return n if n < 2 else fib(n - 1) + fib(n - 2)
print(fib(10))
def acc(xs, out=()):
    if not xs:
        return out
    return acc(xs[1:], out + (xs[0],))
print(acc([1, 2, 3, 4, 5, 6, 7]))

def count_down(n, out=()):
    if n == 0:
        return out
    return count_down(n - 1, out + (n,))
print(count_down(7))
print(count_down(40)[-1], len(count_down(40)))
def perm(rest, done=()):
    if not rest:
        yield done
    for i in range(len(rest)):
        yield from perm(rest[:i] + rest[i + 1:], done + (rest[i],))
print(list(perm((1, 2, 3))))
print(sum(1 for _ in perm(tuple("abcd"))))
def head(t):
    if len(t) == 0:
        return 0
    return t[0] + head(t[1:])
print(head((1, 2, 3)), head(tuple(range(30))))
