from collections import namedtuple


# For a given call, the compiler knows whether `initial` is empty.
def reduce(function, iterable, /, *initial):
    if len(initial) > 1:
        raise TypeError(f"reduce expected at most 3 arguments, got {len(initial) + 2}")
    if not initial:
        started = False
        for item in iterable:
            if started:
                result = function(result, item)
            else:
                result = item
                started = True
        if not started:
            raise TypeError("reduce() of empty iterable with no initial value")
        return result
    else:
        value = initial[0]
        for item in iterable:
            value = function(value, item)
        return value


def partial(func, /, *args, **keywords):
    def call(*rest, **more):
        return func(*args, *rest, **{**keywords, **more})

    return call


def update_wrapper(wrapper, wrapped):
    wrapper.__name__ = wrapped.__name__
    wrapper.__qualname__ = wrapped.__qualname__
    wrapper.__doc__ = wrapped.__doc__
    wrapper.__module__ = wrapped.__module__
    wrapper.__wrapped__ = wrapped
    return wrapper


def wraps(wrapped):
    def decorate(wrapper):
        return update_wrapper(wrapper, wrapped)

    return decorate


CacheInfo = namedtuple("CacheInfo", ["hits", "misses", "maxsize", "currsize"])


# Every place that uses it gets a class of its own, see `src/copies.rs`. The
# compiler turns `@lru_cache(...)` into calls of it.
class cache:
    def __init__(self, function, maxsize=None):
        self.__wrapped__ = function
        self._maxsize = maxsize
        # Below zero, there is no limit.
        self._limit = -1 if maxsize is None else max(maxsize, 0)
        self._memo = {}
        # For calls with names
        self._named = {}
        self._hits = 0
        self._misses = 0

    def __call__(self, *args):
        memo = self._memo
        if self._limit < 0:
            # Most results are not None, and then one search is enough.
            known = memo.get(args)
            if known is not None:
                self._hits += 1
                return known
        if args in memo:
            self._hits += 1
            result = memo[args]
            if self._limit > 0:
                # The one that was used last is at the end.
                del memo[args]
                memo[args] = result
            return result
        self._misses += 1
        result = self.__wrapped__(*args)
        if self._limit < 0:
            memo[args] = result
        elif self._limit > 0 and args not in memo:
            if len(memo) >= self._limit:
                del memo[next(iter(memo))]
            memo[args] = result
        return result

    # The compiler calls this instead if there are arguments with names.
    def _call_named(self, *args, **kwds):
        named = self._named
        key = (args, tuple(kwds.items()))
        if key in named:
            self._hits += 1
            return named[key]
        self._misses += 1
        if 0 < self._limit:
            raise NotImplementedError("natrix only supports calls with names for caches without maxsize")
        value = self.__wrapped__(*args, **kwds)
        if self._limit:
            named[key] = value
        return value

    def cache_info(self):
        return CacheInfo(self._hits, self._misses, self._maxsize, len(self._memo) + len(self._named))

    def cache_clear(self):
        self._memo.clear()
        self._named.clear()
        self._hits = 0
        self._misses = 0


def _method_cache(function, maxsize=None):
    memo = {}
    limit = -1 if maxsize is None else max(maxsize, 0)

    def call(*args):
        if args in memo:
            result = memo[args]
            if limit > 0:
                del memo[args]
                memo[args] = result
            return result
        result = function(*args)
        if limit < 0:
            memo[args] = result
        elif limit > 0 and args not in memo:
            if len(memo) >= limit:
                del memo[next(iter(memo))]
            memo[args] = result
        return result

    return call


def lru_cache():
    pass


def cmp_to_key(mycmp):
    class K:
        def __init__(self, obj):
            self.obj = obj

        def __lt__(self, other):
            return mycmp(self.obj, other.obj) < 0

    return K


def total_ordering():
    pass


def cached_property():
    pass


# The compiler writes a function instead, see `src/dispatch.rs`.
def singledispatch():
    pass


def singledispatchmethod():
    pass
