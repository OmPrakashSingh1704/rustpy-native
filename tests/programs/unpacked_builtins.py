# Unpacked arguments of pow(), divmod(), max() and min().
pair = (17, 5)
print(divmod(*pair), pow(*pair), pow(*pair, 7), pow(2, *[10]), divmod(100, *[7]))
numbers = [2, 10]
print(pow(*numbers), divmod(*numbers), pow(*numbers, 1000), pow(*(2.0, 3)))
print(divmod(*map(int, "47 6".split())), divmod(*(x * 7 for x in (9, 2))), divmod(*(7.5, 2)))
print(pow(*[10, 30]), divmod(*[10 ** 30, 7]))
for row in [(9, 4), (20, 6)]:
    q, r = divmod(*row)
    print(q, r)

xs = [3, 1, 2]
print(max(*xs, 9), min(*xs, 0), max(0, *xs), min(5, *xs, 4), max(*xs, *[7, 8]), max(*xs, 2.5), min(*xs, 0.5))
print(max(*"hello", "z"), min("b", *{"c", "a"}), max(*range(5), 3), max(*(x * x for x in xs), 4))
words = ["pear", "fig", "banana"]
print(max(*words, key=len), min(*words, key=len), max(*words, "watermelon", key=len), min("kiwi", *words, key=lambda w: w[-1]))
print(max(*xs, key=None), min(*xs, 0, key=None), max(*xs, -9, key=abs), min(*xs, key=lambda x: -x))
# The first of several equal ones.
print(max(*["ab", "cd"], "ef", key=len), min(*["ab", "cd"], "ef", key=len))
empty = xs[:0]
print(max(*empty, 1, 2), min(1, *empty, 2, key=abs))


def attempt(f):
    try:
        print(f())
    except TypeError as error:
        print(error)


attempt(lambda: divmod(*xs))
attempt(lambda: divmod(*empty))
attempt(lambda: pow(*empty))
attempt(lambda: pow(*xs[:1]))
attempt(lambda: pow(*xs, 4))
attempt(lambda: max(*empty, 9))
attempt(lambda: max(*empty, key=abs))
attempt(lambda: min(*empty, 9, key=abs))


def shadowed():
    def divmod(*values):
        return len(values)
    return divmod(*xs)


print(shadowed())
