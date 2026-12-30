import asyncio
def g(items):
    for i in items:
        r = yield i
        if r is not None: print("got", r)
it = g([1, "a", 2.5, None])
print(next(it)); print(it.send("x")); print(it.send(5)); print(next(it))
def chain(*its):
    for i in its: yield from i
print(list(chain([1, 2], "ab", (3.5, None))))
gen = (x if x % 2 else str(x) for x in range(5))
print(list(gen))
async def job(n):
    await asyncio.sleep(0)
    return n if n > 1 else "low"
async def main():
    print(await job(1), await job(2))
    print(await asyncio.gather(job(1), job(2), job(3)))
asyncio.run(main())
def risky(n):
    if n == 0: return "zero"
    if n == 1: raise ValueError("one")
    return [n, "many"]
for i in range(3):
    try: r = risky(i)
    except ValueError as e: r = e
    print(r, type(r).__name__)
try: r = risky(0)
finally: print("fin")
fs = [lambda: 1, lambda: "two", lambda: [3]]
for f in fs: print(f())
def make(v): return lambda: v
hs = [make(1), make("x")]
print([h() for h in hs])
calls = {"one": 1, "f": make("inner"), "len": 3}
print(calls["f"]())
try: calls["one"]()
except TypeError as e: print(e)
def dec(fn):
    def wrap(*a):
        out = fn(*a)
        return out if out else "empty"
    return wrap
@dec
def size(x): return len(x)
print(size([1]), size([1][1:]))
ms = map(lambda v: v if v > 1 else "small", [1, 2])
print(list(ms), list(filter(None, [0, "", "a", 1, None])))
print(list(zip([1, "a"], [None, 2.5])), list(reversed([1, "b"])), sum([1, 2.5, True]))
print(max([1, 2.5, 3]), min("a", "b"), sorted([1, 0.5, True]))
try: print(max([1, "a"]))
except TypeError as e: print(e)
print(str([1, "a"][1]), repr([1, "a"][1]), f"{[1, 'a'][0]} {[1, 'a'][1]!r} {[1.5, 'a'][0]:.2f}")
print(",".join(str(v) for v in [1, None, "x"]), "%s-%s" % ("a", [1, "a"][0]), "%d" % [1, "a"][0])
print(hash([1, "a"][0]) == hash(1), {[1, "a"][0]: 1}, len({1, 1.0, True, "1"}), {1: "a", 1.0: "b"})
print(int([1, "12"][1]), float(["1.5", 2][0]), int([1, "12"][0]), abs([-1, "a"][0]), round([2.567, "a"][0], 1))
print([1, 2, "a"].count(1.0), [1, "a"] < [2, "b"], (1, "a") < (1, "b"), [1.0, "a"] == [1, "a"])
print(10 ** 30 if [1, "a"][0] == 1 else 0, [2 ** 80, "a"][0] % 7, [2 ** 80, 1.5][0] > 5)
