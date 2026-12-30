from _io import TextIOWrapper

argv = __sys_argv()
platform = __sys_platform()
maxsize = 9223372036854775807
version = "3.13.0 (rustpy-native)"
version_info = (3, 13, 0)
byteorder = "little"

stdin = TextIOWrapper(0, "<stdin>", "r", "utf-8")
stdout = TextIOWrapper(1, "<stdout>", "w", "utf-8")
stderr = TextIOWrapper(2, "<stderr>", "w", "utf-8")


def exit(status=None, /):
    if status is None:
        raise SystemExit
    raise SystemExit(status)


def get_int_max_str_digits():
    return __sys_most_digits()


def set_int_max_str_digits(maxdigits):
    __sys_set_most_digits(maxdigits)


def getrecursionlimit():
    return 1000


def setrecursionlimit(limit, /):
    # The size of the stack is the limit.
    if limit < 1:
        raise ValueError("recursion limit must be greater or equal than 1")
