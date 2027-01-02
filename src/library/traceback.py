import sys as _sys

# The stack of the calls that are running is not known in a compiled program, so
# there is no print_stack, format_stack or extract_stack.

_ALL = 9223372036854775807


def _limited(limit):
    return _ALL if limit is None else limit


class FrameSummary:
    def __init__(self, filename, lineno, name, line=None):
        self.filename = filename
        self.lineno = lineno
        self.name = name
        self.line = "" if line is None else line

    def __eq__(self, other):
        if isinstance(other, FrameSummary):
            return (self.filename, self.lineno, self.name) == (other.filename, other.lineno, other.name)
        return NotImplemented

    def __iter__(self):
        return iter((self.filename, self.lineno, self.name, self.line))

    def __len__(self):
        return 4

    def __repr__(self):
        return f"<FrameSummary file {self.filename}, line {self.lineno} in {self.name}>"


class StackSummary:
    def __init__(self, frames):
        self._frames = frames

    def __iter__(self):
        return iter(self._frames)

    def __len__(self):
        return len(self._frames)

    def __getitem__(self, index):
        return self._frames[index]

    def append(self, frame):
        self._frames.append(frame)

    def __repr__(self):
        return repr(self._frames)

    def format(self):
        return format_list(self)

    def format_frame_summary(self, frame_summary):
        return _format_frame(frame_summary)


def _format_frame(frame):
    text = f'  File "{frame.filename}", line {frame.lineno}, in {frame.name}\n'
    if frame.line:
        text += f"    {frame.line.strip()}\n"
    return text


def format_list(extracted_list):
    lines = []
    last = ""
    times = 0
    for frame in extracted_list:
        text = _format_frame(frame)
        if text == last:
            times += 1
        else:
            if times > 3:
                lines.append(_repeated(times))
            last = text
            times = 1
        if times <= 3:
            lines.append(text)
    if times > 3:
        lines.append(_repeated(times))
    return lines


def _repeated(times):
    return f"  [Previous line repeated {times - 3} more time{'s' if times > 4 else ''}]\n"


def extract_tb(tb, limit=None):
    frames: list[FrameSummary] = []
    if tb is not None:
        parts = __trace_parts(tb._data)
        for at in range(0, len(parts), 4):
            frames.append(FrameSummary(parts[at + 1], int(parts[at + 2]), parts[at], parts[at + 3]))
    if limit is not None:
        if limit >= 0:
            del frames[limit:]
        else:
            del frames[:limit]
    return StackSummary(frames)


def format_tb(tb, limit=None):
    return format_list(extract_tb(tb, limit))


def _write(lines, file):
    text = "".join(lines)
    if file is None:
        _sys.stderr.write(text)
    else:
        file.write(text)


def print_tb(tb, limit=None, file=None):
    _write(format_tb(tb, limit), file)


def print_list(extracted_list, file=None):
    _write(format_list(extracted_list), file)


def _with_trace(error, tb, limit, chain):
    old = __error_trace(error)
    __error_set_trace(error, b"" if tb is None else tb._data)
    lines = __error_lines(error, chain, limit)
    __error_set_trace(error, old)
    return lines


# An exception can be given alone, or with its type and traceback as before 3.10.
def format_exception(exc, /, value=None, tb=None, limit=None, chain=True):
    if value is not None:
        return _with_trace(value, tb, _limited(limit), chain)
    if isinstance(exc, BaseException):
        return __error_lines(exc, chain, _limited(limit))
    return ["NoneType: None\n"]


def print_exception(exc, /, value=None, tb=None, limit=None, file=None, chain=True):
    _write(format_exception(exc, value, tb, limit, chain), file)


def format_exception_only(exc, /, value=None, *, show_group=False):
    if value is not None:
        return __error_text(value)
    if isinstance(exc, BaseException):
        return __error_text(exc)
    return ["NoneType: None\n"]


def format_exc(limit=None, chain=True):
    error = __error_current()
    if error is None:
        return "NoneType: None\n"
    return "".join(__error_lines(error, chain, _limited(limit)))


def print_exc(limit=None, file=None, chain=True):
    _write([format_exc(limit, chain)], file)


class TracebackException:
    def __init__(self, exc_type, exc_value, exc_traceback, *, limit=None):
        self._error = exc_value
        self._limit = _limited(limit)
        self.stack = extract_tb(exc_traceback, limit)
        self.exc_type_str = exc_value.__class__.__name__
        self._str = str(exc_value)

    @classmethod
    def from_exception(cls, exc, *, limit=None):
        return TracebackException(None, exc, exc.__traceback__, limit=limit)

    def format(self, *, chain=True):
        yield from __error_lines(self._error, chain, self._limit)

    def format_exception_only(self, *, show_group=False):
        yield from __error_text(self._error)

    def print(self, *, file=None, chain=True):
        _write(list(self.format(chain=chain)), file)

    def __str__(self):
        return self._str
