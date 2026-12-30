# Methods of strings that are used less often, and taking strings apart.
words = ["Straße", "ΣΑΣ", "ŉ", "ﬁne", "İI", "ı", "Ꭰꭰᏸ", "ẞ", "ΐ", "ABC def", ""]
for word in words:
    print(ascii_only := word.casefold(), len(ascii_only), word.casefold() == word.lower())
print("STRASSE".casefold() == "straße".casefold(), sorted(["b", "A", "ß", "C"], key=str.casefold))

for text in ["a\tb", "\t|", "12345678\t|", "a\n\tb\tc", "ab\r\tc", "é\tü", "no tabs", ""]:
    print(repr(text.expandtabs()), repr(text.expandtabs(4)), repr(text.expandtabs(tabsize=3)), repr(text.expandtabs(0)))
print("a\tb".expandtabs(-1), b"a\tbc\td".expandtabs(4), [s.expandtabs(2) for s in ["\t", "a\t"]])

names = ["a", "_", "a1", "1a", "", "a b", "é", "a-b", "class", "a·", "ª", "²", "a²", "e\u0301", "\u0301e", "变量", "a\u0663", "℘", "x\u200d", "_é_9"]
print([name.isidentifier() for name in names])
texts = ["", "abc", "a b", "a\n", "\t", "\x7f", "é", "\xa0", "\xad", "\u200b", "\u2028", "\u3000", "e\u0301", "\U0001f600", "\ue000", "\u0378", "\ufeff"]
print([text.isprintable() for text in texts])
print(texts)
print(list(filter(str.isidentifier, names)) == [name for name in names if name.isidentifier()])

path = "archive.tar.gz"
print(path.endswith((".gz", ".zip")), path.endswith((".bz2",)), path.startswith(("arch", "x")), path.startswith(()))
kinds = (".py", ".txt")
print([name for name in ["a.py", "b.txt", "c.rs"] if name.endswith(kinds)])
print(path.startswith("tar", 8), path.startswith("tar", 8, 10), path.endswith("tar", 0, 11), path.endswith("tar", None, -3))
print(path.startswith(("gz", "tar"), 8), path.endswith(("gz", "tar"), 0, -3), path.startswith("", 14), path.startswith("", 15))
print("éaü".startswith("a", 1), "éaü".endswith(("ü", "x"), -1), "abc".startswith("b", -2, -1))
print(b"\xffab".startswith((b"x", b"\xff")), b"ab".endswith((b"b",)), b"ab\xe9".endswith(b"\xe9", 1), b"abc".startswith(b"b", 1))
endings = (b"\xe9", b"z")
print(b"ab\xe9".endswith(endings), b"ab".endswith(endings))

table = str.maketrans("abc", "xyz")
print(table, "aabbcc d".translate(table))
print("hello world".translate(str.maketrans("lo", "01", "wd")))
print(str.maketrans("a", "b", "cd"))
print(str.maketrans({"a": "1", "b": None, "é": "ee"}), str.maketrans({97: "x", 98: 99}))
print("abécd".translate(str.maketrans({"a": "1", "b": None, "é": "ee"})))
print("abc".translate({97: "[A]", 98: 66}), "abc".translate({}), "abc".translate({ord("b"): None}))
print("abc".translate(str.maketrans({"a": 65, 98: "B"})), "aé".translate({ord("é"): "e", ord("a"): 0x1F600}))
table[ord("d")] = None
table[ord("e")] = "EE"
print(table, "abcdef".translate(table))
print("abc".translate({True: "no", 97.0: "yes"}), "abc".translate({2**70: "no", 97: "a!"}))
punctuation = str.maketrans("", "", ".,!?")
print(["Hi, there!".translate(punctuation), "a.b.c".translate(punctuation)])
for first, second in [("ab", "c"), ("", "x")]:
    try:
        print(str.maketrans(first, second))
    except ValueError as error:
        print(error)
try:
    print(str.maketrans({"ab": 1}))
except ValueError as error:
    print(error)
for wrong in [-1, 0x110000, 2**65]:
    try:
        print("abc".translate({98: wrong}))
    except ValueError as error:
        print(error)
try:
    print("abc".translate({98: 1.5}))
except TypeError as error:
    print(error)

a, b = "xy"
print(a, b)
a, b, c = "éüñ"
print(a, b, c)
first, *rest = "hello"
print(first, rest)
first, *middle, last = "hello"
print(first, middle, last)
*start, last = "é!"
print(start, last)
(a, b), c = "pq", 5
print(a, b, c)
(a, b) = "rs"
print(a, b)
for a, b in ["ab", "cd"]:
    print(a, b)
for n, (a, b) in enumerate(["ab", "cd"]):
    print(n, a, b)
for a, *b in ["abc", "d"]:
    print(a, b)
print({a: b for a, b in ["ab", "cd"]}, [b + a for a, b in "ab cd".split()], dict(["xy", "zw"]))
x = a, b = "mn"
print(x, a, b)
low, high = b"\x01\xff"
print(low + high)
first, *others = b"abc"
print(first, others)
key, *values = "abc"
values.append("d")
values.append(4)
print(key, values)


def take(text):
    try:
        a, b = text
        return a + "|" + b
    except (ValueError, TypeError) as error:
        return str(error)


def take_more(text):
    try:
        a, b, *c = text
        return (a, b, c)
    except ValueError as error:
        return (str(error), "", [])


print([take(text) for text in ["ab", "a", "", "abc", "éü"]])
print([take_more(text) for text in ["ab", "a", "", "abcd"]])
pairs = {"k": "ab"}
try:
    a, b = pairs.get("x")
except TypeError as error:
    print(error)
a, b = pairs.get("k")
print(a, b)
