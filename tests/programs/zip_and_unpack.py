# Unpacked arguments, and loops over tuples of different lengths.


def show_zip_lazy():
    rows = [[1, 2], [3, 4]]
    z = zip(*rows)
    print(list(z), list(z))
    print(type(zip(*rows)).__name__, str(zip(*rows))[:15])
    for i, (a, b) in enumerate(zip(*rows)): print(i, a, b)
    def gen():
        yield iter([1, 2, 3]); yield iter([4, 5])
    print(list(zip(*gen())))
    print([sum(c) for c in zip(*rows)], list(map(max, *[[1, 5], [3, 2]])), list(map(lambda *a: sum(a), *rows)), max(map(len, zip(*rows))))
    m = [(1, "a"), (2, "b")]
    nums, letters = zip(*m)
    print(nums, letters, dict(zip(*[["a", "b"], [1, 2]])))
    print(list(zip(*[])), list(zip()))


show_zip_lazy()


def show_map_stars():
    print(list(map(lambda a, b: a + b, *[[1, 2], [3, 4]])), [max(c) for c in zip(*[[1, 9], [3, 2]])], list(zip([0, 0], *[[1, 2], [3, 4]])))
    g = [[1, 2, 3], [4, 5, 6]]
    print([list(r) for r in zip(*g[::-1])], list(map(list, zip(*g))), [*zip(*g)])
    words = ["flower", "flow", "flight"]
    p = ""
    for c in zip(*words):
        if len(set(c)) > 1: break
        p += c[0]
    print(p)
    a, b = zip(*[(1, "x"), (2, "y")])
    print(a, b, dict(zip(*g)))


show_map_stars()


def show_star_displays():
    a = [1, 2]; t = (3, 4); s = {5}
    print([0, *a], (*a, *t), {*a, *s}, [*a, *"xy"], [*range(3), *t], (0, *a), [*{"k": 1}], *a)
    def f(): return *a, 9
    print(f(), [*a, [*t]], [*(x * 2 for x in a)])
    x = *a, 1
    print(x)


show_star_displays()


def show_loop_lengths():
    for a, *b in [(1, 2), (1, 2, 3)]: print(a, b)
    for d, e, *c in [(1, "x"), (2, "y", 3.5), [4, 5]]: print(d, e, c)
    print([(a, b) for a, *b in [(1,), (2, 3), (4, 5, 6)]], {k: v for k, *v in [("a", 1), ("b", 2, 3)]})
    try:
        for a, b in [(1, 2), (1, 2, 3)]: print(a, b)
    except ValueError as e: print(e)
    try:
        for a, b in [(1, 2), 3]: print(a, b)
    except TypeError as e: print(e)
    for i, (a, *b) in enumerate([(1, 2), (1, 2, 3)]): print(i, a, b)


show_loop_lengths()


def show_loop_in_function():
    def f(rows):
        out = []
        for name, *rest in rows: out.append((name, len(rest), sum(rest)))
        return out
    print(f([("a", 1, 2), ("b",), ("c", 3)]))
    d = {"x": (1, 2), "y": (1, 2, 3)}
    for k, (a, *r) in d.items(): print(k, a, r)


show_loop_in_function()


def show_map_of_builtins():
    class Grid:
        def __init__(self): self.rows = [[1.5, 2.5], [0.5, 9.5]]
    rows = [[3, 9, 2], [4, 1, 8]]
    print(list(map(max, *rows)), [*map(max, *rows)], [*map(max, *Grid().rows)])
    for a in map(min, *rows): print(a)
    for _ in map(print, *rows): pass
    print([list(z) for z in map(zip, *[[[1, 2], [3, 4]], [[5, 6], [7, 8]]])])
    pairs = [["ab", "cd"], ["ef", "gh"]]
    print([list(z) for z in map(zip, *pairs)], list(map(divmod, *rows)))
    print(list(map(len, *pairs[:1])), list(map(max, *[iter([1, 2]), iter([5, 0])])))
    try: print(list(map(len, *pairs)))
    except TypeError as e: print(e)


show_map_of_builtins()
