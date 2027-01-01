# Making and changing
a = bytearray(b"abc")
a.append(100)
a[0] = 65
a[-1] = 66
a += b"xy"
a.extend([1, 2])
a.extend(bytearray(b"!"))
print(a, len(a), a[1], a[1:3], a[::-1], bytes(a), a == b"AbcBxy\x01\x02!", a == bytearray(b"x"), list(a)[:2])
print(bytearray(), bytearray(3), bytearray([1, 2]), bytearray("hé", "utf-8"), bytearray(range(3)), bytearray(a), type(a).__name__)
a[1:3] = b"ZZZZ"
a[::4] = b"123"
print(a, a.decode()[:4], a + b"q", b"q" + a, a * 2, 2 * a, [x for x in bytearray(2)], 65 in a, b"ZZ" in a)
del a[0]
del a[1:3]
del a[::3]
a.insert(0, 7); a.reverse(); print(a, a.pop(), a.pop(0), a)
a.extend(b"Zz"); a.remove(90); print(a.copy(), a.hex(), bool(a), bool(bytearray()), isinstance(a, bytearray), isinstance(a, bytes))
for f in [lambda: a.append(256), lambda: a.append(-1), lambda: a.remove(200), lambda: bytearray().pop()]:
    try: f()
    except (ValueError, IndexError) as e: print(type(e).__name__, e)
try: a[99]
except IndexError as e: print(e)
try: a[99] = 1
except IndexError as e: print(e)
t = bytearray(b" a,b ,c ")
print(t.split(b","), t.strip(), t.find(b"b"), t.count(b","), t.replace(b",", b"--"), t.upper(), t.startswith(b" a"), bytearray(b"-").join([b"x", b"y"]), t.split())
print(bytearray(b"a") < b"b", bytearray(b"a") >= bytearray(b"b"), b"a" == bytearray(b"a"), b"a" != bytearray(b"a"), bytearray.fromhex("ff00"))
def fill(n):
    sieve = bytearray([1]) * (n + 1)
    sieve[0:2] = b"\0\0"
    for i in range(2, int(n ** 0.5) + 1):
        if sieve[i]:
            sieve[i * i::i] = bytes(len(range(i * i, n + 1, i)))
    return sum(sieve), sieve.count(1), [i for i, x in enumerate(sieve) if x][:5]
print(fill(10000))

# The methods of bytes
row = bytearray(b"ab=cd=EF")
print(row.partition(b"="), row.rpartition(b"="), row.rsplit(b"=", 1), bytearray(b"a b  c").rsplit(), row.title(), row.capitalize(), row.swapcase())
print(row.removeprefix(b"ab"), row.removesuffix(b"EF"), row.center(12, b"*"), row.ljust(10), row.rjust(10, b"."), bytearray(b"-7").zfill(5))
print(row.isascii(), row.istitle(), bytearray(b"12").isdigit(), bytearray(b"a\tb").expandtabs(4), bytearray(b"%d-%s") % (5, b"x"))

# Lists of the bytes, with numbers that can be large
letters = list(b"ab")
count = 2
count += 1
letters[0] = count
letters.append(2 ** 80)
print(letters, bytes([count, 1]), bytes([True, False]))
store = bytearray(4)
store[0], store[1] = 7, 8
store[2] += 3
store[3] |= 255
print(store, 3 in store)

# As an argument, and errors
a = bytearray(b"ab")
print(a == 5, a == "ab", a == None, a != b"ab", a == [97, 98], a in [bytearray(b"ab")])
for f in [lambda: a + 5, lambda: a.extend(5)]:
    try: f()
    except TypeError as e: print("TypeError")
a.extend(x + 1 for x in range(3)); a.extend([7]); a.extend((8, 9)); print(a)
def take(data):
    return len(data), data[0], bytes(data[:1])
print(take(b"xyz"), take(bytearray(b"xyz")), take(memory) if (memory := bytearray(2)) else 0)
b = a
b.append(1)
print(a is b, a, sum(a), max(a), sorted(a)[:2], list(enumerate(a))[:1])
text = bytearray(b"one two\nthree")
print(text.index(b"two"), text.find(bytearray(b"o"), 1), text.splitlines(), text.split(b"t", 1), text.rindex(b"e"), b"xtwo".find(bytearray(b"two")), text.find(101))
try: text.index(b"zz")
except ValueError as e: print(e)
big = bytearray(1000000)
for i in range(0, len(big), 2): big[i] = i & 255
for i in range(200000): big.append(i % 7)
print(len(big), sum(big), bytes(big).count(0))

# memoryview
data = bytearray(b"hello world")
view = memoryview(data)
part = view[6:]
part[0] = 87
part[1:3] = b"OR"
print(data, part.tobytes(), bytes(view[::-1]), len(view), view[0], view[-1], view[2:9:3].tolist(), view.readonly)
still = memoryview(b"abc")
print(still[1], still == b"abc", still[1:] == bytearray(b"bc"), list(still), 98 in still, still.hex(), still.nbytes, hash(still) == hash(b"abc"))
def attempt(f):
    try: print(f())
    except (TypeError, ValueError, IndexError) as e: print(type(e).__name__, e)
