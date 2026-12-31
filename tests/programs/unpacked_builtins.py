# Unpacked arguments of builtins.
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


# Builtins that take one value.
one = [[3, 1, 2]]
print(sorted(*one), sorted(*one, reverse=True), sorted(*one, key=lambda v: -v), list(reversed(*one)))
print(len(*one), sum(*one), any(*one), all(*one), abs(*[-3][:]), len(*("abc",)))
print(list(*one), tuple(*one), set(*one), frozenset(*one), list(enumerate(*one)))
none = one[:0]
print(list(*none), tuple(*none), set(*none), frozenset(*none))
print(sum(*([1, 2], 10)), sum(*[[1, 2], 10]), sum(*([1, 2], 0.5)), sum(*one, start=5))
print(sum(*([[1], [2]], [0])), sum(*([(1, 2), (3,)], ())), sum(*[(1, 2)]), sum(*[{1: 2}]))
for i, letter in enumerate(*(["a", "b"], 5)):
    print(i, letter)
print(list(enumerate(*[["a"], 7])), list(enumerate(*one, start=1)))


def sizes(*args):
    return len(*args), sum(*args)


print(sizes([3, 1]), sizes((2.5, 1)))
two = [[1], [2]]
three = [[1], [2], [3]]
attempt(lambda: sorted(*two))
attempt(lambda: len(*none))
attempt(lambda: set(*two))
attempt(lambda: sum(*none))
attempt(lambda: sum(*two))
attempt(lambda: sum(*three))
attempt(lambda: list(enumerate(*none)))
attempt(lambda: list(enumerate(*two)))
attempt(lambda: list(enumerate(*three)))


def shadowed():
    def divmod(*values):
        return len(values)
    return divmod(*xs)


print(shadowed())
