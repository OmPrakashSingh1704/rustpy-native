import shapes as sh
import pkg.deep
from onlytypes import Names
from shapes import Box, Either, Handler, Items, Key, Point, Row, Sized2, T, use
from pkg import Short, convert, Deep
class Thing:
    def size(self): return 3
class Big(Point):
    z: int
def first(xs: Names) -> T: return xs[0]
rows: list[Row[int]] = []
items: Items = Items()
print(rows, items, Box[int](2).v, Key(3), list(map(Key, [1])), isinstance("a", Either), isinstance(1.5, Either))
items.append(sh.Item(1))
print(items, Point(x=1, at=items[0]), sh.Point(x=2, at=items[0])["x"], sh.Box[str]("s").v, sh.Key(9), Big(x=1, at=items[0], z=3)["z"])
print(use(Thing()), isinstance(Thing(), Sized2), isinstance(Box(1), sh.Sized2), convert(int, 4), first(["q"]))
d: Short = {}
d["a"] = pkg.deep.Deep()
print(len(d), type(d["a"]).__name__)
def f(h: Handler, e: sh.Handler): return h(1) + e(2)
print(f(lambda x: x, lambda x: x))