def write(): still[0] = 1
def long(): view[0:2] = b"abc"
def large(): view[0] = 256
attempt(write); attempt(long); attempt(large); attempt(lambda: still[3])
with memoryview(data) as v: print(v[0])
attempt(lambda: v[0])
print(b"-".join([b"a", bytearray(b"b"), b"c"]), b"".join([bytearray(b"x"), bytearray(b"y")]), b"%s" % view[:5], int.from_bytes(view[:2], "big"))
print(view[::-1][1:4].tobytes(), view[5:2:-1].tobytes(), view[3:3].tolist(), view[::-1][::-2].tobytes())
class Buffer(bytearray):
    def end(self): return self[-1]
b = Buffer(b"xyz"); b.append(5); print(b, b.end(), type(b) is Buffer, isinstance(b, bytearray))
print(type(data), type(view), isinstance(data, (bytes, bytearray)), isinstance(b"", bytearray))

# Slices
data = bytes(range(7))
view = memoryview(data)
array = bytearray(data); items = list(data); del items[-3:-9:1]; part = view[-3:-9:1]; print(array[-3:-9:1], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[-3:-9:1]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[6:-3:-9]; part = view[6:-3:-9]; print(array[6:-3:-9], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[6:-3:-9]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[2:9:-2]; part = view[2:9:-2]; print(array[2:9:-2], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[2:9:-2]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[-9:-9:2]; part = view[-9:-9:2]; print(array[-9:-9:2], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[-9:-9:2]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[0:-3:-1]; part = view[0:-3:-1]; print(array[0:-3:-1], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[0:-3:-1]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[6:0:-1]; part = view[6:0:-1]; print(array[6:0:-1], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[6:0:-1]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[2:-3:2]; part = view[2:-3:2]; print(array[2:-3:2], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[2:-3:2]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[6:6:]; part = view[6:6:]; print(array[6:6:], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[6:6:]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[6:-3:1]; part = view[6:-3:1]; print(array[6:-3:1], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[6:-3:1]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[:2:1]; part = view[:2:1]; print(array[:2:1], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[:2:1]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[6:0:-2]; part = view[6:0:-2]; print(array[6:0:-2], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[6:0:-2]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[::-2]; part = view[::-2]; print(array[::-2], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[::-2]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[2:-3:]; part = view[2:-3:]; print(array[2:-3:], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[2:-3:]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[-3:-3:9]; part = view[-3:-3:9]; print(array[-3:-3:9], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[-3:-3:9]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[6::2]; part = view[6::2]; print(array[6::2], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[6::2]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[-3::-9]; part = view[-3::-9]; print(array[-3::-9], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[-3::-9]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[-9:6:2]; part = view[-9:6:2]; print(array[-9:6:2], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[-9:6:2]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[9:0:-9]; part = view[9:0:-9]; print(array[9:0:-9], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[9:0:-9]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[9:6:3]; part = view[9:6:3]; print(array[9:6:3], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[9:6:3]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[2:9:9]; part = view[2:9:9]; print(array[2:9:9], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[2:9:9]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[6::1]; part = view[6::1]; print(array[6::1], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[6::1]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[2:-3:3]; part = view[2:-3:3]; print(array[2:-3:3], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[2:-3:3]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[0:2:3]; part = view[0:2:3]; print(array[0:2:3], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[0:2:3]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[6:6:-9]; part = view[6:6:-9]; print(array[6:6:-9], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[6:6:-9]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[-9:-3:-1]; part = view[-9:-3:-1]; print(array[-9:-3:-1], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[-9:-3:-1]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[-3::-2]; part = view[-3::-2]; print(array[-3::-2], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[-3::-2]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[6:6:-1]; part = view[6:6:-1]; print(array[6:6:-1], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[6:6:-1]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[9:2:-2]; part = view[9:2:-2]; print(array[9:2:-2], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[9:2:-2]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[2:6:3]; part = view[2:6:3]; print(array[2:6:3], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[2:6:3]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[0:0:-9]; part = view[0:0:-9]; print(array[0:0:-9], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[0:0:-9]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[::-9]; part = view[::-9]; print(array[::-9], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[::-9]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[9::-9]; part = view[9::-9]; print(array[9::-9], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[9::-9]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[:2:]; part = view[:2:]; print(array[:2:], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[:2:]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[-9:0:1]; part = view[-9:0:1]; print(array[-9:0:1], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[-9:0:1]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[6:-3:-2]; part = view[6:-3:-2]; print(array[6:-3:-2], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[6:-3:-2]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[:-3:-1]; part = view[:-3:-1]; print(array[:-3:-1], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[:-3:-1]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[-3:6:2]; part = view[-3:6:2]; print(array[-3:6:2], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[-3:6:2]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[:-9:-9]; part = view[:-9:-9]; print(array[:-9:-9], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[:-9:-9]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[-3:0:1]; part = view[-3:0:1]; print(array[-3:0:1], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[-3:0:1]; print(list(array) == items)
array = bytearray(data); items = list(data); del items[9:9:1]; part = view[9:9:1]; print(array[9:9:1], part.tobytes(), len(part), part[::-1].tobytes(), part[1::2].tobytes()); del array[9:9:1]; print(list(array) == items)
