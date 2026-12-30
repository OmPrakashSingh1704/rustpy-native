# print() with other files than those of open(), and the bytes of the standard output
import io
import sys


class Lines:
    def __init__(self):
        self.parts = []

    def write(self, text):
        self.parts.append(text)
        return len(text)


class Flushed(Lines):
    def __init__(self):
        super().__init__()
        self.flushes = 0

    def flush(self):
        self.flushes += 1


out = Lines()
print("a", 1, None, [2.5], sep="-", file=out)
print(file=out)
print("x", end="", file=out)
print("a", "b", sep="", end=None, file=out)
print(*[1, 2], *("t", "u"), file=out)
print(out.parts)
out = Flushed()
print("now", file=out, flush=True)
print(file=out, flush=True)
print("later", file=out, flush=False)
print(out.parts, out.flushes)


def report(text, file=None):
    print("report:", text, file=file)


report("standard")
report("other", sys.stdout)
sys.stdout.flush()
sys.stdout.buffer.write(b"bytes \xe2\x9c\x93\n")
sys.stdout.buffer.flush()
print(sys.stdout.buffer, sys.stdin.buffer.mode)

for action in [lambda: sys.stdout.read(), lambda: sys.stdin.write("x")]:
    try:
        print(action())
    except io.UnsupportedOperation as e:
        print(repr(e), e, isinstance(e, ValueError), isinstance(e, OSError))
