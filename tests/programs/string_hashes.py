# Strings keep their hash once it is known; changing one in place must forget it
d = {"xx": 2, "xxx": 3, "n0": 4, "n01": 5}
s = "".join(["x"])
found = []
for i in range(4):
    found.append(s in d)
    s += "x"
print(found, s)
t = "".join(["n"])
found = []
for i in range(3):
    found.append(d.get(t))
    t += str(i)
print(found, t)
words = "the cat and the hat and the bat".split()
counts = {}
for word in words:
    counts[word] = counts.get(word, 0) + 1
print(counts, len({w for w in words}), sorted(set(words)))
key = "".join(["ab", "cd"])
table = {key: 1}
table.pop(key)
key += "e"
table[key] = 2
print(table, "abcde" in table, "abcd" in table, key in {"abcde"})
parts = []
for i in range(40):
    text = "-".join([str(i), "x" * (i % 7)])
    parts.append(hash(text) == hash("-".join([str(i), "x" * (i % 7)])))
    text += "!"
    parts.append(text in {f"{i}-{'x' * (i % 7)}!"})
print(all(parts), len(parts))
