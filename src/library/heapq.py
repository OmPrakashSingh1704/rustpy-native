# A heap is a list where no item is larger than the two at 2 * i + 1 and 2 * i + 2. The
# items get the same places as in CPython, as programs can see them.


def _rise(heap, item, at, top):
    # Puts an item at a free place, or above it, but not above `top`.
    while at > top:
        above = (at - 1) // 2
        if not item < heap[above]:
            break
        heap[at] = heap[above]
        at = above
    heap[at] = item


def _settle(heap, item, top):
    # Puts an item at the free place `top`, or below it. The smaller items below rise
    # until the free place is at the end, where the item most often belongs.
    size = len(heap)
    at = top
    below = 2 * at + 1
    while below < size:
        if below + 1 < size and not heap[below] < heap[below + 1]:
            below += 1
        heap[at] = heap[below]
        at = below
        below = 2 * at + 1
    _rise(heap, item, at, top)


def heappush(heap, item, /):
    heap.append(item)
    _rise(heap, item, len(heap) - 1, 0)


def heappop(heap, /):
    if not heap:
        raise IndexError("index out of range")
    last = heap.pop()
    if not heap:
        return last
    first = heap[0]
    _settle(heap, last, 0)
    return first


def heapreplace(heap, item, /):
    if not heap:
        raise IndexError("index out of range")
    first = heap[0]
    _settle(heap, item, 0)
    return first


def heappushpop(heap, item, /):
    if heap and heap[0] < item:
        return heapreplace(heap, item)
    return item


def heapify(heap, /):
    for top in range(len(heap) // 2 - 1, -1, -1):
        _settle(heap, heap[top], top)


def nlargest(n, iterable, key=None):
    if key is None:
        return sorted(iterable, reverse=True)[:max(n, 0)]
    return sorted(iterable, key=key, reverse=True)[:max(n, 0)]


def nsmallest(n, iterable, key=None):
    if key is None:
        return sorted(iterable)[:max(n, 0)]
    return sorted(iterable, key=key)[:max(n, 0)]


# The next item of one of the iterables of merge().
class _Next:
    def __init__(self, value, rank, number, reverse):
        self.value = value
        self.rank = rank
        self.number = number
        self.reverse = reverse

    def __lt__(self, other):
        if self.rank < other.rank:
            return not self.reverse
        if other.rank < self.rank:
            return self.reverse
        return self.number < other.number


def merge(*iterables, key=None, reverse=False):
    sources = [iter(iterable) for iterable in iterables]
    waiting = []
    for number, source in enumerate(sources):
        for value in source:
            waiting.append(_Next(value, value if key is None else key(value), number, reverse))
            break
    heapify(waiting)
    while waiting:
        first = waiting[0]
        yield first.value
        found = False
        for value in sources[first.number]:
            first.value = value
            first.rank = value if key is None else key(value)
            found = True
            break
        if found:
            _settle(waiting, first, 0)
        else:
            heappop(waiting)
