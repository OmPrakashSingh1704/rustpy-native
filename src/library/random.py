# The same algorithms as in CPython, so that a seed gives the same numbers.

from math import ceil as _ceil, cos as _cos, exp as _exp, log as _log, pi as _pi, sin as _sin, sqrt as _sqrt

# What gauss() has left over: nothing or one number.
_spare: list[float] = []


def seed(a=None):
    _spare.clear()
    if a is None:
        __random_entropy()
    else:
        __random_seed(a)


def random():
    return __random_random()


def getrandbits(k, /):
    return __random_bits(k)


def randrange(start, stop=None, step=1):
    if stop is None:
        if start <= 0:
            raise ValueError("empty range for randrange()")
        return __random_below(start)
    else:
        width = stop - start
        if step == 1:
            if width <= 0:
                raise ValueError(f"empty range in randrange({start}, {stop})")
            return start + __random_below(width)
        if step > 0:
            count = (width + step - 1) // step
        elif step < 0:
            count = (width + step + 1) // step
        else:
            raise ValueError("zero step for randrange()")
        if count <= 0:
            raise ValueError(f"empty range in randrange({start}, {stop}, {step})")
        return start + step * __random_below(count)


def randint(a, b):
    return randrange(a, b + 1)


def choice(seq):
    if not len(seq):
        raise IndexError("Cannot choose from an empty sequence")
    return seq[__random_below(len(seq))]


def choices(population, weights=None, *, k=1):
    n = len(population)
    if weights is None:
        if n == 0 and k > 0:
            raise IndexError("list index out of range")
        size = n + 0.0
        return [population[int(__random_random() * size)] for _ in range(k)]
    else:
        if len(weights) != n:
            raise ValueError("The number of weights does not match the population")
        total = 0.0
        bounds: list[float] = []
        for weight in weights:
            total += weight
            bounds.append(total)
        if total <= 0.0:
            raise ValueError("Total of weights must be greater than zero")
        return [population[_place(bounds, __random_random() * total, n - 1)] for _ in range(k)]


def _place(bounds, x, high):
    # The first bound that is above x.
    low = 0
    while low < high:
        middle = (low + high) // 2
        if x < bounds[middle]:
            high = middle
        else:
            low = middle + 1
    return low


def shuffle(x):
    for i in range(len(x) - 1, 0, -1):
        j = __random_below(i + 1)
        x[i], x[j] = x[j], x[i]


def sample(population, k):
    n = len(population)
    if not 0 <= k <= n:
        raise ValueError("Sample larger than population or is negative")
    size = 21
    if k > 5:
        size += 4 ** _ceil(_log(k * 3, 4))
    if n <= size:
        pool = list(population)
        picked = pool[:0]
        for i in range(k):
            j = __random_below(n - i)
            picked.append(pool[j])
            pool[j] = pool[n - i - 1]
        return picked
    seen: dict[int, bool] = {}
    places: list[int] = []
    for i in range(k):
        j = __random_below(n)
        while j in seen:
            j = __random_below(n)
        seen[j] = True
        places.append(j)
    return [population[place] for place in places]


def uniform(a, b):
    return a + (b - a) * __random_random()


def triangular(low=0.0, high=1.0, mode=None):
    u = __random_random()
    if high == low:
        return low + 0.0
    if mode is None:
        c = 0.5
    else:
        c = (mode - low) / (high - low)
    if u > c:
        return high + (low - high) * _sqrt((1.0 - u) * (1.0 - c))
    return low + (high - low) * _sqrt(u * c)


def gauss(mu=0.0, sigma=1.0):
    if _spare:
        z = _spare.pop()
    else:
        angle = __random_random() * (2.0 * _pi)
        radius = _sqrt(-2.0 * _log(1.0 - __random_random()))
        z = _cos(angle) * radius
        _spare.append(_sin(angle) * radius)
    return mu + z * sigma


def normalvariate(mu=0.0, sigma=1.0):
    while True:
        u1 = __random_random()
        u2 = 1.0 - __random_random()
        z = 4 * _exp(-0.5) / _sqrt(2.0) * (u1 - 0.5) / u2
        if z * z / 4.0 <= -_log(u2):
            return mu + z * sigma


def expovariate(lambd=1.0):
    return -_log(1.0 - __random_random()) / lambd
