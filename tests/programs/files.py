import os
import sys

folder = "natrix_test_files"
if not os.path.exists(folder):
    os.mkdir(folder)
path = os.path.join(folder, "notes.txt")

with open(path, "w") as f:
    print(f.write("first line\nsecond line\n"), f.name.replace("\\", "/"), f.mode, f.closed)
    f.writelines(["third\n", "grün ✓\n"])
    print("printed", 1, 2.5, sep="-", end="!\n", file=f)
    print(file=f)
    print([1, 2], {"a": 1}, file=f, flush=True)
print(f.closed)

with open(path, encoding="utf-8") as f:
    text = f.read()
print(repr(text), len(text), os.path.getsize(path) > len(text))
with open(path) as f:
    for number, line in enumerate(f, 1):
        print(number, line.rstrip())
with open(path) as f:
    for line in f:
        if line.startswith("second"):
            break
        print("skipped", repr(line))
    else:
        print("not reached")
    print(repr(f.readline()), repr(f.readline()))
    print(f.readlines(), repr(f.read()), repr(f.readline()))

print([line.strip() for line in open(path)][:2], len(list(open(path))), sorted(open(path))[0] == "\n")
print({i: len(line) for i, line in enumerate(open(path))})
with open(path) as a, open(path) as b:
    print([x == y for x, y in zip(a, b)])

with open(path, "a") as f:
    f.write("appended")
print(open(path).read()[-15:].split("\n"))
f = open(path)
print(f.read(5), f.read(3), f.tell(), f.seek(0), f.read(5), f.seek(0, 2) == os.path.getsize(path), repr(f.read()))
f.close()
f.close()

with open(path, "r+") as f:
    f.write("FIRST")
    f.seek(0)
    print(f.readline().strip(), f.readable(), f.writable())
with open(path, "w+") as f:
    f.write("one\ntwo\n")
    f.seek(0)
    print(f.read())

with open(path, "w", newline="") as f:
    f.write("a\r\nb\rc\nd")
print(open(path).readlines(), open(path, newline="").readlines(), open(path, newline="\n").readlines())
with open(path, "w", newline="\r\n") as f:
    f.write("x\ny\n")
print(os.path.getsize(path), repr(open(path).read(3)))
with open(path, "w", encoding="utf-8-sig") as f:
    f.write("mark")
print(open(path, encoding="utf-8-sig").read(), len(open(path, encoding="utf-8").read()))


class Log:
    def __init__(self, path):
        self.file = open(path, "w")
        self.lines = 0

    def add(self, text):
        self.lines += 1
        self.file.write(f"{self.lines}: {text}\n")


log = Log(path)
log.add("a")
log.add("b")
log.file.close()
print(open(path).read(), end="")

big = "0123456789abcdef\n" * 20000
with open(path, "w") as f:
    f.write(big)
with open(path) as f:
    count = 0
    for line in f:
        count += len(line)
print(count, open(path).read() == big)


def attempt(action):
    try:
        action()
        print("fine")
    except FileNotFoundError as error:
        print("missing:", str(error).split("]")[0])
    except UnicodeDecodeError as error:
        print("text:", error)
    except OSError as error:
        print("system:", error)
    except ValueError as error:
        print("value:", error)


def write_to_reader():
    with open(path) as f:
        f.write("x")


def read_closed():
    f = open(path)
    f.close()
    f.read()


attempt(lambda: open("missing file.txt"))
attempt(lambda: os.remove("missing file.txt"))
attempt(lambda: open(path, "rw"))
attempt(write_to_reader)
attempt(read_closed)
attempt(lambda: open(path, "x") if False else open(path))

os.rename(path, path + ".old")
print(os.path.exists(path), os.path.isfile(path + ".old"), os.path.isdir(folder), os.path.isdir(path))
os.makedirs(os.path.join(folder, "a", "b"), exist_ok=True)
os.makedirs(os.path.join(folder, "a", "b"), exist_ok=True)
print(sorted(os.listdir(folder)))
os.rmdir(os.path.join(folder, "a", "b"))
os.rmdir(os.path.join(folder, "a"))
os.remove(path + ".old")
os.rmdir(folder)
print(os.path.exists(folder))
print(os.path.basename("a/b/c.txt"), os.path.dirname("a/b/c.txt"), os.path.split("x"), os.path.split("/x"))
print(os.path.splitext("dir.d/file.tar.gz"), os.path.splitext(".bashrc"), os.path.splitext("dir.d/file"), os.path.splitext("..a.b"))
print(os.path.isabs("a"), os.path.join("a", "/b"), os.path.join("a/", "b"), os.path.join("", "b"))
print(os.getenv("NATRIX SURELY NOT SET", "default"), os.getcwd() != "", len(sys.argv))
print(os.getenv("NATRIX SURELY NOT SET"), os.getenv("NATRIX SURELY NOT SET") or "nothing", os.getenv("PATH") is None)

# The attributes of the errors
try:
    open("missing file.txt")
except OSError as e:
    print(e.errno, e.strerror, e.filename, e.filename2, e.args, type(e).__name__)
    print(repr(e))
try:
    os.rename("missing file.txt", "other.txt")
except OSError as e:
    print(e.errno, e.filename, e.filename2, e.args[0])
