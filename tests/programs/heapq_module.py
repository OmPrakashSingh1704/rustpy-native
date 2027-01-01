import heapq as heapq
h = []
for x in [5, 1, 4, 2]: heapq.heappush(h, x)
print(h, heapq.heappop(h), heapq.heappushpop(h, 0), heapq.heapreplace(h, 9), h)
a = [(3, "c"), (1, "a"), (2, "b")]
heapq.heapify(a); print(a, heapq.heappop(a))
print(heapq.nlargest(2, [4, 8, 1]), heapq.nsmallest(2, [4, 8, 1]), heapq.nsmallest(1, [4, 8]), heapq.nlargest(2, ["a", "ccc", "bb"], key=len), heapq.nsmallest(5, [2, 1]))
print(list(heapq.merge([1, 4], [2, 3])), list(heapq.merge([4, 1], [3, 2], reverse=True)), list(heapq.merge(["a", "ccc"], ["bb"], key=len)))
import random
random.seed(3)
for size in range(0, 40, 3):
    xs = [random.randrange(30) for _ in range(size)]
    a = xs[:]; heapq.heapify(a); b = []
    for x in xs: heapq.heappush(b, x)
    print(a, b)
    if size: print(heapq.heappushpop(a, 15), heapq.heapreplace(b, 15), heapq.heappop(a) if a else 0, a, b)
    print(heapq.nlargest(size // 2, xs), heapq.nsmallest(3, xs, key=lambda x: x % 7), list(heapq.merge(sorted(xs), sorted(xs[:5]), [3, 9])))
try: heapq.heappop([1][:0])
except IndexError as e: print(e)
people = [(3, "c"), (1, "a")]
heapq.heappush(people, (0, "z")); print(people, list(heapq.merge([(1, "a")], [(1, "A")], key=lambda p: p[0])))
