# Iterators. All of them are generators here, so they do their work only when
# somebody asks for the next item, as in CPython.


def count(start=0, step=1):
    while True:
        yield start
        start += step


def cycle(iterable, /):
    saved = []
    for item in iterable:
        yield item
        saved.append(item)
    while saved:
        for item in saved:
            yield item


def repeat(object, times=None):
    if times is None:
        while True:
            yield object
    else:
        for _ in range(times):
            yield object


def accumulate(iterable, func=None, *, initial=None):
    if initial is None:
        first = True
        for item in iterable:
            if first:
                total = item
                first = False
            elif func is None:
                total = total + item
            else:
                total = func(total, item)
            yield total
    else:
        total = initial
        yield total
        for item in iterable:
            if func is None:
                total = total + item
            else:
                total = func(total, item)
            yield total


def chain(*iterables):
    # One loop for each, because they can have different types.
    if len(iterables) > 0:
        for item in iterables[0]:
            yield item
    if len(iterables) > 1:
        for item in iterables[1]:
            yield item
    if len(iterables) > 2:
        for item in iterables[2]:
            yield item
    if len(iterables) > 3:
        for item in iterables[3]:
            yield item
    if len(iterables) > 4:
        for item in iterables[4]:
            yield item
    if len(iterables) > 5:
        for item in iterables[5]:
            yield item
    if len(iterables) > 6:
        for iterable in iterables[6:]:
            for item in iterable:
                yield item


def _chain_from_iterable(iterable, /):
    for items in iterable:
        for item in items:
            yield item


def compress(data, selectors):
    for item, wanted in zip(data, selectors):
        if wanted:
            yield item


def dropwhile(predicate, iterable, /):
    dropping = True
    for item in iterable:
        if dropping and predicate(item):
            continue
        dropping = False
        yield item


def takewhile(predicate, iterable, /):
    for item in iterable:
        if not predicate(item):
            break
        yield item


def filterfalse(predicate, iterable, /):
    for item in iterable:
        if predicate is None:
            if not item:
                yield item
        elif not predicate(item):
            yield item


def starmap(function, iterable, /):
    for args in iterable:
        yield function(*args)


def pairwise(iterable, /):
    first = True
    for item in iterable:
        if not first:
            yield before, item
        before = item
        first = False


def islice(iterable, /, *bounds):
    if len(bounds) == 1:
        return _islice(iterable, 0, _stop(bounds[0]), 1)
    elif len(bounds) == 2:
        return _islice(iterable, _bound(bounds[0], 0), _stop(bounds[1]), 1)
    else:
        step = _bound(bounds[2], 1)
        if step == 0:
            raise ValueError("Step for islice() must be a positive integer or None.")
        return _islice(iterable, _bound(bounds[0], 0), _stop(bounds[1]), step)


def _bound(value, default):
    if value is None:
        return default
    if value < 0:
        raise ValueError("Indices for islice() must be None or an integer: 0 <= x <= sys.maxsize.")
    return value


def _stop(value):
    # -1 if there is no end.
    if value is None:
        return -1
    if value == -1:
        raise ValueError("Stop argument for islice() must be None or an integer: 0 <= x <= sys.maxsize.")
    return _bound(value, 0)


def _islice(iterable, start, stop, step):
    # Takes no more items than CPython does.
    wanted = start
    at = 0
    it = iter(iterable)
    end = max(start, stop) if stop >= 0 else -1
    while at != end:
        try:
            item = next(it)
        except StopIteration:
            return
        if at == wanted and at != stop:
            yield item
            wanted += step
        at += 1


def zip_longest(*iterables, fillvalue=None):
    # So that each place in the tuples has its own type.
    if len(iterables) == 1:
        return _zip_longest_1(iterables[0])
    elif len(iterables) == 2:
        return _zip_longest_2(iterables[0], iterables[1], fillvalue)
    elif len(iterables) == 3:
        return _zip_longest_3(iterables[0], iterables[1], iterables[2], fillvalue)
    else:
        return _zip_longest(iterables, fillvalue)


def _padded(iterable, left, fillvalue):
    # Goes on with the fill value until the others end too.
    for item in iterable:
        yield item
    left[0] -= 1
    while left[0]:
        yield fillvalue


def _zip_longest_1(a):
    for x in a:
        yield (x,)


def _zip_longest_2(a, b, fillvalue):
    left = [2]
    for x, y in zip(_padded(a, left, fillvalue), _padded(b, left, fillvalue)):
        yield x, y


def _zip_longest_3(a, b, c, fillvalue):
    left = [3]
    for x, y, z in zip(_padded(a, left, fillvalue), _padded(b, left, fillvalue), _padded(c, left, fillvalue)):
        yield x, y, z


def _zip_longest(iterables, fillvalue):
    left = [len(iterables)]
    parts = [_padded(iterable, left, fillvalue) for iterable in iterables]
    while True:
        items = []
        for part in parts:
            for item in part:
                items.append(item)
                break
            else:
                return
        yield tuple(items)


