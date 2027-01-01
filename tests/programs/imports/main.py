print("main starts")
import shapes
import shapes as again
import pack.inner.deep
import pack.tools as tools
from counter import count, increase, Counter
from pack import VERSION, helper as help_me
from shapes import *
from errors import AreaError, check
from random import randint
import random as mine

print(shapes.area(2, 3), again.UNIT, area(4, 5), UNIT)


def max(a, b):
    return "my max"


def sqrt(x):
    return "my sqrt"


class Shape:
    def name(self):
        return "main's shape"


print(max(1, 2), sqrt(4), shapes.largest([3, 9, 4]), shapes.diagonal(3, 4))
print(Shape().name(), shapes.Shape(2).name(), Square(3).name(), Square(3).size())
print(isinstance(Square(1), shapes.Shape), isinstance(Shape(), shapes.Shape), type(Square(1)).__name__)
print(repr(Square(5)), Square, shapes.Square is Square)

print(count, increase(), increase())
import counter
print(count, counter.count, counter.get())
counter.count = 10
increase()
print(counter.count, counter.get(), count)
counter.count += 5
counter.names.append("main")
print(counter.get(), counter.names)


def reset(value):
    counter.count = value
    counter.count, other = value + 2, 1
    return other


reset(50)
print(counter.count, counter.get(), Counter().next())
print(VERSION, help_me("x"), tools.double(4), pack.VERSION, pack.inner.deep.where())
print(pack.inner.deep.__name__, shapes.__name__, __name__)


def local():
    import math
    from counter import count, increase as up
    from pack.tools import double
    count += 1
    return math.floor(2.5), double(count), up()


print(local())
shapes_list = [shapes.Shape(1), Square(2)]
print([s.size() for s in shapes_list], list(map(shapes.double_size, shapes_list)))


class Big(shapes.Shape):
    def size(self) -> int:
        return super().size() * 100


big: shapes.Shape = Big(2)
print(big.size(), big.name())
for value in [1, -1, 0]:
    try:
        print(check(value))
    except AreaError as error:
        print("caught", error, type(error).__name__)
try:
    check(-1)
except (KeyError, shapes.errors.AreaError) as e:
    print("again", e)
print(1 <= randint(1, 3) <= 3, mine.twice(21))

import jobs
from jobs import run as real
aio, asyncio = "main's aio", [1]


def run(x):
    return "main's run"


print(jobs.both(), run(1), aio, asyncio, help_me('x'))
print(jobs.run(jobs.job(3)), jobs.aio.run(jobs.job(4)), real(jobs.job(5)))
from dataclasses import replace
for changes in [{"size": 3}, {"color": 1}]:
    try:
        print(replace(shapes.errors.Report(1, "a"), **changes))
    except TypeError as e:
        print(e)

if __name__ == "__main__":
    print("the main program")
