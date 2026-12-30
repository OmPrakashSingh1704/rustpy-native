import functools
import time
from functools import wraps, partial
from dataclasses import dataclass


def timed(func):
    """Times calls."""
    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        start = time.perf_counter()
        result = func(*args, **kwargs)
        print(f"{func.__name__} took {time.perf_counter() - start >= 0}")
        return result
    return wrapper


def repeat(times):
    def decorate(func):
        @wraps(func)
        def inner(*args, **kwargs):
            wrapper = [func(*args, **kwargs) for _ in range(times)]
            return wrapper
        return inner
    return decorate


@timed
def add(a, b=2):
    """Adds."""
    return a + b


@repeat(times=3)
def greet(name, *, mark="!"):
    "Greets."
    return "hi " + name + mark


@timed
@repeat(2)
def both(x): return x


def counted(func):
    @wraps(func)
    def wrapper(*args):
        wrapper.calls += 1
        return func(*args)
    wrapper.calls = 0
    return wrapper


@counted
def square(x): return x * x


@dataclass
class Job:
    name: str
    size: int = 1

    @timed
    def run(self, times):
        "Runs."
        return self.name * times * self.size


print(add(1), add(1, b=5), add.__name__, add.__doc__, add.__qualname__, add.__module__)
print(greet("bo"), greet("al", mark="?"), greet.__name__, greet.__doc__)
print(both(4), both.__name__, both.__wrapped__(5))
print(square(2), square(3), square.calls, square.__name__, square.__wrapped__(4), square.calls)
print(Job("ab", 2).run(2), Job.run.__name__)
steps = [range, enumerate]
print([isinstance(Job("x"), kind) for kind in (Job, int)], list(map(range, [2])), len(range(0, 9, 2)))
args = (1, 9, 3)
window = range(*args)
found = []
found += window
print(window, found, 4 in window)
