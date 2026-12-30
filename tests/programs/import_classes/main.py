import zoo
import zoo.base as base
from zoo import register, Animal
@zoo.register
class Dog(zoo.Animal):
    class Tag(base.Animal.Tag):
        color = "blue"
class Swims:
    def go(self):
        return "swims"
@register
class Fish(base.Animal, Swims):
    legs = 0
class Outer:
    class Inner:
        pass
    class Err(ValueError):
        pass
d = Dog("d")
print(d.label, d.legs, Fish.new("f").label, Fish("g").go(), Fish("h").legs, [k.__name__ for k in zoo.kinds])
print(type(d).__name__, zoo.Animal.make("m").label, Animal.new("q").name, type(base.Animal("z")).__name__)
print({base.Tag(): 1}[d.tag.outer()], list(base.Animal.Big("b")), base.Animal.Big.__name__, base.Animal.__name__)
print(Dog, zoo.Animal, base.Animal.Big, Outer.Inner)
print(str(Outer.Inner())[:30], str(base.Animal("x"))[:30], str(base.Animal.Big("x"))[:34])
try:
    raise base.Animal.Tag.Deep("deep")
except base.Animal.Tag.Deep as e:
    print(type(e).__name__, e)
class Log:
    def __enter__(self):
        return self
    def __exit__(self, t, e, b):
        print(t)
        return True
with Log():
    raise Outer.Err("x")
with Log():
    raise base.Animal.Tag.Deep("x")
