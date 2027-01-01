def first(a, x, *, key=None):
    if key is None:
        return x < a[0]
    return x < key(a[0])
def outer(a, x, key=None):
    if key is None:
        return first(a, x)
    return first(a, key(x), key=key)
def reset(a, key=None):
    if key is not None and len(a) > 1:
        key = None
    if key is None:
        return "none"
    return key(a[0])
def choose(flag):
    return len if flag else None
def maybe(a, key=None):
    return "none" if key is None else str(key(a[0]))
print(first([5], 2), first(["abc"], 2, key=len), first(["abc"], 2, key=lambda s: 1))
print(outer(["abc"], "x", len), outer([3], 1), outer(["b"], "a", None))
print(reset(["a"], len) if True else 0, maybe(["a"], choose(True)), maybe(["a"], choose(False)), maybe(["abc"], len), maybe(["a"]))
def again(n, f=None):
    if n == 0:
        return f is None
    return again(n - 1, f)
print(again(3, len), again(3), again(2, choose(False)))
