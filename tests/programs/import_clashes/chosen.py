import sys


def first():
    return 1


if len(sys.argv) > 5:

    def pick(x):
        return "one"

    class Kind:
        number = 1

else:

    def pick(x):
        return "two"

    class Kind:
        number = 2


def use():
    return first(), pick(1)


def first():
    return 2
