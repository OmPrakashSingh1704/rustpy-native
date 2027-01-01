# Imports in branches and loops, where only the running program knows what a name is
import sys


def sqrt(x):
    return -1.0


def root():
    return sqrt(4)


print(root())
if len(sys.argv) > 5:
    from cmath import sqrt
print(sqrt(4), root())
for i in range(2):
    print(sqrt(9))
    from math import sqrt
print(root())


if len(sys.argv) > 5:
    from math import floor as shorten
else:
    from math import ceil as shorten
print(shorten(2.5))


def in_function(flag):
    from math import floor as shorten

    def inner():
        return shorten(2.5)

    if flag:
        from math import ceil as shorten
    return inner()


print(in_function(True), in_function(False))


def deleted(flag):
    from math import trunc

    if flag:
        del trunc
    return trunc(2.5)


print(deleted(False))
try:
    deleted(True)
except UnboundLocalError:
    print("deleted")
