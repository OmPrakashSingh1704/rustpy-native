# Keys of sets and dicts whose types are alike but not the same.
class P:
    def __init__(self, n): self.n = n
    def __hash__(self): return self.n
    def __eq__(self, other): return isinstance(other, P) and self.n == other.n
    def __repr__(self): return f"P({self.n})"

small = {frozenset([1])}
texts = {frozenset(["x"])}
nested = {frozenset([frozenset([1.5])])}
pairs = {(1, frozenset([2]))}
words = {("a", frozenset(["b"]))}
deep = {(1, (2, frozenset([(3, "c")])))}
points = {frozenset([P(1)])}
mixed = {1, "a", frozenset([2]), (3, 4)}
numbers = {frozenset([2 ** 70])}
none = {frozenset([1, None])}
table = {(1, frozenset([1])): "one"}
other = {("x", frozenset(["y"])): 2}
longer = {(1, 2, frozenset([True]))}

def attempt(f):
    try:
        f()
    except KeyError as e:
        key = e.args[0]
        print(type(key).__name__, e.args, e, repr(e))
        return key

attempt(lambda: small.remove(frozenset([3])))
attempt(lambda: small.remove(frozenset([])))
attempt(lambda: texts.remove(frozenset(["y"])))
attempt(lambda: nested.remove(frozenset([frozenset([2.5])])))
attempt(lambda: pairs.remove((5, frozenset([6]))))
attempt(lambda: words.remove(("q", frozenset(["r"]))))
attempt(lambda: deep.remove((1, (2, frozenset([(4, "d")])))))
attempt(lambda: points.remove(frozenset([P(2)])))
attempt(lambda: mixed.remove(frozenset([7])))
attempt(lambda: mixed.remove((7, 8)))
attempt(lambda: mixed.remove("nothing"))
attempt(lambda: numbers.remove(frozenset([2 ** 71])))
attempt(lambda: numbers.remove(frozenset([5])))
attempt(lambda: none.remove(frozenset([None])))
attempt(lambda: table.pop((2, frozenset([2]))))
attempt(lambda: print(table[(3, frozenset([3]))]))
attempt(lambda: print(other[("z", frozenset(["z"]))]))
attempt(lambda: longer.remove((1, 2, frozenset([False]))))

def delete():
    del other[("w", frozenset(["w"]))]
attempt(delete)

key = attempt(lambda: small.remove(frozenset([3, 4, 5])))
print(key == frozenset([5, 4, 3]), hash(key) == hash(frozenset([3, 4, 5])))
if isinstance(key, frozenset):
    print(sorted(key, key=str), len(key))
big = frozenset(range(1000))
try:
    small.remove(big)
except KeyError as e:
    print(e.args[0] == big, len(big))
