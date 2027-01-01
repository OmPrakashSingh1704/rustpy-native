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
    except (TypeError, OverflowError) as error:
        print(type(error).__name__, error)


nothing: list[int] = []
attempt(lambda: random.randint(5, 1))
attempt(lambda: random.randrange(0))
attempt(lambda: random.randrange(1, 5, 0))
attempt(lambda: random.choice(nothing))
attempt(lambda: len(random.sample([1, 2], 3)))

# Cumulative weights and counts
random.seed(3)
print(random.choices("abc", cum_weights=[1, 3, 9], k=10), random.choices([1, 2], None, cum_weights=(0.5, 2)))
print(random.choices("abc", [2 ** 53, 1, 2 ** 60], k=4), random.choices("abc", (w * w for w in range(3)), k=4), random.choices("abc", [True, False, 2.5], k=4))
print(random.sample(["red", "blue"], 5, counts=[4, 2]), random.sample("abc", counts=(1000, 1, 3000), k=12))
print(random.sample("ab", 3, counts=[2 ** 62, 2 ** 61]), random.sample("abc", 2, counts=[True, False, True]), random.sample(nothing, 0, counts=nothing))
maybe = [None, [1, 5]]
for weights in maybe:
    for cum_weights in maybe:
        attempt(lambda: random.choices("ab", weights, cum_weights=cum_weights, k=3))
    attempt(lambda: random.sample("ab", 2, counts=weights))
attempt(lambda: random.choices("ab", cum_weights=[1, 2, 3]))
attempt(lambda: random.choices("ab", cum_weights=[1, 0]))
attempt(lambda: random.choices("ab", cum_weights=[1, float("inf")]))
attempt(lambda: random.choices("ab", [float("nan"), 1]))
attempt(lambda: random.choices(nothing, nothing))
attempt(lambda: random.choices(nothing, cum_weights=nothing))
attempt(lambda: random.sample("ab", 1, counts=[1]))
attempt(lambda: random.sample("ab", 1, counts=[1, 2.0]))
attempt(lambda: random.sample("ab", 1, counts=[1, -2]))
attempt(lambda: random.sample("ab", 1, counts=[0, 0]))
attempt(lambda: random.sample("ab", 4, counts=[1, 2]))
attempt(lambda: random.sample("ab", 1, counts=[2 ** 62, 2 ** 62]))
attempt(lambda: random.sample({0: "a", 1: "b"}, 1, counts=[1, 2]))
print(random.random())
