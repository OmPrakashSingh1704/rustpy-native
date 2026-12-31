# Files: iterating by hand, truncate, buffer and detach, errors, and modes that
# only the running program knows.
import io
import os
import sys

path = "natrix_test_objects.txt"


def attempt(label, action):
    try:
        print(label, "->", action())
    except io.UnsupportedOperation as e:
        print(label, "unsupported:", repr(e), e.args, isinstance(e, ValueError), isinstance(e, OSError), e.errno)
    except (OSError, ValueError) as e:
        print(label, "failed:", type(e).__name__, e)


with open(path, "w", newline="") as f:
    f.write("one\ntwo\nthree\nfour\n")

# next()
with open(path) as f:
    print(repr(next(f)), iter(f) is f)
    for line in f:
        print("loop", line.strip())
        break
    print(next(f).strip(), next(f, "end").strip(), next(f, "end"), next(f, None))
    try:
        next(f)
    except StopIteration:
        print("stopped")
with open(path, "rb") as f:
    print(next(f), next(f), f.read(3), f.read())
with open(path) as f:
    header = next(f)
    print(repr(header), [line[0] for line in f])

# truncate()
with open(path, "r+", newline="") as f:
    print(f.readline(), f.tell(), f.seek(4), f.truncate(), f.tell(), repr(f.read()))
    f.write("more")
    print(f.truncate(6), f.tell(), os.path.getsize(path))
    f.seek(0)
    print(repr(f.read()))
with open(path, "ab") as f:
    print(f.tell(), f.truncate(2), f.write(b"xyz"), f.flush(), f.tell())
with open(path, "rb+") as f:
    print(f.read(1), f.truncate(8), f.read())
attempt("cut", lambda: open(path).truncate(1))
attempt("cut", lambda: open(path, "rb").truncate())
attempt("cut", lambda: open(path, "r+").truncate(-1))

# buffer and detach()
with open(path, "w", newline="") as f:
    f.write("text ")
    f.flush()
    f.buffer.write(b"\xc3\xa9 bytes ")
    f.buffer.flush()
    f.write("text")
    print(f.buffer, f.buffer is f.buffer, f.buffer.mode, f.buffer.name == f.name, f.buffer.closed)
    data = f.buffer
print(f.closed, data.closed, open(path, encoding="utf-8").read())
with open(path, "rb") as f:
    print(f.read())
t = open(path, "w")
t.buffer.close()
print(t.closed)
attempt("write", lambda: t.write("x"))
t = open(path, "w")
t.write("before ")
data = t.detach()
attempt("write", lambda: t.write("x"))
attempt("detach", lambda: t.detach())
attempt("closed", lambda: t.closed)
print(data, data.closed, data.write(b"after"))
data.close()
print(open(path).read())


# errors
def misuse(t, mode):
    if mode == "w":
        t.write("12345")
        attempt("read", lambda: t.read())
        attempt("readline", lambda: t.readline())
        attempt("next", lambda: next(t))
        attempt("list", lambda: list(t))
    else:
        attempt("write", lambda: t.write("x"))
        attempt("print", lambda: print("x", file=t))
    attempt("seek", lambda: t.seek(1, 1))
    attempt("seek", lambda: t.seek(-1, 2))
    attempt("seek", lambda: t.seek(-1))
    attempt("seek", lambda: t.seek(0, 7))
    print(t.readable(), t.writable(), t.seekable())
    t.close()
    attempt("closed", lambda: t.tell())
    attempt("closed", lambda: t.truncate())
    attempt("closed", lambda: t.seekable())


misuse(open(path, "w"), "w")
misuse(open(path), "r")
with open(path, "rb") as b:
    attempt("write", lambda: b.write(b"x"))
    attempt("seek", lambda: b.seek(-1))
    attempt("seek", lambda: b.seek(0, 7))
attempt("closed", lambda: b.read())
attempt("closed", lambda: b.readline())
attempt("closed", lambda: b.seek(0))
attempt("closed", lambda: b.tell())
with open(path, "wb") as w:
    attempt("read", lambda: w.read())
    attempt("read", lambda: w.readlines())
    w.write(b"1\n22\n")
attempt("closed", lambda: w.write(b"x"))
attempt("stdout", lambda: sys.stdout.read())


# modes that are not constant
def load(path, mode):
    with open(path, mode) as f:
        return f.read()


def save(path, data, binary=False):
    with open(path, "wb" if binary else "w") as f:
        return f.write(data)


for mode in ["r", "rb"]:
    data = load(path, mode)
    print(type(data).__name__, len(data) > 4, data == b"1\n22\n", data == "1\n22\n")
    if isinstance(data, bytes):
        print(data.decode().split())
    else:
        print(data.split())
print(save(path, "a\u00e9"), load(path, "rt"), save(path, b"\x00\xff", True), load(path, "rb"))
save(path, b"x\ny\n", binary=True)
for mode in ["r", "rb", "r+b"]:
    with open(path, mode) as f:
        print(f.mode, f.readable(), f.writable(), next(f), [line for line in f], f.closed)
        f.seek(0)
        print(f.readline(), f.tell(), f.readlines())
        if "b" in mode:
            print(f)
MODE = "a" + "b"
with open(path, MODE) as g:
    print(g.write(b"end"))
    attempt("read", lambda: g.read())
kind = "b"
print(open(path, "r" + kind).read())
print(open(path, f"r{kind}").read())
print(io.open(path, "rb").read(1), io.open(path).read(1))


class Tee:
    def __init__(self, *files):
        self.files = files

    def write(self, text):
        for f in self.files:
            f.write(text)


with open(path, "w") as f:
    print("to both", 7, file=Tee(f, sys.stdout))
print(open(path).read(), end="")
os.remove(path)
