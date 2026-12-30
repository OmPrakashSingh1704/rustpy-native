# The iterators of `itertools`, except those that give tuples of any length.
import itertools
from itertools import accumulate, chain, compress, count, cycle, dropwhile, filterfalse, groupby, islice, pairwise
from itertools import product, repeat, starmap, takewhile, tee, zip_longest


def take(n, it):
    return [x for _, x in zip(range(n), it)]
print(take(3, count()), take(3, count(5)), take(3, count(1, -2)), take(3, count(0.5)), take(4, count(1, 0.1)))
print(take(7, cycle("abc")), take(3, cycle([1, 2])), list(cycle([0][1:])))
print(list(repeat("x", 3)), take(2, repeat(7)), list(repeat(1, times=2)), list(repeat(1, -1)))
print(list(map(pow, [2, 3], repeat(2, 2))))
print(list(accumulate([1, 2, 3, 4])), list(accumulate([1, 5, 2], max)), list(accumulate([1, 2], initial=10)))
print(list(accumulate([1, 2, 3], lambda a, b: a * b)), list(accumulate(["a", "b"])), list(accumulate([1.5, 2])))
print(list(accumulate([0][1:])), list(accumulate([3, 4], initial=0.5)), list(accumulate([1, 2], func=min, initial=5)))
print(list(chain([1, 2], (3, 4), [5])), list(chain("ab", ["cd"])), list(chain([1], ["a"])))
print(list(itertools.chain([1], range(3), {7: 1})))
print(list(compress("abcd", [1, 0, True, 0])), list(compress([1, 2, 3], ["", "x"])))
print(list(dropwhile(lambda x: x < 3, [1, 2, 3, 1])), list(takewhile(lambda x: x < 3, [1, 2, 3, 1])))
print(list(filterfalse(lambda x: x % 2, range(6))), list(filterfalse(None, [0, 1, 2, 0])))
print(list(starmap(pow, [(2, 5), (3, 2)])), list(starmap(lambda a, b: a + b, zip("ab", "cd"))))
print(list(pairwise([1, 2, 3])), list(pairwise("a")), list(pairwise("abc")))
it = chain([1, 2], [3])
print(next(it), next(it), next(it), next(it, None))
print(sum(x * y for x, y in pairwise(range(5))))
it = iter(range(10))
print(list(islice(it, 3)), next(it), list(islice(it, 1, 4, 2)), list(it))
print(list(islice("abcdefg", 2, None)), list(islice("abcdefg", 0, None, 3)), list(islice(count(), 5, 9)), list(islice([1], None)), list(islice([1, 2], 0)))
try:
    islice([1], -1)
except ValueError as e:
    print(e)
try:
    islice([1], 0, 1, 0)
except ValueError as e:
    print(e)
print(list(zip_longest([1, 2, 3], "ab")), list(zip_longest([1], [2, 3], fillvalue=0)), list(zip_longest("a", [1, 2], [1.5, 2.5, 3.5], fillvalue="-")))
for a, b in zip_longest([1, 2], ["x"], fillvalue="?"):
    print(a + 1, b.upper())
for a, b in product([1, 2], "ab"):
    print(a + 1, b * 2, end=" ")
print(list(product([1, 2])), len(list(product("ab", [1, 2], (0.5, 1.5)))), list(product([1], [2][1:])))
print([(k, list(g)) for k, g in groupby("aabbbc")])
for k, g in groupby(sorted(["apple", "bob", "ant", "cat", "by"]), key=lambda w: w[0]):
    print(k, next(g), sum(1 for _ in g))
for k, g in groupby([1, 1, 2, 3, 3]):
    print(k, end=" ")
print(list(groupby([0][1:])))
kept = list(groupby("aab"))
print([(k, list(g)) for k, g in kept])
one, two = tee([1, 2, 3])
print(next(one), next(one), list(two), list(one))
one, two = tee(x * x for x in range(1000))
print(sum(one), sum(two))
one, two = tee(range(500))
print(sum(x * y for x, y in zip(one, two)))
print(list(itertools.chain.from_iterable([[1, 2], [3]])), list(itertools.chain.from_iterable(["ab", "c"])))
print(sorted(chain.from_iterable([(1, 2), (0,)])))
print(type(chain([1])).__name__, str(chain([1]))[:24], str(product([1]))[:26], type(islice([1], 1)).__name__)
