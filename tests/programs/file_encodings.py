# Encodings of text files. Line ends are never translated here, as
# they depend on the system.
import os

path = "rustpy_test_encodings.txt"
TEXT = "a\u00e9\u20ac\n"


def attempt(label, action):
    try:
        print(label, "->", repr(action()))
    except (ValueError, LookupError, TypeError) as e:
        print(label, "!!", type(e).__name__, e)


def content():
    with open(path, "rb") as f:
        return f.read()


def fill(data):
    with open(path, "wb") as f:
        f.write(data)


def read(encoding, errors="strict"):
    with open(path, encoding=encoding, errors=errors, newline="") as f:
        return f.read()


MARKED = ["utf-8-sig", "utf-16", "utf-16-le", "utf-16-be", "utf-32", "utf-32-le", "utf-32-be"]
SIMPLE = ["utf-8", "ascii", "latin-1", "cp1252", "cp437", "cp850", "iso8859-15", "koi8-r", "mac-roman"]

for encoding in MARKED + ["utf-8", "cp1252", "iso-8859-15"]:
    with open(path, "w", encoding=encoding, newline="") as f:
        f.write(TEXT)
        f.write("")
        f.write("b\r\nc\rd")
        print(f.encoding, f.errors)
    print(content())
    with open(path, "a", encoding=encoding, newline="") as f:
        f.write("e")
    with open(path, encoding=encoding) as f:
        print([line for line in f], f.read() == "")
    with open(path, encoding=encoding, newline="") as f:
        print(repr(f.read(2)), repr(f.readline()), repr(f.read(3)), f.readlines())
        f.seek(0)
        print(repr(f.readline()))
    with open(path, "r+", encoding=encoding, newline="") as f:
        print(repr(f.read()))
        f.write("Z")
    print(content()[-7:])
    with open(path, "w", encoding=encoding, newline="") as f:
        f.write("abc")
        f.seek(0)
        f.write("Q")
    print(content())
    with open(path, "w", encoding=encoding) as f:
        pass
    print(content(), repr(read(encoding)))

# Errors in files
fill(b"a\x00b\x00")
attempt("no mark", lambda: read("utf-16"))
attempt("no mark", lambda: b"a\x00b\x00".decode("utf-16"))
fill(b"\xfe\xff\x00a\x00\r\x00\n\x00b\xd8")
for errors in ["strict", "replace", "ignore", "backslashreplace"]:
    attempt(errors, lambda: read("utf-16", errors))
fill(b"\xff")
attempt("short", lambda: read("utf-16"))
fill(b"caf\xe9 \x81\n")
for encoding in SIMPLE:
    attempt(encoding, lambda: read(encoding))
    attempt(encoding, lambda: read(encoding, "backslashreplace"))
with open(path, "w", encoding="ascii", newline="") as f:
    attempt("write", lambda: f.write("abc\u00e9"))
    print(f.write("fine"))
print(content())
with open(path, "w", encoding="cp1252", errors="xmlcharrefreplace", newline="") as f:
    f.write("\u20ac\u2713\n")
print(content())
attempt("unknown", lambda: open(path, encoding="nope"))
attempt("handler", lambda: b"\xff".decode("utf-8", "nope"))
big = "\u4f60\u597d w\u00f6rld \U0001f600\n" * 9000
with open(path, "w", encoding="utf-16", newline="") as f:
    f.write(big)
with open(path, encoding="utf-16") as f:
    print(sum(len(line) for line in f), os.path.getsize(path), read("utf-16") == big)
os.remove(path)

# Which ends of lines count
for encoding in ["utf-8", "utf-16"]:
    with open(path, "w", encoding=encoding, newline="") as f:
        f.write("a\r\nb\nc\rd\r\r\n\n\r\ne\r")
    for newline in [None, "", "\n", "\r\n"]:
        with open(path, encoding=encoding, newline=newline) as f:
            print(encoding, repr(newline), f.readlines())
os.remove(path)
