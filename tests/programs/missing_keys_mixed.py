# The items of `ints` only get a mixed type after the function was looked at.
def missing_mixed(sets, key):
    try:
        sets.remove(key)
    except KeyError as e:
        print(type(e.args[0]).__name__, e.args[0] == key)

missing_mixed({frozenset([5])}, frozenset([6]))
ints = {frozenset([1])}
print(frozenset(["a", 2]) in ints)
missing_mixed(ints, frozenset([4]))

def in_dict(table, key):
    for remove in (False, True):
        try:
            if remove:
                del table[key]
            else:
                print(table[key])
        except KeyError as e:
            print(type(e.args[0]).__name__, e.args[0] == key)
    try:
        table.pop(key)
    except KeyError as e:
        print(type(e.args[0]).__name__, e.args[0] == key)

in_dict({(1, frozenset([5])): 1}, (1, frozenset([6])))
in_dict({(1, frozenset(["a", 2])): 1}, (1, frozenset([4, "b"])))
