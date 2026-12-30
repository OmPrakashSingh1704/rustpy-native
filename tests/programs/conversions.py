# Text to numbers and back, and builtins on numbers.
for s in ["12", "-7", "+5", "  42\n", "1_000", "0", "-0", "9223372036854775807", "-9223372036854775808", "٣٤"]:
    print(int(s))
print(int("ff", 16), int("0xFF", 16), int("0b101", 0), int("0o17", 0), int("z", 36), int("101", base=2), int("0x_f", 0))
for s in ["1.5", "-2", " 3e2 ", "1_0.5", ".5", "5.", "inf", "-Infinity", "1e-3", "1E5"]:
    print(float(s))
print(float("nan") != float("nan"))
print(sum([int(x) for x in "1 2 3".split()]))

for x in [0.5, 1.5, 2.5, -0.5, -1.5, 2.4, 2.6, 1e15 + 0.5, 0.49999999999999994]:
    print(round(x), end=" ")
print()
for x in [2.675, 1.005, 0.125, 0.375, -1.25, 1234.5678, 1e22, 5e-324, 0.0]:
    print(round(x, 2), round(x, 0), round(x, -2), round(x, 1))
print(round(15.0, -1), round(25.0, -1), round(25.1, -1), round(995.0, -1), round(5.0, -1), round(5.1, -1), round(-6.0, -1))
print(round(7), round(True), round(15, -1), round(25, -1), round(-15, -1), round(-25, -1), round(149, -2), round(5, 3), round(50, -2), round(51, -2), round(3.14159, ndigits=3))

print(divmod(17, 5), divmod(-17, 5), divmod(17, -5), divmod(7.5, 2), divmod(-7, 2.0), divmod(True, 2))
q, r = divmod(100, 7)
print(q, r)
print(pow(2, 10), pow(2.0, 0.5), pow(3, 200, 1000007), pow(3, -1, 7), pow(5, 3, -7), pow(2, 0, 1), pow(9223372036854775807, 9223372036854775807, 9223372036854775783))
print(ord("a"), ord("é"), ord("😀"), chr(97), chr(233), chr(128512), [chr(ord(c) + 1) for c in "HAL"])

print(any([]), all([]), any([0, 1]), all([0, 1]), any([0.0, 0.5]), all(["a", ""]), any([[], [1]]), all([(1,)]))
print(any([x > 3 for x in range(5)]), all((1, 2, 3)), any("abc"), any({}), all({1: 2}), any(range(1)), any(range(2)))


class Flag:
    def __init__(self, on):
        self.on = on

    def __bool__(self):
        return self.on


print(any([Flag(False), Flag(True)]), all([Flag(False), Flag(True)]), any([Flag(False), None]))

for n in reversed([1, 2, 3]):
    print(n, end=" ")
for n in reversed(range(1, 10, 3)):
    print(n, end=" ")
for n in reversed(range(0)):
    print(n, end=" ")
for n in reversed(range(9223372036854775807, -9223372036854775807, -9223372036854775807)):
    print(n, end=" ")
print()
words = ["b", "a", "c"]
print(list(reversed(words)), "".join(reversed("añb")), list(reversed((1, 2))), words, sorted(reversed(words)))
for i, (a, b) in enumerate(zip(reversed(words), reversed(range(3)))):
    print(i, a, b)
for k in reversed({"x": 1, "y": 2}):
    print(k)
for k, v in reversed({"x": [1], "y": [2]}.items()):
    print(k, v)
for w in reversed(words):
    if w == "a":
        words.remove(w)
print(words)
print(tuple(), tuple((1, "a")), tuple([1, 2]))

d = {"a": [1]}
shared = list(d.get("a", []))
shared.append(2)
print(d, shared)
