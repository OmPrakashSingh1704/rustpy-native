# classes together with generators, iterators and async
import asyncio
class Tree:
    def __init__(self, v, *kids):
        self.v = v
        self.kids = list(kids)
        self.up = None
        for k in self.kids:
            k.up = self
    def __iter__(self):
        yield self.v
        for k in self.kids:
            yield from k
    @property
    def path(self):
        return "/".join(str(n.v) for n in self.parents())
    def parents(self):
        at = self
        while at is not None:
            yield at
            at = at.up
    @staticmethod
    def count(n):
        for i in range(n):
            yield i * i
    @classmethod
    def many(cls, n):
        return (cls(i) for i in range(n))
class Lines:
    def __init__(self, items):
        self.items = items
    def __iter__(self):
        return iter(self.items)
    def __reversed__(self):
        return reversed(self.items)
class Down:
    def __init__(self, n):
        self.n = n
    def __iter__(self):
        return self
    def __next__(self):
        if self.n == 0:
            raise StopIteration
        self.n -= 1
        return self.n
t = Tree(1, Tree(2, Tree(3)), Tree(4))
print(list(t), sum(t), max(t), [x for x in t if x > 1], t.kids[0].kids[0].path, sum(x * x for x in t), 3 in t)
print(list(Tree.count(4)), [x.v for x in Tree.many(3)], sorted(t, reverse=True))
a, b, c, h = t
print(a, b, c, h)
l = Lines(["x", "y"])
print(list(l), list(reversed(l)), [p for p in zip(l, Down(5))], dict(zip(l, Down(3))))
z = zip(l, Down(9))
print(next(z), next(z))
e = enumerate(l)
print(next(e), list(e))
m = map(lambda s: s * 2, l)
print(next(m), any(x > 2 for x in Down(3)), all(x > 2 for x in Down(3)))
i = iter(l)
print(next(i), next(i), next(i, "end"))
d = Down(2)
print(next(d), next(iter(d)), next(d, 77))
def chain(*parts):
    for p in parts:
        yield from p
print(list(chain(Down(2), Down(3))))
class Fetch:
    def __init__(self, n):
        self.n = n
    async def get(self):
        await asyncio.sleep(0)
        return self.n * 2
    @classmethod
    async def both(cls, a, b):
        return await cls(a).get() + await cls(b).get()
async def main():
    print(await Fetch(4).get(), await Fetch.both(1, 2), await asyncio.gather(Fetch(1).get(), Fetch(2).get()))
asyncio.run(main())
for k in range(12000):
    t2 = Tree(k, Tree(1))
    s = sum(t2)
print(s)
class Keep:
    def __init__(self):
        self.gen = (x for x in [1, 2, 3])
        self.me = self
def many():
    n = 0
    for k in range(12000):
        q = Keep()
        n += next(q.gen)
    return n
print(many())
