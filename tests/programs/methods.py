"""List and string methods, and builtins on sequences."""
xs = [3, 1, 2, 1]
xs.sort()
print(xs)
xs.sort(reverse=True)
print(xs, sorted(xs), sorted(xs, reverse=True), xs)
xs.insert(0, 9)
xs.insert(-1, 8)
xs.insert(100, 7)
xs.insert(-100, 6)
print(xs, xs.index(1), xs.count(1), xs.count(5))
xs.remove(1)
xs.reverse()
print(xs)
xs.extend([4, 4])
xs.extend(range(3))
del xs[0]
del xs[-1]
ys = xs.copy()
ys.append(100)
zs = list(xs)
zs.clear()
print(xs, ys, zs, len(zs))
print(sum(xs), min(xs), max(xs), sum([0.1] * 10), sum([1e16, 1.0, -1e16]), sum([True, False, True]), sum([0][1:]))
print(min(3, 1, 2), max(1.5, 2.5), min("b", "a"), max("b" + str(1), "b" + str(2), "a"), max(range(5)), min("hello"))
words = ["pear", "Fig", "apple", "fig" + str(1), "ünder", "zoo"]
words.sort()
print(words, sorted(words, reverse=True), min(words), max(words))
print(sorted([2.5, -1.0, 1e300, 0.0]), sorted([True, False, True]), sorted("hello"), list("héé"), list(range(2, 9, 3)))
words.insert(1, "new" + str(1))
words.remove("Fig")
print(words, words.index("zoo"), "zoo" in words, words.count("new1"))
del words[0]
words.extend("ab")
print(words, list(words) == words, words.copy()[0])
nested = [[1], [2, 3]]
nested.extend([[4]])
nested.insert(0, [])
nested.remove([2, 3])
print(nested, nested.index([4]), nested.count([1]), [[1], [2]] == [[1], [2]])
nested.reverse()
del nested[0]
print(nested)

s = "Hello, Wörld!"
print(s[0], s[-1], s[7:], s[:5], s[8], s[-5:-1], s[5:2], s[100:], len(s), s[1:-1][2])
for c in "aé😀":
    print(c, len(c), end=" ")
else:
    print()
count = 0
for c in s + "ll":
    if c == "l":
        count += 1
    elif c == "ö":
        continue
print(count, c)
print(s.upper(), s.lower(), "ß".upper(), "[" + "  x y \t\n".strip() + "]", "[" + " x ".lstrip() + "]", "[" + " x ".rstrip() + "]")
print("a b  c ".split(), "a,b,,c".split(","), "".split(), "".split(","), " a ".split(" "), "aXXb".split("XX"))
print(", ".join(["a", "b" + str(1), "c"]), "-".join("abc"), "x".join([]), "".join(["é", "e"]), "+".join(["one"]))
print(s.replace("l", "L"), "aaa".replace("aa", "b"), "abc".replace("", "-"), "abc".replace("b", ""))
print(s.startswith("Hell"), s.endswith("!"), s.startswith("x"), s.find("ö"), s.find("ld"), s.find("zz"), s.count("l"), "aaaa".count("aa"), "abc".count(""))
word = "level"
backwards = ""
for i in range(len(word)):
    backwards += word[len(word) - 1 - i]
print(backwards == word, word[0] + word[1] * 3)
print("a" + "b".upper() + "c".join(["x", "y"]).upper()[1:], str([1, 2])[1:-1].split(", "))
text = "the cat the dog"
print([len(w) for w in text.split()], max(text.split()), sorted(text.split())[0])

def first_letters(names):
    out = []
    for name in names:
        out.append(name[0])
    return "".join(out)

print(first_letters(["ann", "bob"]), first_letters(sorted(["zoe", "émile", "carl"])))
shared = [5, 4]

def change():
    shared.append(1)
    return 0

shared.insert(change(), shared[0] + len(shared))
print(shared, min(shared), sorted(shared)[change()], shared)
