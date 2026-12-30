# String methods and % formatting.
for s in ["hello world", "HELLO", "they're bill's", "a1b2", "", "  x ", "ß x", "éCOLE ñandú", "ὈΔΥΣΣΕΎΣ ΌΣ"]:
    print([s.title(), s.capitalize(), s.swapcase()], [s.istitle(), s.isupper(), s.islower()])
for s in ["12", "1.5", "", "abc", "ab1", " \t", "A", "é", "²", "½", "٣", "a b", "Ab Cd"]:
    print(repr(s), s.isdigit(), s.isdecimal(), s.isnumeric(), s.isalpha(), s.isalnum(), s.isspace(), s.isascii(), s.istitle())

print("a\nb\r\nc\rd\n".splitlines(), "a\n\nb".splitlines(True), "".splitlines(), [len(line) for line in "x\x0by\u2028z".splitlines(keepends=True)], "\n".splitlines())
print([s.zfill(5) for s in ["42", "-42", "+7", "abcdefg", "", "é"]])
print(["a".center(4) + "|", "ab".center(5, "*"), "ab".center(1), "abc".center(6, "é"), "x".ljust(3, ".") + "|", "x".rjust(3), "é".rjust(3, "-")])
print("a,b,c".split(",", 1), "a,b,c".rsplit(",", 1), "a,b,c".split(",", maxsplit=0), " a  b  c ".split(None, 1), " a  b  c ".rsplit(None, 1), " a  b  c ".split(maxsplit=5), "a b".split(sep=" "), "  ".split(None, 1), "aaa".rsplit("aa"), "x".rsplit())
print("k=v=w".partition("="), "k=v=w".rpartition("="), "k".partition("="), "k".rpartition("="))
key, _, value = "name: x: y".partition(": ")
print(key, value)
print("abcabc".rfind("b"), "abcabc".find("b", 2), "abcabc".find("b", 2, 4), "abc".find("", 3), "abc".find("", 4), "abc".rfind("z"), "ñabñ".rfind("ñ"), "abcabc".index("c"), "abcabc".rindex("c"), "abcabc".find("a", -3), "abc".find("c", None, -1), "abcabc".count("a", 1), "abc".count(""), "abc".count("", 5), "aéa".index("a", 1))
print("xxhixx".strip("x"), "abchiabc".lstrip("bca"), "hi!?".rstrip("?!"), "abc".strip(""), "éaé".strip("é"))
print("aaa".replace("a", "b", 2), "aaa".replace("a", "b", -1), "abc".replace("", "-"), "abc".replace("", "-", 2), "aaa".replace("a", "", count=1))
print("unhappy".removeprefix("un"), "file.py".removesuffix(".py"), "abc".removeprefix("x"))

print("%s is %d years and %.2f m" % ("Ann", 30, 1.756))
print("%5d|%-5d|%05d|%+d|% d|%x|%X|%o|%#x|%#o|%.3d|%+.3d|%#08x|%i|%u" % (42, 42, 42, 42, 42, 255, 255, 8, 255, 8, 5, 5, 255, 1, 2))
print("%d|%d|%05d|%-05d|" % (3.99, True, -3, 7))
print("%f|%e|%g|%G|%10.3f|%-10.1f|%010.2f|%+.0f|%#.0f|%.3g|%E" % (1.5, 12345.678, 1e-7, 1e20, 3.14159, 2.0, -3.5, 2.5, 3.0, 1234.5, 0.0))
print("%05f|%05f|%6.1f|%+f" % (float("inf"), float("nan"), -0.0, float("-inf")))
print("%s %r %a" % ("é", "é", "é😀"), "%10s|%-10s|%.2s|%5.1s|%05s" % ("a", "b", "abc", "xyz", "a"))
print("%s %s %s %s %s" % ([1, 2][:0], {"k": 1.0}, (1, 2), None, True))
print("%s" % 5, "%s" % "x", "%s" % [1, 2], "%s" % None, "%d%%" % 50, "100%%" % (), "%c%c" % (65, "z"), "%*d|%-*d|%.*f" % (5, 1, 4, 2, 2, 3.14159))
print("%(a)s and %(b)5s, %(a)s" % {"a": "x", "b": "y"}, "%(n)03d" % {"n": 7})
pattern = "%s-%s"
pair = (1, "b")
print(pattern % pair)
pattern %= ("x", 2.5)
print(pattern)


class Point:
    def __init__(self, x):
        self.x = x

    def __str__(self):
        return "<%d>" % self.x

    def __repr__(self):
        return "P%d" % self.x

    def __rmod__(self, other):
        return "unused"


print("%s %r %s" % (Point(1), Point(2), [Point(3)]), "%4s" % Point(4))
row = [1, 2, 3]
print("%s %d" % (row, row.pop()))
