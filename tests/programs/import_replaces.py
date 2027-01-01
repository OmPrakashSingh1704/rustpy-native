# Imports that give a name another meaning, and the other way around
def sqrt(x):
    return "own"


print(sqrt(4))
before = sqrt
from math import sqrt

print(sqrt(4), before(4))


# What a function finds when it runs
def log10(x):
    return "own"


def use():
    return log10(100)


from math import log10

print(use())


# A function that was imported, and then one of this file
from math import floor as shorten

print(shorten(2.5))


def shorten(x):
    return "shortened"


print(shorten(2.5))


# Two imports
from math import exp as power

print(power(0))
from cmath import exp as power

print(power(0))


# Classes
class deque:
    def __init__(self, items):
        self.items = items

    def __repr__(self):
        return f"own {self.items}"


print(deque([1]))
from collections import deque

print(deque([1]))
from collections import Counter

print(Counter("aab"))


class Counter(Counter):
    def double(self):
        return self["a"] * 2


print(Counter("aab").double())


# Modules, functions and variables
def os():
    return "a function"


print(os())
import os

print(os.path.basename("a/b"))
import math

print(math.floor(2.5))
math = math.floor(3.5)
print(math)
import math

print(math.floor(4.5))
import cmath as math

print(math.sqrt(-4))

import datetime

print(datetime.date(2020, 1, 2))
from datetime import datetime

print(datetime(2020, 1, 2))


# A builtin, up to the import
print(pow(2, 3))
from math import pow

print(pow(2, 3))


# Blocks: a module that exists is always found
def ceil(x):
    return "own"


try:
    from math import ceil
except ImportError:
    print("never")
print(ceil(2.5))


def trunc(x):
    return "own"


try:
    print(1 // 0)
except ZeroDivisionError:
    from math import trunc

    print(trunc(2.5))


# In functions
def in_function(items):
    from math import sqrt

    print(sqrt(4))
    from cmath import sqrt

    print(sqrt(4))

    def inner():
        return sqrt(9)

    return inner()


def with_parameter(json):
    print(json)
    import json

    return json.dumps([1])


def with_class():
    class deque:
        def __repr__(self):
            return "local"

    print(deque())
    from collections import deque

    return deque([2])


def with_return(wanted):
    if wanted:
        from math import sqrt

        return sqrt(4)
    from cmath import sqrt

    return sqrt(4)


print(in_function([]), with_parameter("text"), with_class(), with_return(False))
