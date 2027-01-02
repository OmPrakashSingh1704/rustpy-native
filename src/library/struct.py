from os.path import _WINDOWS

# For a format that is known when the program is compiled, the compiler gives
# `make`, which makes a tuple with the right types, see `src/formats.rs`.
# Otherwise the items have a type that can be all of them.


class error(Exception):
    pass


# Sizes without and with the alignment of C
_PLAIN = {"x": 1, "c": 1, "b": 1, "B": 1, "?": 1, "h": 2, "H": 2, "i": 4, "I": 4, "l": 4, "L": 4, "q": 8, "Q": 8,
          "e": 2, "f": 4, "d": 8, "s": 1, "p": 1}
_NATIVE = {"x": 1, "c": 1, "b": 1, "B": 1, "?": 1, "h": 2, "H": 2, "i": 4, "I": 4, "l": 4 if _WINDOWS else 8,
           "L": 4 if _WINDOWS else 8, "q": 8, "Q": 8, "n": 8, "N": 8, "e": 2, "f": 4, "d": 8, "s": 1, "p": 1, "P": 8}


class _Layout:
    def __init__(self, format):
        if isinstance(format, str):
            text = format
        else:
            text = format.decode("latin-1")
        self.format = text
        # Where each value is, how long, and its letter
        self.places: list[int] = []
        self.sizes: list[int] = []
        self.kinds: list[str] = []
        # For numbers, what the natives get, see `src/runtime/mod.rs`
        self.codes: list[int] = []
        order = text[:1]
        self.big = order == ">" or order == "!"
        native = order not in ("<", ">", "!", "=") or order == ""
        known = _NATIVE if native else _PLAIN
        size = 0
        at = 1 if order in ("<", ">", "!", "=", "@") and order else 0
        while at < len(text):
            letter = text[at]
            at += 1
            if letter.isspace():
                continue
            count = 1
            if "0" <= letter <= "9":
                count = 0
                while "0" <= letter <= "9":
                    count = count * 10 + ord(letter) - 48
                    if at == len(text):
                        raise error("repeat count given without format specifier")
                    letter = text[at]
                    at += 1
            if letter not in known:
                raise error("bad char in struct format")
            each = known[letter]
            if native and each > 1:
                size += -size % each
            if letter == "x":
                size += count
            elif letter == "s" or letter == "p":
                self.places.append(size)
                self.sizes.append(count)
                self.kinds.append(letter)
                size += count
            else:
                for _ in range(count):
                    self.places.append(size)
                    self.sizes.append(each)
                    self.kinds.append(letter)
                    size += each
        self.size = size
        flags = (65536 if self.big else 0) + (131072 if native else 0)
        for i in range(len(self.kinds)):
            self.codes.append(ord(self.kinds[i]) + (self.sizes[i] * 256 if self.kinds[i] not in "sp" else 0) + flags)


class _Cache:
    def __init__(self):
        self.last = _Layout("")
        self.all = {"": self.last}


_cache = _Cache()


def _layout(format):
    if isinstance(format, str):
        text = format
    else:
        text = format.decode("latin-1")
    last = _cache.last
    if last.format == text:
        return last
    if text in _cache.all:
        found = _cache.all[text]
    else:
        found = _Layout(text)
        if len(_cache.all) > 100:
            _cache.all.clear()
        _cache.all[text] = found
    _cache.last = found
    return found


class _Reader:
    def __init__(self, layout, data, start):
        self._layout = layout
        self._data = data
        self._start = start

    def int(self, i):
        layout = self._layout
        return __data_get_int(self._data, self._start + layout.places[i], layout.codes[i])

    def float(self, i):
        layout = self._layout
        return __data_get_float(self._data, self._start + layout.places[i], layout.codes[i])

    def truth(self, i):
        return self._data[self._start + self._layout.places[i]] != 0

    def data(self, i):
        layout = self._layout
        return _get_data(self._data, self._start + layout.places[i], layout.kinds[i], layout.sizes[i])

    def any(self, i):
        kind = self._layout.kinds[i]
        if kind in "efd":
            return self.float(i)
        if kind == "?":
            return self.truth(i)
        if kind in "csp":
            return self.data(i)
        return self.int(i)

    def count(self):
        return len(self._layout.kinds)


def _all(reader):
    return tuple([reader.any(i) for i in range(reader.count())])


def _ints(reader):
    return tuple([reader.int(i) for i in range(reader.count())])


def _floats(reader):
    return tuple([reader.float(i) for i in range(reader.count())])


def calcsize(format, /):
    return _layout(format).size


def _field(data, letter, size):
    if letter == "p":
        if size == 0:
            return b""
        data = data[:size - 1]
        return bytes([min(len(data), 255)]) + data
    return data[:size]


def _pack(layout, values):
    if len(values) != len(layout.kinds):
        raise error(f"pack expected {len(layout.kinds)} items for packing (got {len(values)})")
    out = _blank(layout.size)
    index = 0
    for value in values:
        place = layout.places[index]
        kind = layout.kinds[index]
        if kind == "?":
            _put_truth(out, place, 0, value)
        elif kind in "efd":
            _put_float(out, place, layout.codes[index], value)
        elif kind in "csp":
            _put_data(out, place, kind, layout.sizes[index], value)
        else:
            _put_int(out, place, layout.codes[index], value)
        index += 1
    return out


def pack(format, /, *values):
    return _pack(_layout(format), values)


