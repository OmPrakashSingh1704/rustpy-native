# dict, ascii, id, object() and max with a default.


def show_dict_forms():
    print(dict(a=1, b=2), dict([("x", 1)], y=2), dict({"a": 1}, a=5), dict(**{"q": 1}, r=2), dict({"m": 1}, **{"n": 2}))
    pairs = [("a", 1), ("b", 2)]
    print(dict(pairs, c=3), dict(zip("ab", [1, 2]), z=9))
    try: dict(**{"a": 1}, **{"a": 2})
    except TypeError as e: print(e)
    print(dict(a="x", b=3), dict(a=[1], b=[2, 3]))
    args = [[("k", 1)]]
    print(dict(*args))


show_dict_forms()


def show_ascii_f():
    print(ascii("é"), ascii(["ü", 1]), f"{'é'!a}", "{!a}".format("ö"), f"{'é'!a:>10}", ascii("日本\U0001F600"), ascii(None), list(map(ascii, ["a", "ß"])))


show_ascii_f()


def show_id():
    a = [1]; b = a; c = [1]
    print(id(a) == id(b), id(a) == id(c), id(a) != id(c), isinstance(id(a), int), id(5) == id(5), id(None) == id(None), id("x") > 0)
    seen = {id(a)}
    print(id(b) in seen, id(c) in seen)
    class K: pass
    k = K(); j = k
    print(id(k) == id(j), id(k) == id(K()))


show_id()


def show_object_marker():
    NO = object()
    def f(x=NO):
        if x is NO: return "none"
        return x
    print(f(), f(1), f("a"), f(None), f(2.5), f([1]))
    def g(d, k, default=NO):
        if k in d: return d[k]
        if default is NO: raise KeyError(k)
        return default
    print(g({"a": 1}, "a"), g({"a": 1}, "b", 2), g({"a": 1}, "b", None))
    try: g({"a": 1}, "b")
    except KeyError as e: print(e)
    o = object()
    print(o == o, o == object(), o is o, o != object(), type(o).__name__, isinstance(o, object), str(o)[:18], {o: 1}[o])


show_object_marker()


def show_object_repr():
    class A: pass
    o = object()
    print(repr(o).startswith("<object object at 0x"), type(o), repr(slice(1, 2)))
    xs = [object(), object()]
    print(xs[0] == xs[1], xs.index(xs[1]), len({*xs}))


show_object_repr()


def show_max_default():
    xs = [3, 1]
    e = []
    e.extend([]) 
    print(max(xs, default=0), min([x for x in xs if x > 9], default=7), max({"a": 1}, default=""))
    print(max(["a", "bbb"], key=len, default=None), min([x for x in ["q"] if x == "z"], key=len, default="none"), max([], default=None), min([], default=0))


show_max_default()


def show_builtin_stars():
    a = [2.567, 1]
    print(round(*a), divmod(*[7, 2]), ord(*["a"]), hex(*[255]), dict(*[]), print(*[1, 2], sep="-"), max(*[1, 2], 5), isinstance(*[3, int]) if False else 0)


show_builtin_stars()


def show_set_bench():
    s = set()
    for i in range(5): s.update(range(i * 10, i * 10 + 10))
    print(len(s), {"ab", "cd"} | {"ef"} == {"ef", "cd", "ab"})


show_set_bench()


def show_set_in_set():
    print({1} in {frozenset([1])}, {2} in {frozenset([1])})


show_set_in_set()
