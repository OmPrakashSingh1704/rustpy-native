# 'in' with an iterator takes items until one is equal, as in Python
it = iter([1, 2, 3, 4, 5])
print(3 in it, list(it))
it = iter([1, 2])
print(7 in it, list(it), 1 in it)
squares = (n * n for n in range(10))
print(16 in squares, 17 not in squares, next(squares, -1))
words = map(str.upper, ["a", "b", "c"])
print("B" in words, "A" in words)


def countdown(n):
    while n > 0:
        yield n
        n -= 1


print(2 in countdown(5), 0 in countdown(3), 2.0 in countdown(3))
pairs = zip("abc", [1, 2, 3])
print(("b", 2) in pairs, list(pairs))
seen = []


def logged(xs):
    for x in xs:
        seen.append(x)
        yield x


print(3 in logged([5, 3, 1]), seen)
it = iter([1, 2, 3])
print(any(x == 2 for x in it), list(it))
