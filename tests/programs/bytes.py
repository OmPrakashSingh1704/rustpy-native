import os

b = b"hello \x00\xff\n\t'\\"
print(b, len(b), b[0], b[-1], b[1:4], b[::-1], b[::2])
print(b"it's", b'say "hi"', b'both \' and "', b"", b"a" b"b", rb"\d+\n", Rb'\x41', b"""multi
line""")
print(str(b"abc"), repr(b"abc"), f"{b'x'} {b'y'!r}", [b"a", None], {b"k": b"v"}, (b"t",))
for c in b"abc":
    print(c, end=" ")
print()
print(list(b"abc"), sum(b"abc"), max(b"abc"), sorted(b"cab"), [x + 1 for x in b"\x01\x02"])
print(b"b" in b"abc", 98 in b"abc", 200 in b"abc", b"xx" not in b"abc", b"" in b"")
print(b"a" + b"b" * 3, 2 * b"xy", b"a" < b"b", b"a" == b"a", b"a" != b"\xff", b"\xff" > b"\x7f", b"ab" < b"abc")
x = b"start"
for i in range(3):
    x += b"\xfe" + bytes([i])
print(x, len(x))
print(bytes(), bytes(4), bytes([1, 2, 255]), bytes(b"copy"), bytes(range(5)), bytes((65, 66)), bytes(i * 2 for i in range(3)))
print(bytes("héllo", "utf-8"), bytes("abc", encoding="ascii"), "héllo wörld €".encode(), "é".encode("latin-1"), "a€b".encode("ascii", "ignore"), "a€b".encode("ascii", errors="replace"))
print(b"h\xc3\xa9".decode(), b"\xe9".decode("latin-1"), str(b"abc", "utf-8"), b"a\xffb".decode("utf-8", "replace"), b"a\xffb".decode(errors="ignore"), b"a\xffb".decode("ascii", "ignore"))
print(b"abc".hex(), bytes.fromhex("61 62 ff"), bytes.fromhex(""))
print(b"  a b\xa0 c \x1c ".split(), b" x ".strip(), b"\xa0x\xa0".strip(), b"xxaxx".strip(b"x"), b"xxaxx".lstrip(b"x"), b"a,b,,c".split(b","), b"a,b,c".rsplit(b",", 1))
print(b"a\nb\r\nc\x0bd\x0ce\x1cf\x85g".splitlines(), b"a\nb\n".splitlines(True))
print(b"Hello World \xe9".upper(), b"Hello \xc9".lower(), b"hello world".title(), b"HELLO".capitalize(), b"aBc".swapcase())
print(b"abc".isalpha(), b"\xe9".isalpha(), b"12".isdigit(), b"a1".isalnum(), b" \t".isspace(), b"\x1c".isspace(), b"\xa0".isspace(), b"AB".isupper(), b"ab".islower(), b"Ab Cd".istitle(), b"\x1c".isascii(), b"\x80".isascii())
print(b",".join([b"a", b"\xff", b"c"]), b"".join([b"x"]), b"a-b-c".replace(b"-", b"\xff\xfe"), b"aaa".replace(b"a", b"b", 2))
print(b"a=b=c".partition(b"="), b"a=b=c".rpartition(b"="), b"abc".partition(b"\xff"))
print(b"abcabc".find(b"c"), b"abcabc".rfind(b"c"), b"\xff\xfe\xfd".find(b"\xfd"), b"abc".find(99), b"abc".find(b"z"), b"abca".count(b"a"), b"abca".count(97), b"abcabc".index(b"c", 3))
print(b"abc".startswith(b"ab"), b"abc".endswith(b"bc"), b"pre-x".removeprefix(b"pre-"), b"x.py".removesuffix(b".py"))
print(b"ab".center(6), b"ab".ljust(5, b"\xff"), b"ab".rjust(5, b"0"), b"-5".zfill(5))
print(sorted([b"b", b"\xff", b"", b"ab"]), {b"a", b"a"}, hash(b"a") == hash(b"a"), bool(b""), bool(b"\x00"))
d = {b"one": 1, b"two": 2}
print(d[b"one"], d.get(b"three"), b"two" in d)
print(isinstance(b"a", bytes), isinstance("a", bytes), type(b"a").__name__)


def first(data):
    return data[0] if data else None


print(first(b"z"), first(b""))
up = bytes.upper
print(up(b"q"), list(map(bytes.upper, [b"m", b"n"])))
for bad in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]:
    try:
        if bad == 0:
            print(b"abc"[5])
        elif bad == 1:
            print(b"\xff".decode())
        elif bad == 2:
            print("€uro€€".encode("ascii"))
        elif bad == 3:
            print(bytes([256]))
        elif bad == 4:
            print(b"abc".index(b"z"))
        elif bad == 5:
            print(bytes.fromhex("6"))
        elif bad == 6:
            print(b"abc".find(300))
        elif bad == 7:
            print(b"a\xe2\x82".decode())
        elif bad == 8:
            print("x".encode("nonsense"))
        else:
            print(b"a".split(b""))
    except Exception as e:
        print(type(e).__name__, e)
path = "bytes_test.tmp"
with open(path, "wb") as f:
    print(f.write(b"line1\r\nline2\n\xff\xfe\x00"), f.tell(), f.name, f.mode)
    f.writelines([b"x\n", b"y"])
with open(path, "rb") as f:
    print(f, f.read(3), f.readline(), f.tell())
    print(f.seek(-3, 2), f.read(), f.read(5), f.seek(0), f.seek(2, 1))
    for line in f:
        print(line)
with open(path, mode="ab") as f:
    f.write(b"!")
with open(path, "r+b") as f:
    f.write(b"LINE")
    print(f.readlines(), f.mode)
with open(path, "rb") as f:
    data = f.read()
print(data, len(data), data.count(b"\n"))
try:
    open("missing.bin", "rb")
except FileNotFoundError as e:
    print("missing")
os.remove(path)
