# Generators and coroutines together with modules and files.
import asyncio, math
import os
import random
from math import sqrt


def roots(limit):
    for n in range(limit):
        yield sqrt(n)


def factorials():
    import math as m
    n = 0
    while True:
        yield m.factorial(n)
        n += 1


print([round(x, 2) for x in roots(4)], sum(math.floor(r) for r in roots(10)))
print([f for f, _ in zip(factorials(), range(6))])
print(math.fsum(x / 10 for x in range(10)), math.prod(x for x in [1, 2, 3]))

path = "generator_modules.tmp"
with open(path, "w") as f:
    f.writelines(f"line {i}\n" for i in range(4))


def lines(name):
    with open(name) as f:
        for line in f:
            yield line.rstrip()


print(list(lines(path)))
for line in lines(path):
    print(line)
    break
with open(path) as f:
    print(sum(len(line) for line in f))
with open(path) as f:
    numbered = enumerate(f)
    print(next(numbered), next(numbered))
os.remove(path)
print(os.path.exists(path))


async def rooted(x):
    await asyncio.sleep(0)
    return math.sqrt(x)


async def main():
    print(await asyncio.gather(rooted(4), rooted(9)))
    random.seed(1)
    return max(random.randint(1, 6) for _ in range(20))


print(asyncio.run(main()))
