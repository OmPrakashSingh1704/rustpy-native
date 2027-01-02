from typing import NamedTuple

from _io import TextIOWrapper

argv = __sys_argv()
platform = __sys_platform()
maxsize = 9223372036854775807
version = "3.13.0 (natrix-lang)"
hexversion = 0x030d00f0
api_version = 1013
copyright = "Copyright (c) 2001 Python Software Foundation."
byteorder = "little"
maxunicode = 1114111
float_repr_style = "short"


class _VersionInfo(NamedTuple):
    major: int
    minor: int
    micro: int
    releaselevel: str
    serial: int

    def __repr__(self):
        return (f"sys.version_info(major={self.major}, minor={self.minor}, micro={self.micro}, "
                f"releaselevel={self.releaselevel!r}, serial={self.serial})")


class _FloatInfo(NamedTuple):
    max: float
    max_exp: int
    max_10_exp: int
    min: float
    min_exp: int
    min_10_exp: int
    dig: int
    mant_dig: int
    epsilon: float
    radix: int
    rounds: int

    def __repr__(self):
        return (f"sys.float_info(max={self.max}, max_exp={self.max_exp}, max_10_exp={self.max_10_exp}, min={self.min}, "
                f"min_exp={self.min_exp}, min_10_exp={self.min_10_exp}, dig={self.dig}, mant_dig={self.mant_dig}, "
                f"epsilon={self.epsilon}, radix={self.radix}, rounds={self.rounds})")


version_info = _VersionInfo(3, 13, 0, "final", 0)
float_info = _FloatInfo(1.7976931348623157e+308, 1024, 308, 2.2250738585072014e-308, -1021, -307, 15, 53,
                        2.220446049250313e-16, 2, 1)

stdin = TextIOWrapper(0, "<stdin>", "r", "utf-8")
stdout = TextIOWrapper(1, "<stdout>", "w", "utf-8")
stderr = TextIOWrapper(2, "<stderr>", "w", "utf-8")


def exit(status=None, /):
    if status is None:
        raise SystemExit
    raise SystemExit(status)


def exception():
    return __error_current()


def exc_info():
    error = __error_current()
    if error is None:
        return None, None, None
    return type(error), error, error.__traceback__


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


def getdefaultencoding():
    return "utf-8"


def getfilesystemencoding():
    return "utf-8"


def getfilesystemencodeerrors():
    return "surrogatepass" if platform == "win32" else "surrogateescape"


def intern(string, /):
    return string


def is_finalizing():
    return False
