# print() converts its values with str(), not format(), also with file, flush or *
import sys


class Both:
    def __str__(self):
        return "str"

    def __format__(self, spec):
        return "format"


class OnlyRepr:
    def __repr__(self):
        return "repr"

    def __format__(self, spec):
        return "format"


class Lines:
    def __init__(self):
        self.parts = []

    def write(self, text):
        self.parts.append(text)

    def flush(self):
        pass


b, r = Both(), OnlyRepr()
xs = [b, r]
print(b, r)
print(b, r, flush=True)
print(b, r, file=sys.stdout)
print(b, r, sep="-", end="!\n", flush=True)
print(*xs)
print(*xs, flush=True)
print(*xs, sep="+")
out = Lines()
print(b, r, file=out)
print(*xs, file=out)
print(b, file=out, flush=True)
print(out.parts)
ys = [Both(), Both()]
print(*ys)
print(*ys, sep="+")
print(*ys, flush=True)
print(*(b, 1))
print(f"{b} {r} {b!s} {r!s}", str(b), str(r))
print(f"[{7!s:>4}] [{b!s:>5}] [{r!s:<6}] [{2.5!s}] [{-3!s}]")
