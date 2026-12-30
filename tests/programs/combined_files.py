import os
import io
from dataclasses import dataclass, field, asdict
from enum import Enum
from functools import wraps


class Mode(Enum):
    TEXT = "w"
    BYTES = "wb"


@dataclass
class Log:
    lines: list = field(default_factory=list)

    def write(self, text): self.lines.append(text)


def logged(func):
    @wraps(func)
    def wrapper(*args, **kwargs):
        print(func.__name__, *args[1:], file=log)
        return func(*args, **kwargs)
    return wrapper


@logged
def save(path, *rows, encoding="utf-8", seen=[]):
    seen.append(len(rows))
    with open(path, "w", encoding=encoding, newline="") as f:
        for row in rows: print(row, file=f)
    return seen


def load(path, into, **options):
    with open(path, **options) as f:
        into += f
        into += ("end",)


log = Log()
path = "combined_test.txt"
try:
    print(save(path, "é", "b"), save(path, "ü", encoding="latin-1"))
    got = []
    load(path, got, encoding="latin-1")
    load(path, got, **{"encoding": "latin-1"})
    print(got, "".join(log.lines).split())
    for mode in Mode:
        with open(path, mode.value) as f:
            f.write(b"xyz" if mode is Mode.BYTES else "abc")
        with open(path, "rb") as f:
            print(mode.name, f.read())
    counts = {}
    with open(path, "rb") as f:
        counts |= {"size": len(f.read())}
    counts.update([("lines", len(got))])
    print(counts)
    try: save(path, "€", encoding="ascii")
    except UnicodeEncodeError as e: print(type(e).__name__, isinstance(e, ValueError))
finally:
    os.remove(path)
