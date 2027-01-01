from typing import NotRequired, Required, TypedDict


class Point(TypedDict):
    """A place."""
    x: int
    y: int


class Movie(TypedDict, total=False):
    name: Required[str]
    year: int
    tags: list[str]


class Named(Point):
    label: NotRequired[str]


Options = TypedDict("Options", {"deep": bool, "level": int})


def length(p: Point) -> int:
    return p["x"] + p["y"]


p: Point = {"x": 1, "y": 2}
q = Point(x=3, y=4)
print(p, q, length(p), length(q), q == {"x": 3, "y": 4}, type(q).__name__)
q["x"] += 10
print(q["x"], sorted(q), len(q), q.get("z"))
m: Movie = {"name": "Brazil", "year": 1985}
m["tags"] = ["dark"]
print(m, m["name"].upper(), "year" in m)
n = Named(x=1, y=2, label="n")
print(n, n["label"])
points: list[Point] = []
print(points)
points.append(p)
points.append(Point(x=0, y=0))
print([length(p) for p in points], Options(deep=True, level=3)["level"])
print(Point(p), Point())


def make(x) -> Point:
    return Point(x=x, y=x * 2)


print(make(4))
