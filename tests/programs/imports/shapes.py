"""Shapes."""
import math
import errors

print("shapes runs once")
UNIT = "cm"
_hidden = 1
i = 0
for i in range(3):
    pass


def area(width, height):
    return width * height


def largest(items):
    # The main program has another max.
    return max(items)


def diagonal(a, b):
    def square(x):
        return x * x

    return math.sqrt(square(a) + square(b)) + i


class Shape:
    kind = "shape"

    def __init__(self, width):
        self.width = width

    def size(self):
        return area(self.width, self.width)

    def name(self):
        return f"{self.kind} {self.width}{UNIT}"


class Square(Shape):
    kind = "square"

    def __repr__(self):
        return f"Square({self.width})"


def double_size(shape: Shape):
    return shape.size() * 2


if __name__ == "__main__":
    print("not printed")
else:
    print(__name__, "is imported")
