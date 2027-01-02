# An attribute with the same name in a class that has nothing to do with the descriptor.
class Field:
    def __set_name__(self, owner, name):
        self.name = "_" + name

    def __get__(self, obj, owner=None):
        return getattr(obj, self.name)

    def __set__(self, obj, value):
        setattr(obj, self.name, value)


class Person:
    age = Field()

    def __init__(self, name, age):
        self.name = name
        self.age = age


people = [Person(n, a) for n, a in zip("".join(["A", "B"]), [3, 4])]
print([(p.name, p.age, p._age) for p in people])
