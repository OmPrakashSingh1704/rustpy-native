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


# {**first, **second} and first | second
def _merge(first, second):
    result = {}
    result.update(first)
    result.update(second)
    return result


# f(**first, **second)
def _join_options(first, second):
    result = {}
    result.update(first)
    for key, value in second.items():
        if key in result:
            raise TypeError(f"got multiple values for keyword argument '{key}'")
        result[key] = value
    return result


# range(*values)
def _range_parts(values):
    parts = list(values)
    if len(parts) == 0:
        raise TypeError("range expected at least 1 argument, got 0")
    if len(parts) > 3:
        raise TypeError(f"range expected at most 3 arguments, got {len(parts)}")
    if len(parts) == 1:
        return 0, parts[0], 1
    return parts[0], parts[1], parts[2] if len(parts) == 3 else 1


# {**items}
def _copy_dict(items):
    result = {}
    result.update(items)
    return result


# zip(*rows), as a list
def _zip_rows(rows):
    columns = [list(row) for row in rows]
    result = []
    if columns:
        size = min([len(column) for column in columns])
        for i in range(size):
            result.append(tuple([column[i] for column in columns]))
    return result


# max(*values) and min(*values)
def _largest(values):
    items = list(values)
    _check_several(items, "max")
    return max(items)


def _smallest(values):
    items = list(values)
    _check_several(items, "min")
    return min(items)


# max(*values, key=key) and min(*values, key=key)
def _largest_by(values, key):
    items = list(values)
    _check_several(items, "max")
    return max(items, key=key)


def _smallest_by(values, key):
    items = list(values)
    _check_several(items, "min")
    return min(items, key=key)


# pow(*values)
def _pow_values(*values):
    if len(values) == 2:
        return pow(values[0], values[1])
    if len(values) == 3:
        return pow(values[0], values[1], values[2])
    if len(values) < 2:
        raise TypeError(f"pow() missing required argument '{'exp' if values else 'base'}' (pos {len(values) + 1})")
    raise TypeError(f"pow() takes at most 3 arguments ({len(values)} given)")


# divmod(*values)
def _divmod_values(*values):
    if len(values) != 2:
        raise TypeError(f"divmod expected 2 arguments, got {len(values)}")
    return divmod(values[0], values[1])


def _check_several(values, name):
    if len(values) == 0:
        raise TypeError(name + " expected at least 1 argument, got 0")
    if len(values) == 1:
        # Python would look for the largest item of the only value.
        if isinstance(values[0], int):
            raise TypeError("'int' object is not iterable")
        raise NotImplementedError(name + "(*values) with only one value is not supported")


def _slice_bounds(size, start, stop, step):
    if step == 0:
        raise ValueError("slice step cannot be zero")
    low, high = (0, size) if step > 0 else (-1, size - 1)
    if start is None:
        first = low if step > 0 else high
    else:
        first = min(max(start + size if start < 0 else start, low), high)
    if stop is None:
        last = high if step > 0 else low
    else:
        last = min(max(stop + size if stop < 0 else stop, low), high)
    return first, last


# items[start:stop:step] = values
def _set_slice(values, items, start, stop, step):
    new = list(values)
    first, last = _slice_bounds(len(items), start, stop, step)
    if step == 1:
        rest = items[max(first, last):]
        while len(items) > first:
            items.pop()
        items.extend(new)
        items.extend(rest)
        return
    places = list(range(first, last, step))
    if len(places) != len(new):
        raise ValueError(f"attempt to assign sequence of size {len(new)} to extended slice of size {len(places)}")
    for place, value in zip(places, new):
        items[place] = value


# items[start:stop:step] += values
def _extend_slice(items, start, stop, step, values):
    new = items[start:stop:step]
    new.extend(values)
    _set_slice(new, items, start, stop, step)


# items[start:stop:step] *= count
def _repeat_slice(items, start, stop, step, count):
    _set_slice(items[start:stop:step] * count, items, start, stop, step)


# del items[start:stop:step]
def _delete_slice(items, start, stop, step):
    first, last = _slice_bounds(len(items), start, stop, step)
    places = set(range(first, last, step))
    kept = [items[i] for i in range(len(items)) if i not in places]
    items.clear()
    items.extend(kept)


# a, b = values, for an iterator
def _first_ones(values, count):
    result = []
    for value in values:
        result.append(value)
        if len(result) == count:
            break
    return result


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


# print(*texts, sep=sep, end=end, file=file) for an object that is not a file
def _print(file, end, sep, texts):
    is_first = True
    for text in texts:
        if not is_first:
            file.write(sep)
        is_first = False
        file.write(text)
    file.write(end)


def _print_flush(file, end, sep, texts, flush):
    _print(file, end, sep, texts)
    if flush:
        file.flush()


def _print_end(file, end):
    file.write(end)


def _print_end_flush(file, end, flush):
    file.write(end)
    if flush:
        file.flush()


# separator.join(parts), where not all parts have to be texts
def _texts(parts):
    texts = []
    for i, part in enumerate(parts):
        if isinstance(part, str):
            texts.append(part)
        else:
            raise TypeError(f"sequence item {i}: expected str instance, {type(part).__name__} found")
    return texts