# For formats that are written out, the compiler puts a function in place of the call,
# which uses these too, see `src/formats.rs`. `kind` is explained in `src/runtime/mod.rs`.
def _blank(size):
    return __data_new(size)


def _put_int(out, at, kind, value):
    if isinstance(value, int):
        if not __data_put_int(out, at, kind, value):
            _refuse(kind, value)
    elif isinstance(value, (str, bytes, float)) or value is None:
        raise error("required argument is not an integer")
    else:
        number = value.__index__()
        if not __data_put_int(out, at, kind, number):
            _refuse(kind, number)


def _refuse(kind, number):
    letter = chr(kind & 255)
    bits = (kind >> 8 & 255) * 8
    if letter == "P":
        raise error("int too large to convert")
    if letter in "bhilqn":
        raise error(f"'{letter}' format requires {-(1 << (bits - 1))} <= number <= {(1 << (bits - 1)) - 1}")
    raise error(f"'{letter}' format requires 0 <= number <= {(1 << bits) - 1}")


def _put_float(out, at, kind, value):
    if isinstance(value, (int, float)):
        __data_put_float(out, at, kind, float(value))
    else:
        raise error("required argument is not a float")


def _put_truth(out, at, kind, value):
    if value:
        __data_put(out, at, b"\1")


def _put_data(out, at, letter, size, value):
    if letter == "c":
        if isinstance(value, bytes):
            if len(value) == 1:
                __data_put(out, at, value)
                return
        raise error("char format requires a bytes object of length 1")
    if isinstance(value, (str, int, float)) or value is None:
        raise error(f"argument for '{letter}' must be a bytes object")
    __data_put(out, at, _field(bytes(value), letter, size))


def _sized(buffer, size):
    data = bytes(buffer)
    if len(data) != size:
        raise error(f"unpack requires a buffer of {size} bytes")
    return data


def _get_int(data, at, kind):
    return __data_get_int(data, at, kind)


def _get_small(data, at, kind):
    return __data_get_small(data, at, kind)


def _get_float(data, at, kind):
    return __data_get_float(data, at, kind)


def _get_truth(data, at, kind):
    return data[at] != 0


def _get_data(data, at, letter, size):
    if letter == "p":
        if size == 0:
            return b""
        return data[at + 1:at + 1 + min(data[at], size - 1)]
    return data[at:at + size]


def _pack_into(layout, buffer, offset, values):
    data = _pack(layout, values)
    size = len(buffer)
    if offset < 0:
        if offset + layout.size > 0:
            raise error(f"no space to pack {layout.size} bytes at offset {offset}")
        if offset + size < 0:
            raise error(f"offset {offset} out of range for {size}-byte buffer")
        offset += size
    if size - offset < layout.size:
        raise error(f"pack_into requires a buffer of at least {offset + layout.size} bytes for packing {layout.size} "
                    f"bytes at offset {offset} (actual buffer size is {size})")
    for i in range(len(data)):
        buffer[offset + i] = data[i]


def pack_into(format, buffer, offset, /, *values):
    _pack_into(_layout(format), buffer, offset, values)


def _unpack(layout, data, make):
    if len(data) != layout.size:
        raise error(f"unpack requires a buffer of {layout.size} bytes")
    return make(_Reader(layout, data, 0))


def _unpack_from(layout, data, offset, make):
    size = len(data)
    if offset < 0:
        if offset + layout.size > 0:
            raise error(f"not enough data to unpack {layout.size} bytes at offset {offset}")
        if offset + size < 0:
            raise error(f"offset {offset} out of range for {size}-byte buffer")
        offset += size
    if size - offset < layout.size:
        raise error(f"unpack_from requires a buffer of at least {offset + layout.size} bytes for unpacking {layout.size} "
                    f"bytes at offset {offset} (actual buffer size is {size})")
    return make(_Reader(layout, data, offset))


def _each(layout, data, make):
    if layout.size == 0:
        raise error("cannot iteratively unpack with a struct of length 0")
    if len(data) % layout.size:
        raise error(f"iterative unpacking requires a buffer of a multiple of {layout.size} bytes")
    return _steps(layout, data, make)


def _steps(layout, data, make):
    for start in range(0, len(data), layout.size):
        yield make(_Reader(layout, data, start))


def unpack(format, buffer, /, make=_all):
    return _unpack(_layout(format), bytes(buffer), make)


def unpack_from(format, /, buffer, offset=0, make=_all):
    return _unpack_from(_layout(format), bytes(buffer), offset, make)


def iter_unpack(format, buffer, /, make=_all):
    return _each(_layout(format), bytes(buffer), make)


# Every place that uses it gets a class of its own, see `src/copies.rs`.
class Struct:
    def __init__(self, format, make=_all):
        self._layout = _Layout(format)
        self._make = make

    @property
    def format(self):
        return self._layout.format

    @property
    def size(self):
        return self._layout.size

    def pack(self, *values):
        return _pack(self._layout, values)

    def pack_into(self, buffer, offset, *values):
        _pack_into(self._layout, buffer, offset, values)

    def unpack(self, buffer, /):
        return _unpack(self._layout, bytes(buffer), self._make)

    def unpack_from(self, buffer, offset=0):
        return _unpack_from(self._layout, bytes(buffer), offset, self._make)

    def iter_unpack(self, buffer, /):
        return _each(self._layout, bytes(buffer), self._make)

    def __repr__(self):
        return f"_struct.Struct({self._layout.format!r})"
