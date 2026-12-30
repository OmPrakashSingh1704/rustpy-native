def time():
    return __time_time()


def time_ns():
    return __time_time_ns()


def perf_counter():
    return __time_counter()


def perf_counter_ns():
    return __time_counter_ns()


def monotonic():
    return __time_counter()


def monotonic_ns():
    return __time_counter_ns()


def sleep(seconds, /):
    __time_sleep(seconds)
