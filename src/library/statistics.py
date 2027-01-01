from collections import namedtuple
from math import exp, fsum, isqrt, log


class StatisticsError(ValueError):
    pass


LinearRegression = namedtuple("LinearRegression", ["slope", "intercept"])


def _is_finite(x):
    return x - x == 0


def _exact_sum(values):
    # The sum of integers and finite floats as a fraction, without any rounding. The
    # denominators of floats are powers of two.
    top = 0
    bottom = 1
    for value in values:
        n, d = value.as_integer_ratio()
        if d > bottom:
            top *= d // bottom
            bottom = d
        top += n * (bottom // d)
    return top, bottom


def _number(top, bottom, whole):
    # Of integers, the result is an integer if it is one.
    if whole and top % bottom == 0:
        return top // bottom
    return top / bottom


def _all_whole(values):
    return not any([isinstance(value, float) for value in values])


def _root(top, bottom):
    # The square root of a fraction, rounded once. The root of an integer with at least
    # 120 bits has more than a float can hold, and its last bit says if more follows.
    if top == 0:
        return 0.0
    shift = max((121 - top.bit_length() + bottom.bit_length()) // 2, 0)
    scaled = top << 2 * shift
    root = isqrt(scaled // bottom)
    if root * root * bottom != scaled:
        root |= 1
    return root / (1 << shift)


def _squares(values, center):
    # The sum of the squares of the distances from the center, as a fraction.
    if center is None:
        n = len(values)
        top, bottom = _exact_sum(values)
        squares = 0
        for value in values:
            a, b = value.as_integer_ratio()
            a *= bottom // b
            squares += a * a
        return n * squares - top * top, n * bottom * bottom
    return _exact_sum([(value - center) * (value - center) for value in values])


def mean(data):
    values = list(data)
    if not values:
        raise StatisticsError("mean requires at least one data point")
    if not all([_is_finite(value) for value in values]):
        return sum(values) / len(values)
    top, bottom = _exact_sum(values)
    return _number(top, bottom * len(values), _all_whole(values))


def fmean(data, weights=None):
    values = list(data)
    if weights is None:
        if not values:
            raise StatisticsError("fmean requires at least one data point")
        return fsum(values) / len(values)
    else:
        factors = list(weights)
        if len(factors) != len(values):
            raise StatisticsError("data and weights must be the same length")
        total = fsum(factors)
        if total == 0:
            raise StatisticsError("sum of weights must be non-zero")
        return _products(values, factors) / total


def geometric_mean(data):
    values = [float(value) for value in data]
    if not values:
        raise StatisticsError("Must have a non-empty dataset")
    for value in values:
        if value < 0.0:
            raise StatisticsError("No negative inputs allowed", value)
    if 0.0 in values:
        return 0.0
    return exp(fsum([log(value) for value in values]) / len(values))


def harmonic_mean(data, weights=None):
    values = list(data)
    if not values:
        raise StatisticsError("harmonic_mean requires at least one data point")
    for value in values:
        if value < 0:
            raise StatisticsError("harmonic mean does not support negative values")
    if weights is None:
        if len(values) == 1:
            return values[0]
        if any([value == 0 for value in values]):
            return 0
        top, bottom = _exact_sum([1 / value for value in values])
        return len(values) * bottom / top
    else:
        factors = list(weights)
        if len(factors) != len(values):
            raise StatisticsError("Number of weights does not match data size")
        if any([value == 0 for value in values]):
            return 0
        top, bottom = _exact_sum([factor / value if factor else 0.0 for factor, value in zip(factors, values)])
        if top <= 0:
            raise StatisticsError("Weighted sum must be positive")
        a, b = _exact_sum(factors)
        return a * bottom / (b * top)


def median(data):
    values = sorted(data)
    if not values:
        raise StatisticsError("no median for empty data")
    half = len(values) // 2
    if len(values) % 2 == 1:
        return values[half]
    return (values[half - 1] + values[half]) / 2


def median_low(data):
    values = sorted(data)
    if not values:
        raise StatisticsError("no median for empty data")
    return values[(len(values) - 1) // 2]


def median_high(data):
    values = sorted(data)
    if not values:
        raise StatisticsError("no median for empty data")
    return values[len(values) // 2]


def multimode(data):
    counts = {}
    for value in data:
        counts[value] = counts.get(value, 0) + 1
    most = max(counts.values()) if counts else 0
    return [value for value, count in counts.items() if count == most]


def mode(data):
    found = multimode(data)
    if not found:
        raise StatisticsError("no mode for empty data")
    return found[0]


def quantiles(data, *, n=4, method="exclusive"):
    if n < 1:
        raise StatisticsError("n must be at least 1")
    values = sorted(data)
    size = len(values)
    if size == 0:
        raise StatisticsError("must have at least one data point")
    if size == 1:
        return values * (n - 1)
    cuts = []
    if method == "inclusive":
        for i in range(1, n):
            at, rest = divmod(i * (size - 1), n)
            cuts.append((values[at] * (n - rest) + values[at + 1] * rest) / n)
    elif method == "exclusive":
        for i in range(1, n):
            at = min(max(i * (size + 1) // n, 1), size - 1)
            rest = i * (size + 1) - at * n
            cuts.append((values[at - 1] * (n - rest) + values[at] * rest) / n)
    else:
        raise ValueError(f"Unknown method: {method!r}")
    return cuts


def variance(data, xbar=None):
    values = list(data)
    if len(values) < 2:
        raise StatisticsError("variance requires at least two data points")
    top, bottom = _squares(values, xbar)
    return _number(top, bottom * (len(values) - 1), _all_whole(values) and not isinstance(xbar, float))


def pvariance(data, mu=None):
    values = list(data)
    if not values:
        raise StatisticsError("pvariance requires at least one data point")
    top, bottom = _squares(values, mu)
    return _number(top, bottom * len(values), _all_whole(values) and not isinstance(mu, float))


def stdev(data, xbar=None):
    values = list(data)
    if len(values) < 2:
        raise StatisticsError("stdev requires at least two data points")
    top, bottom = _squares(values, xbar)
    return _root(top, bottom * (len(values) - 1))


def pstdev(data, mu=None):
    values = list(data)
    if not values:
        raise StatisticsError("pstdev requires at least one data point")
    top, bottom = _squares(values, mu)
    return _root(top, bottom * len(values))


def _products(a, b):
    # The sum of the products, rounded once.
    top = 0
    bottom = 1
    for x, y in zip(a, b):
        n, d = x.as_integer_ratio()
        m, e = y.as_integer_ratio()
        d *= e
        if d > bottom:
            top *= d // bottom
            bottom = d
        top += n * m * (bottom // d)
    return top / bottom


def _distances(values):
    center = fsum(values) / len(values)
    return [value - center for value in values]


def _ranks(values):
    # From 1 on. Equal values share the middle of their ranks.
    order = sorted(range(len(values)), key=lambda i: values[i])
    ranks = [0.0] * len(values)
    start = 0
    while start < len(order):
        end = start
        while end < len(order) and values[order[end]] == values[order[start]]:
            end += 1
        for i in order[start:end]:
            ranks[i] = (start + end + 1) / 2
        start = end
    return ranks


def covariance(x, y, /):
    a = list(x)
    b = list(y)
    if len(a) != len(b):
        raise StatisticsError("covariance requires that both inputs have same number of data points")
    if len(a) < 2:
        raise StatisticsError("covariance requires at least two data points")
    return _products(_distances(a), _distances(b)) / (len(a) - 1)


def correlation(x, y, /, *, method="linear"):
    a = [float(value) for value in x]
    b = [float(value) for value in y]
    if len(a) != len(b):
        raise StatisticsError("correlation requires that both inputs have same number of data points")
    if len(a) < 2:
        raise StatisticsError("correlation requires at least two data points")
    if method not in ("linear", "ranked"):
        raise ValueError(f"Unknown method: {method!r}")
    if method == "ranked":
        a = _ranks(a)
        b = _ranks(b)
    a = _distances(a)
    b = _distances(b)
    n, d = _products(a, a).as_integer_ratio()
    m, e = _products(b, b).as_integer_ratio()
    if n * m == 0:
        raise StatisticsError("at least one of the inputs is constant")
    return _products(a, b) / _root(n * m, d * e)


def linear_regression(x, y, /, *, proportional=False):
    a = [float(value) for value in x]
    b = [float(value) for value in y]
    if len(a) != len(b):
        raise StatisticsError("linear regression requires that both inputs have same number of data points")
    if len(a) < 2:
        raise StatisticsError("linear regression requires at least two data points")
    left = a if proportional else _distances(a)
    right = b if proportional else _distances(b)
    squares = _products(left, left)
    if squares == 0.0:
        raise StatisticsError("x is constant")
    slope = _products(left, right) / squares
    return LinearRegression(slope, 0.0 if proportional else fsum(b) / len(b) - slope * (fsum(a) / len(a)))
