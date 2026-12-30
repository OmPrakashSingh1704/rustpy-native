# Functions of itertools that yield tuples of any length.
from itertools import combinations, permutations, product, combinations_with_replacement, batched, tee, zip_longest, chain, islice
print(list(combinations([1, 2, 3, 4], 2)), list(combinations("abc", 3)), list(combinations([1], 2)), list(combinations([1, 2], 0)))
print(list(permutations([1, 2, 3])), list(permutations("abc", 2)), len(list(permutations(range(6)))), list(permutations([1], 3)))
print(list(combinations_with_replacement("ab", 3)), list(product([0, 1], repeat=3))[:3], list(product("ab", [1, 2])))
print(list(batched([1, 2, 3, 4, 5], 2)), list(batched("abcdefg", 3)), list(zip_longest([1, 2], [3], [4, 5, 6], [7], fillvalue=0)))
for a, b in combinations(["x", "y", "z"], 2): print(a + b, end=" ")
print()
n = 2
print([sum(c) for c in combinations(range(5), n)], ["".join(p) for p in permutations("abc")], max(combinations([3, 9, 2], 2), key=sum))
a, b = tee([1, 2, 3]); print(list(a), next(b), list(b))
its = tee(iter("xyz"), 3); print([list(i) for i in its])
seen = set(combinations([1, 2, 3], 2)); print((1, 2) in seen, len(seen), sorted(seen))
count = {}
for pair in combinations("abca", 2): count[pair] = count.get(pair, 0) + 1
print(count)
try: list(batched([1], 0))
except ValueError as e: print(e)
try: list(batched([1, 2, 3], 2, strict=True))
except ValueError as e: print(e)
try: list(combinations([1], -1))
except ValueError as e: print(e)
cities = {("a", "b"): 3, ("b", "c"): 4, ("a", "c"): 1}
best = min(permutations("abc"), key=lambda p: sum(cities[tuple(sorted(p[i:i + 2]))] for i in range(2)))
print(best, [x for x, y, z in permutations([1, 2, 3], 3)], list(product(*[[1, 2], [3], [4, 5], [6]])))
print(list(islice(permutations(range(100), 2), 3)), list(chain.from_iterable(combinations([1, 2, 3], 2))))
