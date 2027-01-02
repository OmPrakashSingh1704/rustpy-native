# cached names
from functools import lru_cache, cache
@cache
def f(a, b=2): print("run", a, b); return a * b
print(f(1), f(1), f(1, b=3), f(a=1), f(a=1), f(1, b=3), f(1, 2), f.cache_info()); f.cache_clear(); print(f(a=1), f.cache_info())
@lru_cache(maxsize=None)
def fib(n): return n if n < 2 else fib(n - 1) + fib(n - 2)
print(fib(50), fib(n=5), fib.cache_info())

# partial builtins
from functools import partial
import functools
print(partial(int, base=2)("101"), list(map(partial(pow, 2), range(5))), partial(max, 5)(3), partial(sorted, reverse=True)([1, 3, 2]), partial(round, ndigits=1)(2.345), partial(isinstance, 3)(int), partial(sorted, key=len)(["aaa", "b"]))
p = partial(print, "a", sep="-"); p("b", 1); p(); functools.partial(print, end="!\n")("x", "y")
def g(a, b, c=0): return a, b, c
print(partial(g, 1)(2), partial(g, 1, c=5)(2), partial(g, 1, c=5)(2, c=6), partial(partial(g, 1), 2)())
