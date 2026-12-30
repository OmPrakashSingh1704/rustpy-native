# Iterators that library functions must not use up, and ranges.
import itertools, math, random
from itertools import islice, count, takewhile, chain, product, accumulate
from collections import deque
def noisy(x):
    print("see", x)
    return x * 2
print(list(islice(map(noisy, count(1)), 2)))
print(list(takewhile(lambda x: x < 50, filter(lambda x: x % 7 == 0, count(1)))))
print(next(chain(range(10 ** 12), [1])), list(islice(range(10 ** 12), 2)))
print(sum(1 for _ in product(range(3), range(4))), math.prod(range(1, 6)), math.prod(map(int, "123")))
random.seed(3); print(random.choice(range(100)), sorted(random.sample(range(10), 3)))
print(math.fsum(enumerate_ * 0.5 for enumerate_ in range(4)))
d = deque(maxlen=2)
d.extend(range(5)); print(d, deque(zip("ab", range(2))), deque(reversed([1, 2])), deque(enumerate("a")))
print(list(chain(zip([1], [2]), enumerate("a"))))
print([list(p) for p in (islice(count(i), 2) for i in range(2))])
deque(map(noisy, [7]), maxlen=0)


# Lists of different types in a tuple.
for part in ([1], ["a"]):
    for item in part:
        print(item)
print(int(), float(), repr(str()), bool())
