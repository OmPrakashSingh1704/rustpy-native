import random
from random import randint, shuffle

random.seed(42)
print(random.random(), random.random())
print([randint(1, 6) for _ in range(10)])
print(random.uniform(1, 10), random.uniform(-1.0, 1.0))
print(random.randrange(10), random.randrange(5, 50), random.randrange(0, 100, 5), random.randrange(10, 0, -3))
print(random.choice([1, 2, 3]), random.choice("abc"), random.choice(["x", "y", "z"]), random.choice((1.5, 2.5)))
cards = list(range(20))
shuffle(cards)
print(cards)
print(random.sample(range(100), 5), random.sample(["a", "b", "c", "d"], 2), random.sample(list(range(1000)), 12))
print(random.choices([1, 2, 3], k=5), random.choices("ab", weights=[1, 9], k=8), random.choices(["p", "q"], [0.5, 0.5], k=3))
print(random.gauss(0, 1), random.gauss(10, 2.5), random.gauss())
print(random.normalvariate(0, 1), random.normalvariate(5, 2))
print(random.expovariate(1.5), random.triangular(0, 10, 3), random.triangular(), random.triangular(1.0, 2.0))
print(random.getrandbits(8), random.getrandbits(32), random.getrandbits(60), random.getrandbits(0))
for seed in [0, 1, -1, 123456789012345]:
    random.seed(seed)
    print(seed, random.random(), random.randint(1, 10**15), random.gauss(0, 1))
random.seed(7)
total = 0
for i in range(2000):
    total += random.randint(0, 1000)
print(total)

random.seed()
print(0 <= random.random() < 1, 1 <= randint(1, 6) <= 6)


def attempt(action):
    try:
        print(action())
    except ValueError as error:
        print("ValueError", error)
    except IndexError as error:
        print("IndexError", error)


nothing: list[int] = []
attempt(lambda: random.randint(5, 1))
attempt(lambda: random.randrange(0))
attempt(lambda: random.randrange(1, 5, 0))
attempt(lambda: random.choice(nothing))
attempt(lambda: len(random.sample([1, 2], 3)))
