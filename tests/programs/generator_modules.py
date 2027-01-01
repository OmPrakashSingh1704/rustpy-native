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

import asyncio as aio
from asyncio import create_task, gather, run, run as start, sleep as pause


async def slow(n):
    await pause(0)
    return n


async def both():
    task = create_task(slow(1))
    return await task, await gather(slow(2), slow(3)), await aio.gather(*[slow(4), slow(5)])


print(run(both()), aio.run(slow(6)), start(slow(7)))


# The names can mean something else in a scope.
class Runner:
    run = 5
    pause = run + 1

    def start(self, aio):
        return aio, run(slow(Runner.run)), self.pause


def parameters(asyncio, run):
    return asyncio.start(run), aio.run(slow(run))


def local_function():
    def run(x):
        return f"ran {x}"
    aio = [1, 2]
    return run(aio)


def local_import():
    import asyncio as loop
    from asyncio import run as go

    def inner():
        return loop.run(slow(8)), go(slow(9))
    return inner()


print(parameters(Runner(), 10), local_function(), local_import(), [run for run in range(3)])

# Here the last one counts.
from asyncio import sleep as later, gather as group


def group(x):
    return x * 2


later = "now"
print(group(4), later.upper())
