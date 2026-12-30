# str.format, with formats that are constants and others.
class Point:
    kind = "point"

    def __init__(self, x, y):
        self.x = x
        self.y = y

    def __str__(self):
        return f"({self.x}, {self.y})"

    def __repr__(self):
        return f"Point({self.x}, {self.y})"


class Money:
    def __init__(self, cents):
        self.cents = cents

    def __format__(self, spec):
        return f"<{spec}|{self.cents / 100:.2f}>"


class Plain:
    def __str__(self):
        return "plain"


def show(value):
    print("shown", value)
    return value


print("{} and {}".format("a", 1))
print("{1} {0} {1}".format("a", 2.5))
print("{name} is {age}".format(name="Ann", age=30))
print("{:>8}|{:<8}|{:^8}|{:*^9}".format("a", "b", "c", "d"))
print("{:05d} {:+.2f} {:x} {:,} {:%}".format(42, 3.14159, 255, 1234567, 0.25))
print("{0!r} {0!s} {0!r:>6}".format("q"))
print("{:{}} | {:{w}.{p}f}".format("ab", 5, 2.71828, w=9, p=3))
print("{{}} {{{}}} }}{{".format(1))
print("".format(), "no fields".format(1, 2))
print("{0.x} {0.y} {0.kind} {p.x:>4}".format(Point(1, 2), p=Point(3, 4)))
print("{0[0]} {0[1]} {1[key]} {1[other]:.1f}".format([7, 8], {"key": 1.5, "other": 2.25}))
print("{0[1]} {0[2][0]}".format((1, "two", [3])))
print("{} {} {}".format(None, True, [1, "a", None]))
print("{} {!r} {}".format(Point(1, 2), Point(3, 4), {"p": Point(5, 6)}))
print("{:x} {}".format(Money(1250), Money(5)))
print("{} {}".format(2**100, 1 + 2j), "{:,}".format(2**70))
print("{b} {a}".format(a=show(1), b=show(2)))
print("{} {}".format(show("x"), show("y")))
print("é{}ü{:é>4}".format("ñ", "ö"))

# Formats that are only known when the program runs.
formats = ["{} {}", "{1} {0}", "{0!r:>5} {1:>5}", "{0}{{}}{1!s}", "{0!a} {1!r}"]
for form in formats:
    print(form.format("é", 12))
row = "{name:<{width}}|{value:>8.2f}|"
for name, value in [("a", 1.5), ("bcd", 22.75)]:
    print(row.format(name=name, value=value, width=6))
everything = "{} " * 9
print(everything.format(1, 2.5, "s", None, True, [1], {"k": (1, 2)}, 2**80, 1j))
print(("{:>6}" * 3).format(True, 7, 2**64))
index = "{0[1]} {1[k]} {2[3]} {3[1][0]} {4[é]}"
print(index.format([1, 2], {"k": "v"}, {3: "three"}, ("a", ["b"]), {"é": 1}))
letters = "{0[1]}{0[2]}"
print(letters.format("aéü"))
pair = "{} / {}"
print(pair.format(Point(1, 2), Plain()))
pair = "{!r} / {!s:>10}"
print(pair.format(Point(1, 2), Point(3, 4)))

# Lists and dicts of values.
items = ["a", "b", "c"]
print("{}-{}-{}".format(*items))
print("{2}{1}{0}{3}".format(*items, "d"))
print("{} {} {}".format(*(1, "x"), 2.5))
print("{} {}".format(*range(2)))
options = {"x": 1, "y": 2}
print("{x} {y} {z}".format(z=3, **options))
print("{x} {y:>3}".format_map(options))
print("{a} {b!r}".format_map({"a": 1, "b": "two"}))

# As a function.
print(list(map("{:>4}".format, [1, 22, 333])))
wrap = "[{}]".format
print(wrap("a"), wrap("b"))
mixed = [1, "a", 2.5, None, Point(0, 1)]
for item in mixed:
    print("{}".format(item), "{0!r:>12}".format(item), pair.format(item, item))


def attempt(form, *values):
    try:
        print(form.format(*values))
    except (IndexError, KeyError, ValueError, TypeError) as error:
        print(type(error).__name__, error)


for form in [
    "{} {} {}", "{5}", "{name}", "{", "}", "a}b", "a{", "{0", "{0!", "{0!r", "{0!rx}", "{0!z}", "{0:", "{0:{1}", "{} {0}", "{0} {}",
    "{0:>q}", "{0[}", "{0[]}", "{0[1]x}", "{0.}", "{0:{0:{0}}}", "{0[9]}", "{0[x]}", "{a{b}}", "{:d}", "{:.2f}", "{!r:d}",
]:
    attempt(form, "ab", 3)
attempt("{0[0]}", 5)
attempt("{0[3]}", [1, 2])
attempt("{0[a]}", [1, 2])
attempt("{0[a]}", {"b": 1})
attempt("{0[7]}", {1: 1})
attempt("{0[2]}", (1, 2))
attempt("{:>5}", [1])
attempt("{:>5}", None)
attempt("{:>5}", Plain())
try:
    print("{} {}".format(1))
except IndexError as error:
    print(error)
try:
    print("{a}".format(b=1))
except KeyError as error:
    print(error)
try:
    print("{}".format_map({"a": 1}))
except ValueError as error:
    print(error)


class Broken:
    text = ""

    def __str__(self):
        if not self.text:
            raise ValueError("no text")
        return self.text


for form in ["{}", "{!s:>5}", "{:{}}"]:
    try:
        print(form.format(Broken(), 5))
    except (ValueError, TypeError) as error:
        print(error)
try:
    print("{} {}".format([1, 2], Broken()))
except ValueError as error:
    print(error)
