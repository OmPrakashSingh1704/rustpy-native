from datetime import _DAYS, _MONTHS, _check_time, _day_of_year, _days_in_month, _from_ordinal, _strftime, _strptime, _to_ordinal
from math import floor as _floor
from os.path import _WINDOWS


class struct_time:
    n_fields = 11
    n_sequence_fields = 9
    n_unnamed_fields = 0

    def __init__(self, iterable):
        values = list(iterable)
        if len(values) < 9:
            raise TypeError(f"time.struct_time() takes an at least 9-sequence ({len(values)}-sequence given)")
        if len(values) > 11:
            raise TypeError(f"time.struct_time() takes an at most 11-sequence ({len(values)}-sequence given)")
        (self.tm_year, self.tm_mon, self.tm_mday, self.tm_hour, self.tm_min, self.tm_sec, self.tm_wday, self.tm_yday,
         self.tm_isdst) = values[:9]
        self.tm_zone: str | None = None
        self.tm_gmtoff: int | None = None

    def _all(self):
        return (self.tm_year, self.tm_mon, self.tm_mday, self.tm_hour, self.tm_min, self.tm_sec, self.tm_wday,
                self.tm_yday, self.tm_isdst)

    def __iter__(self):
        return iter(self._all())

    def __len__(self):
        return 9

    def __getitem__(self, index):
        return tuple(list(self._all()))[index]

    def __eq__(self, other):
        if isinstance(other, struct_time):
            return self._all() == other._all()
        if isinstance(other, tuple):
            return list(self._all()) == list(other)
        return NotImplemented

    def __lt__(self, other):
        return self._all() < _fields(other)

    def __le__(self, other):
        return self._all() <= _fields(other)

    def __gt__(self, other):
        return self._all() > _fields(other)

    def __ge__(self, other):
        return self._all() >= _fields(other)

    def __hash__(self):
        return hash(self._all())

    def __repr__(self):
        return (f"time.struct_time(tm_year={self.tm_year}, tm_mon={self.tm_mon}, tm_mday={self.tm_mday}, tm_hour={self.tm_hour}, "
                f"tm_min={self.tm_min}, tm_sec={self.tm_sec}, tm_wday={self.tm_wday}, tm_yday={self.tm_yday}, "
                f"tm_isdst={self.tm_isdst})")


def _fields(t):
    if isinstance(t, struct_time):
        return t._all()
    values = list(t)
    if len(values) != 9:
        raise TypeError(f"function takes exactly 9 arguments ({len(values)} given)")
    a, b, c, d, e, f, g, h, i = values
    return a, b, c, d, e, f, g, h, i


def _from_seconds(seconds, summer, zone, offset):
    days, rest = divmod(seconds + offset, 86400)
    year, month, day = _from_ordinal(days + 719163)
    found = struct_time((year, month, day, rest // 3600, rest // 60 % 60, rest % 60, (days + 3) % 7,
                         _day_of_year(year, month, day), summer))
    found.tm_zone = zone
    found.tm_gmtoff = offset
    return found


def _whole(seconds):
    if seconds is None:
        return __time_time_ns() // 1000000000
    return _floor(seconds)


def gmtime(seconds=None, /):
    return _from_seconds(_whole(seconds), 0, "UTC", 0)


def localtime(seconds=None, /):
    at = _whole(seconds)
    summer = __time_is_summer(at)
    return _from_seconds(at, int(summer), __time_zone_name(summer), __time_zone_offset(at))


def mktime(t, /):
    year, month, day, hour, minute, second, _, _, summer = _fields(t)
    year += (month - 1) // 12
    month = (month - 1) % 12 + 1
    local = ((_to_ordinal(year, month, 1) + day - 719164) * 24 + hour) * 3600 + minute * 60 + second
    first = local - __time_zone_offset(local)
    found = local - __time_zone_offset(first)
    if summer >= 0 and bool(summer) != __time_is_summer(found):
        other = local - (-altzone if summer else -timezone)
        return float(other)
    return float(found)


def _checked(t):
    year, month, day, hour, minute, second, weekday, yearday, summer = _fields(t)
    # A 0 stands for the first one.
    month = month or 1
    day = day or 1
    if not 1 <= month <= 12:
        raise ValueError("month out of range")
    if not 1 <= day <= 31:
        raise ValueError("day of month out of range")
    if not 0 <= hour <= 23:
        raise ValueError("hour out of range")
    if not 0 <= minute <= 59:
        raise ValueError("minute out of range")
    if not 0 <= second <= 61:
        raise ValueError("seconds out of range")
    return year, month, day, hour, minute, second, weekday, yearday, summer


def strftime(format, t=None, /):
    if t is None:
        now = localtime()
        return strftime(format, now)
    year, month, day, hour, minute, second, weekday, yearday, summer = _checked(t)
    zone = tzname[1 if summer > 0 else 0]
    offset = -altzone if summer > 0 else -timezone
    # Windows only looks at whether it is summer time.
    if isinstance(t, struct_time) and not _WINDOWS:
        if t.tm_zone is not None:
            zone = t.tm_zone
        if t.tm_gmtoff is not None:
            offset = t.tm_gmtoff
    return _strftime(format, year, month, min(day, _days_in_month(year, month)), hour, minute, second, 0, offset * 1000000, zone)


def strptime(text, format="%a %b %d %H:%M:%S %Y", /):
    found = _strptime(text, format)
    return struct_time((found.year, found.month, found.day, found.hour, found.minute, found.second, found.weekday(),
                        _day_of_year(found.year, found.month, found.day), -1))


def asctime(t=None, /):
    if t is None:
        return asctime(localtime())
    year, month, day, hour, minute, second, weekday, _, _ = _checked(t)
    return f"{_DAYS[weekday % 7][:3]} {_MONTHS[month - 1][:3]} {day:2d} {hour:02d}:{minute:02d}:{second:02d} {year}"


def ctime(seconds=None, /):
    return asctime(localtime(seconds))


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


def process_time():
    return __time_process()


def process_time_ns():
    return round(__time_process() * 1000000000)


def thread_time():
    return __time_process()


def thread_time_ns():
    return round(__time_process() * 1000000000)


def sleep(seconds, /):
    __time_sleep(seconds)


def _offsets():
    year = gmtime().tm_year
    january = __time_zone_offset((_to_ordinal(year, 1, 1) - 719163) * 86400)
    july = __time_zone_offset((_to_ordinal(year, 7, 1) - 719163) * 86400)
    return min(january, july), max(january, july)


_standard, _summer = _offsets()
timezone = -_standard
altzone = -_summer if _summer != _standard else -_standard - 3600
daylight = int(_summer != _standard)
tzname = (__time_zone_name(False), __time_zone_name(True))
