import itertools
import random
import sys
random.seed(3)
sys.set_int_max_str_digits(0)
for n in range(0, 5):
    for r in range(0, n + 2):
        found = list(itertools.permutations(range(n), r))
        print(n, r, len(found), found[:30], found[-3:])
print(list(itertools.permutations(["a", "é", "c"])), list(itertools.permutations([1.5, None, "x"], 2)))
kept = itertools.permutations([[1], [2], [3]])
first = next(kept)
print(first, len(list(kept)), first)
letters = ["a", "é", "€", "😀", " ", "x"]
for size in (1, 5, 31, 32, 33, 47, 48, 49, 100, 777):
    chars = [random.choice(letters) for _ in range(size)]
    text = "".join(chars)
    ok = 0
    for _ in range(300):
        i = random.randint(-size, size - 1)
        j = random.randint(-size - 2, size + 2)
        ok += text[i] == chars[i] and text[i:j] == "".join(chars[i:j]) and text[j:] == "".join(chars[j:])
    print(size, ok, text[-1] == chars[-1], text[:size] == text)
# Several texts in turns, texts that grow while they are read, and new texts in old memory
texts = ["é" * k + "ab" * 50 for k in range(1, 8)]
print([t[k] + t[60 + k] for k in range(5, 40) for t in texts])
grown = "é"
seen = []
for i in range(400):
    grown += letters[i % 6]
    seen.append(grown[i] + grown[i // 2] + grown[-1])
print("".join(seen))
for i in range(100):
    fresh = letters[i % 4] * 40 + "é" + str(i) * 10 + "zz"
    print(fresh[40], fresh[39], fresh[42], fresh[-3], end=";")
print()
print("a b\tc\n\x1cd  e\x0b\x0cf\x85g".split(), " x\x85y ".split(), "".split(), "   ".split(), "a\u2003b é".split())
print("-".join(["a", "é", ""]), "é".join(["a", "b"]), "".join([]), ",".join(["one"]), "--".join(["a", "b", "c"]))
for bits in (1, 40, 64, 65, 127, 128, 192, 193, 256, 700, 1281, 5000):
    for _ in range(2):
        x = random.getrandbits(bits)
        for by in (1, 2, 3, 7, 10, 97, 65536, 1000003, 2**31 - 1, 2**32 - 1, 2**32, 2**32 + 1, 2**63, 2**64 - 1, 10**19):
            print(x // by % 1000, x % by, -x // by % 1000, -x % by)
        print(x, -x)
# Sets keep the order of CPython, whatever the size of the numbers
for step in (1, 3, 2**59, 2**61 - 1, 2**62, 2**64 + 1):
    a = set(i * step for i in range(-5, 40))
    b = set(i * step for i in range(10, 90, 2))
    print(a & b, b & a, a | b, a - b, a ^ b, 20 * step in a, 20 * step + 1 in a, a.isdisjoint(b))
