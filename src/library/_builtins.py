# What the compiler replaces some uses of builtins and operators with, see
# `replace_builtin` in src/modules.rs.


# sum(items, start)
def _sum(items, start):
    if isinstance(start, str):
        raise TypeError("sum() can't sum strings [use ''.join(seq) instead]")
    if isinstance(start, bytes):
        raise TypeError("sum() can't sum bytes [use b''.join(seq) instead]")
    if isinstance(start, (int, float, complex)):
        # The sum of floats is more exact than one addition after the other.
        numbers = [start]
        given = list(items)
        for item in given:
            if isinstance(item, (int, float, complex)):
                numbers.append(item)
            else:
                return _add(given, start)
        return sum(numbers)
    return _add(items, start)


def _add(items, total):
    for item in items:
        total = total + item
    return total


# sum(lists, []), where the empty list says nothing about its type
def _join(lists):
    total = []
    for items in lists:
        total += items
    return total


# item in range(start, stop, step)
def _in_range(item, start, stop, step):
    if step == 0:
        raise ValueError("range() arg 3 must not be zero")
    if not isinstance(item, (int, float)):
        return False
    if step > 0:
        return start <= item < stop and (item - start) % step == 0
    return stop < item <= start and (start - item) % -step == 0


# base ** -n, which is a float or an integer depending on n
def _power(base, exponent):
    if isinstance(base, int) and isinstance(exponent, int):
        if exponent < 0:
            return float(base) ** exponent
    return base ** exponent
