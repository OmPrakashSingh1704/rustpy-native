# ints
import random
random.seed(5)
print([random.randrange(100) for _ in range(5)], random.randint(-5, 5), random.choice("abc"), random.randrange(0, 50, 7))
print(random.sample(range(1000), 5), random.sample([1, 2, 3], k=2), random.choices([1, 2, 3], k=4), random.choices("ab", weights=[1, 3], k=5))
x = list(range(10)); random.shuffle(x); print(x, random.getrandbits(100), random.randbytes(4))

# floats
import random
random.seed(42)
print(round(random.random(), 12), round(random.uniform(1, 5), 9), round(random.triangular(0, 10, 3), 9))
print(round(random.gauss(0, 1), 9), round(random.normalvariate(0, 1), 9), round(random.expovariate(2), 9))
print(round(random.betavariate(2, 3), 9), round(random.gammavariate(2, 3), 9), round(random.vonmisesvariate(1, 2), 9))
print(round(random.paretovariate(3), 9), round(random.weibullvariate(1, 2), 9), round(random.lognormvariate(0, 1), 9))
print(random.binomialvariate(10, 0.3), random.binomialvariate(100, 0.5))

# seeds
import random
for s in ("text", "", "äö"):
    random.seed(s); print(random.getrandbits(32))
random.seed(b"abc"); print(random.getrandbits(32))
random.seed(2.5); print(random.getrandbits(32))
random.seed(-7); print(random.getrandbits(32))
random.seed(2**70); print(random.getrandbits(32))

# objects
import random
a = random.Random(1); b = random.Random(1)
print(a.random() == b.random(), a.randint(1, 1000), b.randint(1, 1000))
s = a.getstate(); x = [a.random() for _ in range(3)]; a.setstate(s); print(x == [a.random() for _ in range(3)])
random.seed(3); y = random.random(); a.random(); random.seed(3); print(y == random.random())
r = random.SystemRandom(); print(0 <= r.random() < 1, 1 <= r.randint(1, 3) <= 3)
class Mine(random.Random):
    def pick(self): return self.choice([1, 2, 3])
print(Mine(4).pick())

# errors
import random
for f in (lambda: random.choice([]), lambda: random.randrange(5, 5), lambda: random.randint(3, 1), lambda: random.randrange(1, 5, 0)):
    try: print(f())
    except (IndexError, ValueError) as e: print(type(e).__name__, e)
try: random.sample([1], 2)
except ValueError as e: print(e)
try: random.choices([1, 2], weights=[1], k=2)
except ValueError as e: print(e)
