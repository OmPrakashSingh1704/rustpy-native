def average():
    total = 0
    count = 0
    result = None
    while True:
        value = yield result
        if value is None:
            print("skip")
            continue
        total += value
        count += 1
        result = total / count

a = average()
print(next(a), a.send(10), a.send(20), next(a), a.send(30))

def numbers(limit):
    for i in range(limit):
        yield i if i % 2 else None
    return "done"

print(list(numbers(5)), [x for x in numbers(4) if x is not None])

def outer():
    r = yield from numbers(3)
    print("got", r)
    yield 7

print(list(outer()))
it = iter([1, 2])
while (x := next(it, None)) is not None:
    print(x)
print(next(it, None), next(iter("ab"), None))
words = {"b": 1, "a": 2}
print(words.keys(), 1 in words.values(), next(iter(words.items()), None))
def find(xs):
    return next((x for x in xs if x > 2), None)
print(find([1, 2, 3]), find([1]))
def early(n):
    if n > 2:
        return
    yield n
    yield None
print(list(early(1)), list(early(3)))
s = {1, 2, 3}
gen = (v * 2 for v in s)
print(set(gen), sorted(enumerate({7})), sum(v for v in s), any(v > 2 for v in s))
def pairs():
    x = yield 1, None
    print("x", x)
    y = yield 2, "b"
    print("y", y)
p = pairs()
print(next(p), p.send("hello"))
try:
    p.send("bye")
except StopIteration:
    print("end")
import asyncio
async def maybe(n):
    await asyncio.sleep(0)
    if n:
        return n
async def main():
    print(await maybe(3), await maybe(0))
    print(await asyncio.gather(maybe(1), maybe(0)))
asyncio.run(main())
