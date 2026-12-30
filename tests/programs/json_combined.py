import json
import io
from dataclasses import dataclass, asdict, field
from enum import IntEnum, StrEnum
from functools import wraps


class Level(IntEnum):
    LOW = 1
    HIGH = 2


class Color(StrEnum):
    RED = "red"


@dataclass
class User:
    name: str
    tags: list = field(default_factory=list)
    age: int = 0


def logged(func):
    @wraps(func)
    def wrapper(*args, **kwargs):
        print(func.__name__)
        return func(*args, **kwargs)
    return wrapper


@logged
def load(text): return json.loads(text)


def walk(value, out, seen=[]):
    seen.append(1)
    if isinstance(value, dict):
        for key, item in value.items(): out.append(key); walk(item, out)
    elif isinstance(value, list):
        for item in value: walk(item, out)
    else: out.append(str(value))
    return len(seen)


users = [User("a", ["x"], 3), User("b")]
text = json.dumps([asdict(u) for u in users])
print(text)
data = load(text)
found = []
print(walk(data, found), found)
data[0]["age"] += 1
data[0]["tags"] += ["y"]
print(json.dumps(data, sort_keys=True, indent=1))
again = [User(**{"name": d["name"], "tags": d["tags"]}) for d in data if isinstance(d, dict)]
print(again)
d = {"a": 1}
d |= {"b": 2}
d.update(c=3)
print(json.dumps(d), json.dumps({"l": [Level.HIGH.value], "c": Color.RED.value}))
print(json.dumps([]), json.dumps({}), json.dumps({"x": []}))
options = {"indent": 2}
print(json.dumps([1, "é", None, True, 1.5], separators=(",", ":")), json.dumps(*[[1, 2]]))
try: load("[1,")
except json.JSONDecodeError as e: print(e, e.pos, isinstance(e, ValueError))
merged = {**json.loads('{"a": {"b": [1, 2.5]}}'), "z": 0}
print(merged)
merged.update({"q": None})
del merged["a"]
print(merged, "z" in merged)
print("-".join(["a", "b"]), "-".join([Color.RED, Color.RED]))
