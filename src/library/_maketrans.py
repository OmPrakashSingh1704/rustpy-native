# The functions behind str.maketrans().


def _from_pairs(x, y, /):
    if len(x) != len(y):
        raise ValueError("the first two maketrans arguments must have equal length")
    return {ord(a): ord(b) for a, b in zip(x, y)}


def _from_pairs_without(x, y, z, /):
    if len(x) != len(y):
        raise ValueError("the first two maketrans arguments must have equal length")
    table = {}
    for a, b in zip(x, y):
        table[ord(a)] = ord(b)
    for c in z:
        table[ord(c)] = None
    return table


def _from_dict(x, /):
    table = {}
    for key, value in x.items():
        if len(key) != 1:
            raise ValueError("string keys in translate table must be of length 1")
        table[ord(key)] = value
    return table


def _from_mixed_keys(x, /):
    table = {}
    for key, value in x.items():
        if isinstance(key, int):
            table[key] = value
        elif not isinstance(key, str):
            raise TypeError("keys in translate table must be strings or integers")
        elif len(key) != 1:
            raise ValueError("string keys in translate table must be of length 1")
        else:
            table[ord(key)] = value
    return table
