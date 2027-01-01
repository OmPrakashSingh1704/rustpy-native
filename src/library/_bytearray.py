# The class bytearray. `src/modules.rs` turns `bytearray(...)` into `bytearray(bytes(...))`.


def _byte(value):
    if not 0 <= value <= 255:
        raise ValueError("byte must be in range(0, 256)")
    return value


def _refuse(message):
    raise TypeError(message)


def _joined(data, message="can't concat int to bytearray"):
    # Not for bytes(5), which makes five zeros.
    if isinstance(data, int):
        _refuse(message)
        return [0]
    return list(bytes(data))


def _array(items):
    result = bytearray(b"")
    result._items = items
    return result


def _arrays(parts):
    return [bytearray(part) for part in parts]


class bytearray:
    def __init__(self, data, /):
        self._items = list(data)

    @classmethod
    def fromhex(cls, text, /):
        return bytearray(bytes.fromhex(text))

    def __bytes__(self):
        return bytes(self._items)

    def __len__(self):
        return len(self._items)

    def __iter__(self):
        # Sees changes during the loop, as in CPython.
        return iter(self._items)

    def __reversed__(self):
        return reversed(self._items)

    def __repr__(self):
        return f"{type(self).__name__}({bytes(self._items)!r})"

    def __getitem__(self, index, /):
        if isinstance(index, slice):
            start, stop, step = index.indices(len(self._items))
            if step == 1:
                return _array(self._items[start:stop])
            return _array([self._items[i] for i in range(start, stop, step)])
        if not -len(self._items) <= index < len(self._items):
            raise IndexError("bytearray index out of range")
        return self._items[index]

    def __setitem__(self, index, value, /):
        if isinstance(index, slice):
            items = _joined(value)
            start, stop, step = index.indices(len(self._items))
            if step == 1:
                self._items[start:max(start, stop)] = items
                return
            places = range(start, stop, step)
            if len(items) == 0:
                self._delete(places)
                return
            if len(places) != len(items):
                raise ValueError(f"attempt to assign bytes of size {len(items)} to extended slice of size {len(places)}")
            for k, i in enumerate(places):
                self._items[i] = items[k]
        else:
            if not -len(self._items) <= index < len(self._items):
                raise IndexError("bytearray index out of range")
            self._items[index] = _byte(value)

    def _delete(self, places):
        gone = set(places)
        self._items[:] = [x for i, x in enumerate(self._items) if i not in gone]

    def __delitem__(self, index, /):
        if isinstance(index, slice):
            start, stop, step = index.indices(len(self._items))
            if step == 1:
                self._items[start:max(start, stop)] = []
            else:
                self._delete(range(start, stop, step))
        else:
            if not -len(self._items) <= index < len(self._items):
                raise IndexError("bytearray index out of range")
            del self._items[index]

    def append(self, item, /):
        self._items.append(_byte(item))

    def insert(self, index, item, /):
        self._items.insert(index, _byte(item))

    def extend(self, items, /):
        self._items.extend(_joined(items, "can't extend bytearray with int"))

    def pop(self, index=-1, /):
        if len(self._items) == 0:
            raise IndexError("pop from empty bytearray")
        if not -len(self._items) <= index < len(self._items):
            raise IndexError("pop index out of range")
        return self._items.pop(index)

    def remove(self, value, /):
        if _byte(value) not in self._items:
            raise ValueError("value not found in bytearray")
        self._items.remove(value)

    def clear(self):
        self._items.clear()

    def reverse(self):
        self._items.reverse()

    def copy(self):
        return _array(self._items[:])

    def __iadd__(self, other, /):
        self._items.extend(_joined(other))
        return self

    def __add__(self, other, /):
        return _array(self._items + _joined(other))

    def __radd__(self, other, /):
        return bytes(other) + bytes(self._items)

    def __mul__(self, count, /):
        return _array(self._items * count)

    def __rmul__(self, count, /):
        return _array(self._items * count)

    def __imul__(self, count, /):
        self._items *= count
        return self

    def __eq__(self, other, /):
        if not isinstance(other, (bytes, bytearray)):
            return NotImplemented
        return bytes(self._items) == bytes(other)

    def __lt__(self, other, /):
        return bytes(self._items) < bytes(other)

    def __le__(self, other, /):
        return bytes(self._items) <= bytes(other)

    def __gt__(self, other, /):
        return bytes(self._items) > bytes(other)

    def __ge__(self, other, /):
        return bytes(self._items) >= bytes(other)

    def __mod__(self, values, /):
        return bytearray(bytes(self._items) % values)

    def __contains__(self, item, /):
        return item in bytes(self._items)

    def decode(self, encoding="utf-8", errors="strict"):
        return bytes(self._items).decode(encoding, errors)

    def hex(self):
        return bytes(self._items).hex()

    def find(self, part, start=0, end=9223372036854775807, /):
        return bytes(self._items).find(part, start, end)

    def rfind(self, part, start=0, end=9223372036854775807, /):
        return bytes(self._items).rfind(part, start, end)

    def index(self, part, start=0, end=9223372036854775807, /):
        found = bytes(self._items).find(part, start, end)
        if found < 0:
            raise ValueError("subsection not found")
        return found

    def rindex(self, part, start=0, end=9223372036854775807, /):
        found = bytes(self._items).rfind(part, start, end)
        if found < 0:
            raise ValueError("subsection not found")
        return found

    def count(self, part, start=0, end=9223372036854775807, /):
        return bytes(self._items).count(part, start, end)

    def startswith(self, part, start=0, end=9223372036854775807, /):
        return bytes(self._items).startswith(part, start, end)

    def endswith(self, part, start=0, end=9223372036854775807, /):
        return bytes(self._items).endswith(part, start, end)

    def replace(self, old, new, count=-1, /):
        return bytearray(bytes(self._items).replace(old, new, count))

    def split(self, sep=None, maxsplit=-1):
        if sep is None:
            return _arrays(bytes(self._items).split(None, maxsplit))
        return _arrays(bytes(self._items).split(sep, maxsplit))

    def splitlines(self, keepends=False):
        return _arrays(bytes(self._items).splitlines(keepends))

    def strip(self, chars=None, /):
        if chars is None:
            return bytearray(bytes(self._items).strip())
        return bytearray(bytes(self._items).strip(chars))

    def lstrip(self, chars=None, /):
        if chars is None:
            return bytearray(bytes(self._items).lstrip())
        return bytearray(bytes(self._items).lstrip(chars))

    def rstrip(self, chars=None, /):
        if chars is None:
            return bytearray(bytes(self._items).rstrip())
        return bytearray(bytes(self._items).rstrip(chars))

    def join(self, parts, /):
        return bytearray(bytes(self._items).join([bytes(part) for part in parts]))

    def upper(self):
        return bytearray(bytes(self._items).upper())

    def lower(self):
        return bytearray(bytes(self._items).lower())

    def isdigit(self):
        return bytes(self._items).isdigit()

    def isalpha(self):
        return bytes(self._items).isalpha()

    def isspace(self):
        return bytes(self._items).isspace()

    def title(self):
        return bytearray(bytes(self._items).title())

    def capitalize(self):
        return bytearray(bytes(self._items).capitalize())

    def swapcase(self):
        return bytearray(bytes(self._items).swapcase())

    def istitle(self):
        return bytes(self._items).istitle()

    def isascii(self):
        return bytes(self._items).isascii()

    def isalnum(self):
        return bytes(self._items).isalnum()

    def isupper(self):
        return bytes(self._items).isupper()

    def islower(self):
        return bytes(self._items).islower()

    def removeprefix(self, part, /):
        return bytearray(bytes(self._items).removeprefix(part))

    def removesuffix(self, part, /):
        return bytearray(bytes(self._items).removesuffix(part))

    def center(self, width, fill=b" ", /):
        return bytearray(bytes(self._items).center(width, fill))

    def ljust(self, width, fill=b" ", /):
        return bytearray(bytes(self._items).ljust(width, fill))

    def rjust(self, width, fill=b" ", /):
        return bytearray(bytes(self._items).rjust(width, fill))

    def zfill(self, width, /):
        return bytearray(bytes(self._items).zfill(width))

    def expandtabs(self, tabsize=8):
        return bytearray(bytes(self._items).expandtabs(tabsize))

    def partition(self, sep, /):
        before, middle, after = bytes(self._items).partition(sep)
        return bytearray(before), bytearray(middle), bytearray(after)

    def rpartition(self, sep, /):
        before, middle, after = bytes(self._items).rpartition(sep)
        return bytearray(before), bytearray(middle), bytearray(after)

    def rsplit(self, sep=None, maxsplit=-1):
        if sep is None:
            return _arrays(bytes(self._items).rsplit(None, maxsplit))
        return _arrays(bytes(self._items).rsplit(sep, maxsplit))


