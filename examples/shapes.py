# Classes, inheritance, properties and formatting.
from math import pi


class Shape:
    def __init__(self, name):
        self.name = name

    def area(self):
        return 0.0

    def __str__(self):
        return f"{self.name:<8}{self.area():>8.2f}"

    def __lt__(self, other):
        return self.area() < other.area()


class Circle(Shape):
    def __init__(self, radius):
        super().__init__("circle")
        self.radius = radius

    def area(self):
        return pi * self.radius ** 2


class Box(Shape):
    def __init__(self, width, height):
        super().__init__("box")
        self.width = width
        self.height = height

    @property
    def is_square(self):
        return self.width == self.height

    def area(self):
        return float(self.width * self.height)


shapes = [Circle(1.5), Box(2, 3), Circle(0.5), Box(3, 3)]
for shape in sorted(shapes):
    print(shape)
print("squares:", sum(isinstance(s, Box) and s.is_square for s in shapes))
