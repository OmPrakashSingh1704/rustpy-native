class Positive:
    def __set_name__(self, owner, name):
        self.name = "_" + name

    def __get__(self, obj, owner=None):
        return self if obj is None else getattr(obj, self.name, 0)

    def __set__(self, obj, value):
        if value < 0:
            raise ValueError(f"{self.name} is negative: {value}")
        setattr(obj, self.name, value)


class Shape:
    kinds = []
    width = Positive()
    height = Positive()

    def __init_subclass__(cls, kind="plain", **options):
        super().__init_subclass__(**options)
        Shape.kinds.append((cls.__name__, kind))

    def __init__(self, width, height):
        self.width = width
        self.height = height

    def area(self):
        return self.width * self.height


class Box(Shape, kind="solid"):
    def __format__(self, spec):
        return f"Box<{self.area():{spec or 'd'}}>"


class Flat(Shape):
    pass


boxes = [Box(i, i + 1) for i in range(5)]
total = 0
for i in range(5):
    for name in ["width", "height"]:
        total += getattr(boxes[i], name)
        setattr(boxes[i], name, total)
print(total, [b.area() for b in boxes], Shape.kinds)
print("{:>5}|{!r:.3}".format(boxes[1], "abcdef"), f"{boxes[2]:6}", boxes[0].__dict__, dict(boxes[1].__dict__))
for bad in (3, -3):
    try:
        boxes[0].width = bad
        print("set", boxes[0].width)
    except ValueError as e:
        print(e)
print(hasattr(boxes[0], "width"), hasattr(boxes[0], "depth"), getattr(boxes[0], "depth", "none"), [hasattr(boxes[0], n) for n in ("area", "x")])
print(issubclass(Box, Shape), issubclass(Box, (int, Flat)), issubclass(bool, int), [issubclass(c, Shape) for c in (Box, Flat, Shape)])
for cls in (Box, Flat):
    print(issubclass(cls, (Flat, Positive)), cls.__name__, callable(cls), type(cls(1, 2)) is Box, type(5) is int)


def copy_fields(obj):
    fields = obj.__dict__
    return max(fields.values(), default=None), sorted(fields)


print(copy_fields(boxes[3]), max([], default="empty"), min((b.area() for b in boxes), default=0))


def change(fields):
    fields["_width"] = 7


change(dict(boxes[0].__dict__))
print(boxes[0].width)
