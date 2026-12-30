from functools import cache, lru_cache
import functools
@cache
def fib(n):
    return n if n < 2 else fib(n - 1) + fib(n - 2)
print(fib(50), fib.cache_info())
@lru_cache(maxsize=2)
def sq(x):
    print("sq", x)
    return x * x
print(sq(1), sq(2), sq(1), sq(3), sq(2), sq.cache_info())
sq.cache_clear()
print(sq.cache_info())
@lru_cache
def path(a: int, b: int) -> int:
    return 1 if a == 0 or b == 0 else path(a - 1, b) + path(a, b - 1)
print(path(10, 10), path.cache_info().misses)
@functools.lru_cache(None)
def text(s, n):
    return s * n
print(text("ab", 2), text("ab", 2), text.cache_info())
class A:
    def __init__(self, k): self.k = k
    @cache
    def f(self, x):
        print("f", x)
        return self.k * x
    @lru_cache(maxsize=1)
    def g(self, x):
        print("g", x)
        return x
a = A(3)
print(a.f(2), a.f(2), A(4).f(2), a.g(1), a.g(1), a.g(2), a.g(1))
def solve(grid):
    @cache
    def best(i, j):
        if i == len(grid): return 0
        return grid[i][j] + max(best(i + 1, k) for k in range(len(grid[0])) if abs(k - j) < 2)
    return max(best(0, j) for j in range(len(grid[0])))
print(solve([[1, 2, 3], [4, 5, 6], [7, 8, 1]]))