class memoryview:
    # A part of the items of a bytearray, or of a copy of bytes.
    def __init__(self, data, /):
        if isinstance(data, memoryview):
            self._items = data._items
            self._start = data._start
            self._step = data._step
            self._count = data._count
            self.readonly = data.readonly
        elif isinstance(data, bytearray):
            self._items = data._items
            self._start = 0
            self._step = 1
            self._count = len(data)
            self.readonly = False
        elif isinstance(data, bytes):
            self._items = list(data)
            self._start = 0
            self._step = 1
            self._count = len(data)
            self.readonly = True
        else:
            raise TypeError(f"memoryview: a bytes-like object is required, not '{type(data).__name__}'")
        self._released = False

    def _check(self):
        if self._released:
            raise ValueError("operation forbidden on released memoryview object")

    def _place(self, index):
        if not -self._count <= index < self._count:
            raise IndexError("index out of bounds on dimension 1")
        if index < 0:
            index += self._count
        return self._start + index * self._step

    @property
    def nbytes(self):
        self._check()
        return self._count

    @property
    def itemsize(self):
        self._check()
        return 1

    @property
    def ndim(self):
        self._check()
        return 1

    @property
    def format(self):
        self._check()
        return "B"

    @property
    def contiguous(self):
        self._check()
        return self._step == 1 or self._count < 2

    def __len__(self):
        self._check()
        return self._count

    def tolist(self):
        self._check()
        if self._step == 1:
            return self._items[self._start:self._start + self._count]
        return [self._items[self._start + i * self._step] for i in range(self._count)]

    def tobytes(self):
        return bytes(self.tolist())

    def __bytes__(self):
        return bytes(self.tolist())

    def __iter__(self):
        return iter(self.tolist())

    def __reversed__(self):
        return reversed(self.tolist())

    def __contains__(self, value, /):
        return value in self.tolist()

    def hex(self):
        return self.tobytes().hex()

    def toreadonly(self):
        self._check()
        result = memoryview(self)
        result.readonly = True
        return result

    def release(self):
        self._released = True

    def __enter__(self):
        self._check()
        return self

    def __exit__(self, kind, error, trace, /):
        self.release()

    def __getitem__(self, index, /):
        self._check()
        if isinstance(index, slice):
            result = memoryview(self)
            start, stop, step = index.indices(self._count)
            result._start = self._start + start * self._step
            result._step = self._step * step
            result._count = max(0, (stop - start + step - (1 if step > 0 else -1)) // step)
            return result
        return self._items[self._place(index)]

    def __setitem__(self, index, value, /):
        self._check()
        if self.readonly:
            raise TypeError("cannot modify read-only memory")
        if isinstance(index, slice):
            items = _joined(value, "a bytes-like object is required, not 'int'")
            part = self[index]
            if len(items) != part._count:
                raise ValueError("memoryview assignment: lvalue and rvalue have different structures")
            for k in range(part._count):
                self._items[part._start + k * part._step] = items[k]
        else:
            place = self._place(index)
            if not 0 <= value <= 255:
                raise ValueError("memoryview: invalid value for format 'B'")
            self._items[place] = value

    def __eq__(self, other, /):
        if not isinstance(other, (bytes, bytearray, memoryview)):
            return NotImplemented
        return self.tobytes() == bytes(other)

    def __hash__(self):
        if not self.readonly:
            raise ValueError("cannot hash writable memoryview object")
        return hash(self.tobytes())
