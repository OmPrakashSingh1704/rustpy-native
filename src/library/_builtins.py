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


# What __getitem__ and the like get for x[start:stop:step].
class slice:
    def __init__(self, *bounds):
        self.start = None
        self.stop = None
        self.step = None
        if len(bounds) == 1:
            self.stop = bounds[0]
        else:
            self.start = bounds[0]
            self.stop = bounds[1]
            if len(bounds) > 2:
                self.step = bounds[2]

    def indices(self, length):
        step = self.step
        if step is None:
            step = 1
        if step == 0:
            raise ValueError("slice step cannot be zero")
        if length < 0:
            raise ValueError("length should not be negative")
        low, high = (0, length) if step > 0 else (-1, length - 1)
        start = self.start
        if start is None:
            start = low if step > 0 else high
        else:
            if start < 0:
                start += length
            start = min(max(start, low), high)
        stop = self.stop
        if stop is None:
            stop = high if step > 0 else low
        else:
            if stop < 0:
                stop += length
            stop = min(max(stop, low), high)
        return start, stop, step

    def __eq__(self, other):
        return (self.start, self.stop, self.step) == (other.start, other.stop, other.step)

    def __repr__(self):
        return f"slice({self.start!r}, {self.stop!r}, {self.step!r})"


# items[part], where part is a slice
def _part(items, part):
    if part.step is None:
        return items[part.start:part.stop]
    start, stop, step = part.indices(len(items))
    if step < 0 and stop < 0:
        if start < 0:
            return items[:0]
        return items[start::step]
    return items[start:stop:step]
