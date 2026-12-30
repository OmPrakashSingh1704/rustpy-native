# collections.Counter
from collections import Counter
c = Counter("abracadabra")
print(c, c["a"], c["z"], len(c), "z" in c, "a" in c)
c["z"] += 2
c.update("zz")
print(c.most_common(2), c.most_common()[-1], c.total(), sum(c.values()), sorted(c), list(c.items())[:2])
print(sorted(c.elements())[:6], dict(c), max(c, key=c.get), c.get("q"), c.get("q", 5))
a, b = Counter(a=3, b=1), Counter({"a": 1, "b": 2, "c": 1})
print(a + b, a - b, a | b, a & b, -(a - b), +a, a == b, a == Counter("aaab"), a <= b, a == {"a": 3, "b": 1})
a.subtract(b); print(a, +a, -a)
a += b; print(a); a -= b; print(a)
del a["nothing"]; print(isinstance(a, dict), isinstance(a, Counter))
words = "the cat the dog the end".split()
n = Counter(words)
for w, k in n.most_common(): print(w, k, end=" ")
print()
nums = Counter([1, 1, 2]); print(nums, nums[1] * 2, Counter(x % 3 for x in range(10)))
for x in nums: print(x + 1, nums[x])
print(n.pop("the"), n.setdefault("new", 4), n)
print(Counter(a=1) < Counter(a=2, b=1), {k: v for k, v in n.items()}, nums.copy() == nums)


for attempt in (lambda: c + {"a": 1}, lambda: c & {"a": 1}):
    try:
        print(attempt())
    except TypeError as error:
        print(error)
print(type(c) is Counter)
