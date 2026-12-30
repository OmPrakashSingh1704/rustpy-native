"""Strings that move between variables, calls and temporaries."""
shared = "start"
log = ""

def echo(s):
    return s

def twice(s):
    s = s + s
    return s

def pick(a, b, first):
    if first:
        return a
    return b

def replace_shared(s):
    global shared
    shared = "new " + s
    return "!"

def note(s):
    global log
    log += s
    log = log + "," + str(len(log))

def early(n):
    text = "n" * n
    for i in range(10):
        text += str(i)
        if i == n:
            return text
    return "end" + text

def maybe(n):
    if n > 5:
        late = "late" + str(n)
        print(late)
    return n

def chain(n):
    return "" if n == 0 else str(n) + chain(n - 1)

def ignore(s, unused):
    s = "other"

a = "x" + str(1)
b = a
a += "y"
print(a, b)
a = a
print(a)
b += b
b = b + a + b
b = b + a + "z" + str(3)
print(a, b, twice(b), echo(echo(b)))
print(shared + replace_shared(shared), shared)
shared = shared + replace_shared("again" + a)
print(shared)
shared += shared
print(shared)
note("one")
note("two" * 2)
print(log)
print(early(3), early(0), early(20), maybe(1), maybe(9), chain(12))
print(pick(a, "lit", True), pick("l" + a, a + "r", False))
ignore(a + "1", a)
echo("dropped" + a)
"also dropped" + a
print(a and b, a or b, "" and a, "" or a + "?", (a + "1") and (b + "2"), ("" + "") or "e" + a)
print(a if len(a) > 1 else b, "p" + (a if a == "q" else b + "s"))
print(str(1) < str(2) < str(3), str(3) < str(2) < str(1), a + "a" < a + "b" == a + "b" != a)
print(str(a), str(a + "t"), len(a + "u"), bool(a + "v"), not a + "w", ("ab" + a) * 2, 2 * str(7), "" * 5)
print(a, b, sep=a + "|", end=b + "\n")
if a + "x":
    print("true")
while a + "x" == "":
    pass
grow = ""
for i in range(3000):
    grow += "é" + str(i % 10)
    keep = grow
    if i % 1000 == 0:
        print(len(keep))
print(len(grow), len(keep), grow == keep)
