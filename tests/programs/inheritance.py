"""Inheritance, overriding, super() and special methods."""

class Animal:
    sound = "..."
    count = 0

    def __init__(self, name):
        self.name = name
        Animal.count += 1

    def speak(self):
        return f"{self.name} says {self.sound}"

    def kind(self):
        return "animal"

    def describe(self):
        return self.kind() + ": " + self.speak()

    def __str__(self):
        return f"<{self.name}>"

class Dog(Animal):
    sound = "Woof"

    def __init__(self, name, breed):
        super().__init__(name + "!")
        self.breed = breed

    def kind(self):
        return "dog/" + super().kind()

    def fetch(self):
        return self.breed + " fetches"

class Cat(Animal):
    def kind(self):
        return "cat"

    def speak(self):
        return super().speak() + " (quietly)"

class Puppy(Dog):
    def __init__(self, name):
        Dog.__init__(self, name, "small")
        self.toys = []

    def kind(self):
        return "puppy/" + super().kind()

    def __repr__(self):
        return f"Puppy({self.name!r})"

rex, tom, bit = Dog("Rex", "Collie"), Cat("Tom"), Puppy("Bit")
pets = [rex, tom, bit]
for pet in pets:
    print(pet, pet.describe(), isinstance(pet, Dog), isinstance(pet, (Cat, Puppy)))
print(rex.fetch(), bit.fetch(), Animal.count, Dog.count, Dog.sound, Cat.sound, str(bit), [bit], rex.sound)
for pet in pets:
    if isinstance(pet, Dog):
        print(pet.breed, pet.fetch(), end="; ")
bit.toys.append("ball")
print(bit.toys, bit.name)
Dog.sound = "WOOF"
print(rex.speak(), tom.speak())

class Shape:
    def area(self):
        pass

    def bigger(self, other):
        return self if self.area() >= other.area() else other

class Square(Shape):
    def __init__(self, side):
        self.side = side

    def area(self):
        return self.side * self.side * 1.0

class Circle(Shape):
    def __init__(self, r):
        self.r = r

    def area(self):
        return 3.0 * self.r * self.r

shapes = [Square(3), Circle(2), Square(1)]
print([s.area() for s in shapes], sum([s.area() for s in shapes]), shapes[0].bigger(shapes[1]) is shapes[1], shapes[1].bigger(shapes[2]) is shapes[1])
shapes.append(Circle(1))
print(len(shapes), shapes[-1].area())

class Vec:
    def __init__(self, x, y):
        self.x = x
        self.y = y

    def __add__(self, other):
        return Vec(self.x + other.x, self.y + other.y)

    def __sub__(self, other):
        return Vec(self.x - other.x, self.y - other.y)

    def __mul__(self, k):
        return Vec(self.x * k, self.y * k)

    def __rmul__(self, k):
        return self * k

    def __neg__(self):
        return Vec(-self.x, -self.y)

    def __eq__(self, other):
        return isinstance(other, Vec) and self.x == other.x and self.y == other.y

    def __lt__(self, other):
        return self.length2() < other.length2()

    def __le__(self, other):
        return self.length2() <= other.length2()

    def length2(self):
        return self.x * self.x + self.y * self.y

    def __repr__(self):
        return f"Vec({self.x}, {self.y})"

    def __bool__(self):
        return self.x != 0 or self.y != 0

    def __getitem__(self, i):
        return (self.x, self.y)[i]

    def __setitem__(self, i, value):
        if i == 0:
            self.x = value
        else:
            self.y = value

    def __contains__(self, n):
        return n == self.x or n == self.y

    def __len__(self):
        return 2

v, w = Vec(1, 2), Vec(3, 4)
print(v + w, v - w, v * 3, 3 * v, -v, v + w * 2, v == Vec(1, 2), v != w, v == w, v < w, v > w, v <= w, v >= w)
v += w
v *= 2
print(v, v[0], v[1], len(v), 8 in v, 9 not in v, bool(v), bool(Vec(0, 0)), not Vec(0, 0), "yes" if Vec(0, 1) else "no")
v[0] = 5
print(v, f"{v} {v!r:>12}", str(v) + repr(w), [v, w], {"v": v}, (v, 1))
vs = [Vec(3, 3), Vec(1, 1), Vec(-1, 1), Vec(2, 0)]
print(sorted(vs), sorted(vs, reverse=True), min(vs), max(vs), min(vs[0], vs[1]), Vec(1, 1) in vs, vs.index(Vec(2, 0)), vs.count(Vec(1, 1)))
vs.sort()
vs.remove(Vec(1, 1))
print(vs, vs == [Vec(-1, 1), Vec(2, 0), Vec(3, 3)], (1, Vec(0, 1)) == (1, Vec(0, 1)), [Vec(1, 2)] != [Vec(1, 3)], {1: v} == {1: Vec(5, 12)})
print(sorted([(2, "b"), (1, "a")]), Vec(0, 0) or w, v and w)

class Money:
    def __init__(self, cents):
        self.cents = cents

    def __eq__(self, other):
        return self.cents == other.cents

    def __gt__(self, other):
        return self.cents > other.cents

    def __str__(self):
        return f"${self.cents / 100:.2f}"

print(Money(250), Money(1) == Money(1), Money(1) < Money(2), Money(3) > Money(2), str(max([Money(5), Money(700)])))
log = []

class Noisy:
    def __init__(self, n):
        self.n = n

    def __str__(self):
        global log
        log = log + [self.n]
        return "noisy" + str(self.n)

noisy = [Noisy(1), Noisy(2)]
print(noisy[0], log, noisy[1], str(noisy[0]) + "?", log)
print(log)

class Base:
    def __init__(self, n):
        self.n = n

    def __lt__(self, other):
        print("Base.lt", end=" ")
        return self.n < other.n

    def __gt__(self, other):
        print("Base.gt", end=" ")
        return self.n > other.n

    def __eq__(self, other):
        print("Base.eq", end=" ")
        return self.n == other.n

class Derived(Base):
    def __lt__(self, other):
        print("Derived.lt", end=" ")
        return self.n < other.n

    def __eq__(self, other):
        print("Derived.eq", end=" ")
        return self.n == other.n

x, y = Base(1), Derived(2)
print(x < y, y < x, x > y, y > x, x == y, y == x, x != y, x == Base(1))