def product(*iterables, repeat=None):
    if repeat is not None:
        if repeat < 0:
            raise ValueError("repeat argument cannot be negative")
        return _product([list(iterable) for iterable in iterables] * repeat)
    elif len(iterables) == 1:
        return _product_1(list(iterables[0]))
    elif len(iterables) == 2:
        return _product_2(list(iterables[0]), list(iterables[1]))
    elif len(iterables) == 3:
        return _product_3(list(iterables[0]), list(iterables[1]), list(iterables[2]))
    else:
        return _product([list(iterable) for iterable in iterables])


def _product_1(a):
    for x in a:
        yield (x,)


def _product_2(a, b):
    for x in a:
        for y in b:
            yield x, y


def _product_3(a, b, c):
    for x in a:
        for y in b:
            for z in c:
                yield x, y, z


def _product(pools):
    for pool in pools:
        if not pool:
            return
    places = [0] * len(pools)
    items = [pool[0] for pool in pools]
    while True:
        yield tuple(items)
        i = len(pools) - 1
        while i >= 0:
            places[i] += 1
            if places[i] < len(pools[i]):
                items[i] = pools[i][places[i]]
                break
            places[i] = 0
            items[i] = pools[i][0]
            i -= 1
        else:
            return


def permutations(iterable, r=None):
    pool = list(iterable)
    if r is None:
        return _permutations(pool, len(pool))
    else:
        if r < 0:
            raise ValueError("r must be non-negative")
        return _permutations(pool, r)


def _permutations(pool, r):
    n = len(pool)
    if r > n:
        return
    indices = list(range(n))
    cycles = list(range(n, n - r, -1))
    yield tuple([pool[i] for i in indices[:r]])
    while True:
        i = r - 1
        while i >= 0:
            cycles[i] -= 1
            if cycles[i] == 0:
                indices.append(indices.pop(i))
                cycles[i] = n - i
            else:
                j = n - cycles[i]
                indices[i], indices[j] = indices[j], indices[i]
                yield tuple([pool[k] for k in indices[:r]])
                break
            i -= 1
        else:
            return


def combinations(iterable, r):
    if r < 0:
        raise ValueError("r must be non-negative")
    return _combinations(list(iterable), r)


def _combinations(pool, r):
    n = len(pool)
    if r > n:
        return
    indices = list(range(r))
    yield tuple([pool[i] for i in indices])
    while True:
        i = r - 1
        while i >= 0 and indices[i] == i + n - r:
            i -= 1
        if i < 0:
            return
        indices[i] += 1
        for j in range(i + 1, r):
            indices[j] = indices[j - 1] + 1
        yield tuple([pool[k] for k in indices])


def combinations_with_replacement(iterable, r):
    if r < 0:
        raise ValueError("r must be non-negative")
    return _combinations_with_replacement(list(iterable), r)


def _combinations_with_replacement(pool, r):
    n = len(pool)
    if not n and r:
        return
    indices = [0] * r
    yield tuple([pool[i] for i in indices])
    while True:
        i = r - 1
        while i >= 0 and indices[i] == n - 1:
            i -= 1
        if i < 0:
            return
        new = indices[i] + 1
        for j in range(i, r):
            indices[j] = new
        yield tuple([pool[k] for k in indices])


def batched(iterable, n, *, strict=False):
    if n < 1:
        raise ValueError("n must be at least one")
    return _batched(iterable, n, strict)


def _batched(iterable, n, strict):
    batch = []
    for item in iterable:
        batch.append(item)
        if len(batch) == n:
            yield tuple(batch)
            batch = []
    if batch:
        if strict:
            raise ValueError("batched(): incomplete batch")
        yield tuple(batch)


def groupby(iterable, key=None):
    it = iter(iterable)
    try:
        value = next(it)
    except StopIteration:
        return
    ended = False
    current = value if key is None else key(value)
    number = 0

    def _grouper(wanted, mine):
        nonlocal value, current, ended
        while mine == number and not ended and current == wanted:
            yield value
            if mine != number:
                return
            try:
                value = next(it)
            except StopIteration:
                ended = True
                return
            current = value if key is None else key(value)

    while not ended:
        wanted = current
        yield wanted, _grouper(wanted, number)
        # Skips what is left of the group.
        while not ended and current == wanted:
            try:
                value = next(it)
            except StopIteration:
                ended = True
                break
            current = value if key is None else key(value)
        number += 1


def tee(iterable, n=None, /):
    it = iter(iterable)
    # Empty, but with the right type.
    shared = list(_islice(it, 0, 0, 1))
    if n is None:
        places = [0, 0]
        return _tee(it, shared, places, 0), _tee(it, shared, places, 1)
    else:
        if n < 0:
            raise ValueError("n must be >= 0")
        places = [0] * n
        return tuple([_tee(it, shared, places, i) for i in range(n)])


def _tee(it, shared, places, me):
    # `shared` has the items that not every iterator has given yet, and `places`
    # says how many of them each has given.
    while True:
        if places[me] == len(shared):
            try:
                shared.append(next(it))
            except StopIteration:
                return
        item = shared[places[me]]
        places[me] += 1
        if places[me] >= 64 and 2 * min(places) >= len(shared):
            done = min(places)
            shared.reverse()
            for _ in range(done):
                shared.pop()
            shared.reverse()
            for i in range(len(places)):
                places[i] -= done
        yield item
