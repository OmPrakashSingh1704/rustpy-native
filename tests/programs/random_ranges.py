import random
from random import choice, choices, sample

# Much too large for a list
random.seed(1)
print(random.sample(range(10**12), 3))
print(sample(range(10000000), k=60))
print(sample(range(5, 10**15, 7), 4), sample(range(10**12, -10**12, -3), 4), sample(range(-2**62, 2**62 - 1), 2))
print(choice(range(10**12)), choice(range(3, 10**12, 10)), choice(range(10**12, 0, -7)))
print(choices(range(10**12), k=3), choices(range(0, -10**12, -9), k=3))

# As a variable, by name and from a function
numbers = range(1, 10**12, 2)
print(sample(numbers, 2), choice(numbers), choices(numbers, k=2), sample(population=range(10**12), k=2), choice(seq=range(10**9)))


def pick(source, count):
    return random.sample(source, count)


print(pick(range(10**12), 2), pick([1, 2, 3], 2), pick("abc", 2))

# Small ones, where sample() takes another way
for size in (1, 5, 21, 22, 85, 86, 1000):
    print(size, sample(range(size), 1), sample(range(0, size * 3, 3), min(size, 6)), choice(range(size)), choices(range(size), k=3))
print(sorted(sample(range(30), 30)) == list(range(30)), sample(range(0), 0), sample(range(10**12), 0), choices(range(0), k=0))

# Weights and counts
print(choices(range(4), [1, 2, 3, 4], k=6), choices(range(10, 14), range(1, 5), k=6), choices("abc", cum_weights=range(1, 4), k=6))
print(sample(range(3), 4, counts=[2, 3, 4]), sample("abc", 4, counts=range(1, 4)), sample(range(3), 2, counts=[10**12, 1, 10**12]))


def attempt(action):
    try:
        print(action())
    except (IndexError, TypeError, ValueError) as error:
        print(type(error).__name__, error)


attempt(lambda: choice(range(0)))
attempt(lambda: choice(range(5, 5)))
attempt(lambda: choices(range(0), k=1))
empty: list[int] = []
attempt(lambda: choices(empty, k=2))
attempt(lambda: choices("", k=1))
attempt(lambda: sample(range(3), 4))
attempt(lambda: sample(range(10**12), -1))
attempt(lambda: choices(range(3), [1, 2]))
print(random.random())
