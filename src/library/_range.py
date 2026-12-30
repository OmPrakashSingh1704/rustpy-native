# What range(...) is where it is not simply counted through.
class _Range:
    def __init__(self, *bounds):
        self.start = 0
        self.stop = 0
        self.step = 1
        if len(bounds) == 0:
            raise TypeError("range expected at least 1 argument, got 0")
        elif len(bounds) == 1:
            self.stop = bounds[0]
        elif len(bounds) == 2:
            self.start = bounds[0]
            self.stop = bounds[1]
        elif len(bounds) == 3:
            self.start = bounds[0]
            self.stop = bounds[1]
            self.step = bounds[2]
            if self.step == 0:
                raise ValueError("range() arg 3 must not be zero")
        else:
            raise TypeError(f"range expected at most 3 arguments, got {len(bounds)}")

    def __len__(self):
        if self.step > 0:
            return max(0, (self.stop - self.start + self.step - 1) // self.step)
        return max(0, (self.start - self.stop - self.step - 1) // -self.step)

    def __bool__(self):
        return len(self) > 0

    def __iter__(self):
        for i in range(self.start, self.stop, self.step):
            yield i

    def __reversed__(self):
        for i in reversed(range(self.start, self.stop, self.step)):
            yield i

    def __contains__(self, x):
        if isinstance(x, (int, float)):
            inside = self.start <= x < self.stop if self.step > 0 else self.stop < x <= self.start
            return inside and (x - self.start) % self.step == 0
        return False

    def __getitem__(self, i):
        if isinstance(i, slice):
            start, stop, step = i.indices(len(self))
            first, unit = self.start, self.step
            return _Range(first + start * unit, first + stop * unit, step * unit)
        size = len(self)
        if i < 0:
            i += size
        if i < 0 or i >= size:
            raise IndexError("range object index out of range")
        return self.start + i * self.step

    def __eq__(self, other):
        if not isinstance(other, _Range):
            return False
        size = len(self)
        if size != len(other):
            return False
        return size == 0 or self.start == other.start and (size == 1 or self.step == other.step)

    def __hash__(self):
        size = len(self)
        if size == 0:
            return hash((0, None, None))
        if size == 1:
            return hash((1, self.start, None))
        return hash((size, self.start, self.step))

    def __repr__(self):
        if self.step == 1:
            return f"range({self.start}, {self.stop})"
        return f"range({self.start}, {self.stop}, {self.step})"

    def index(self, x):
        if x not in self:
            raise ValueError(f"{x} is not in range")
        return (x - self.start) // self.step

    def count(self, x):
        return 1 if x in self else 0
