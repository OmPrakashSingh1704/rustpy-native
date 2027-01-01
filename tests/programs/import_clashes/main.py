# Files of the program whose names are also those of something in the main file


def area(x):
    return f"area of main: {x}"


class Shape:
    def name(self):
        return "shape of main"


def more():
    return "function of main"


print(area(1), Shape().name(), more())
from shapes import Shape, area, hypot, length

print(area(2), Shape().name(), hypot(3, 4), length(6, 8))
import more

print(more.area(3))
from more import *

print(area(4))
import shapes

print(shapes.area(5), shapes.hypot(3, 4), shapes.sqrt(4))
side = 1
print(side)
from shapes import side

print(side)

# Definitions of which that file chooses one
import chosen

print(chosen.pick(1), chosen.use(), chosen.Kind.number, chosen.first())
from chosen import *

print(pick(1), Kind().number, first(), type(Kind()).__name__)
