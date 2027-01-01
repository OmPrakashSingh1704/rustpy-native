# Files, for the builtin function open(). The runtime keeps the open files; an
# object only has the number of its file. The runtime closes the file when the
# last object that has it is freed.


# The runtime raises it too.
class UnsupportedOperation(OSError, ValueError):
    pass


class TextIOWrapper:
    def __init__(self, handle, name, mode, encoding, errors="strict"):
        self._handle = handle
        self._buffer = None
        self.name = name
        self.mode = mode
        self.encoding = encoding
        self.errors = errors

    @property
    def closed(self):
        return __file_closed(self._handle)

    @property
    def buffer(self):
        # Both objects use the same file.
        found = self._buffer
        if found is None:
            found = BinaryFile(__file_share(self._handle), self.name, _binary_mode(self.mode))
            self._buffer = found
        return found

    def detach(self):
        __file_flush(self._handle)
        found = self.buffer
        self._buffer = None
        __file_leave(self._handle)
        self._handle = -1
        return found

    def read(self, size=-1, /):
        return __file_read(self._handle, size)

    def readline(self):
        return __file_line(self._handle)

    def readlines(self):
        lines: list[str] = []
        while line := __file_line(self._handle):
            lines.append(line)
        return lines

    # Loops do not call these.
    def __iter__(self):
        return self

    def __next__(self):
        line = __file_line(self._handle)
        if not line:
            raise StopIteration
        return line

    def write(self, text, /):
        return __file_write(self._handle, text)

    def writelines(self, lines, /):
        for line in lines:
            __file_write(self._handle, line)

    def flush(self):
        __file_flush(self._handle)

    def seek(self, offset, whence=0, /):
        return __file_seek(self._handle, offset, whence, False)

    def tell(self):
        return __file_tell(self._handle, False)

    def truncate(self, size=None, /):
        if size is None:
            return __file_truncate(self._handle, 0, True, False)
        return __file_truncate(self._handle, size, False, False)

    def close(self):
        __file_close(self._handle)

    def fileno(self):
        if self.closed:
            raise ValueError("I/O operation on closed file")
        return self._handle

    def seekable(self):
        if self.closed:
            raise ValueError("I/O operation on closed file")
        return self._handle > 2

    def readable(self):
        return "r" in self.mode or "+" in self.mode

    def writable(self):
        return self.mode != "r" and self.mode != "rt"

    def _print(self, text, flush):
        __file_write(self._handle, text)
        if flush:
            __file_flush(self._handle)

    def __enter__(self):
        if self.closed:
            raise ValueError("I/O operation on closed file.")
        return self

    def __exit__(self, kind, error, trace):
        self.close()

    def __repr__(self):
        return f"<_io.TextIOWrapper name={self.name!r} mode={self.mode!r} encoding={self.encoding!r}>"


# How the runtime treats the ends of lines
def _line_ends(newline):
    if newline is None:
        return 0
    if newline == "":
        return 1
    if newline == "\n":
        return 2
    if newline == "\r\n":
        return 3
    raise ValueError(f"illegal newline value: {newline!r}")


def open(file, mode="r", buffering=-1, encoding=None, errors=None, newline=None):
    name = __os_path(file)
    if encoding is None:
        code = "utf-8"
    else:
        code = encoding
    if errors is None:
        policy = "strict"
    else:
        policy = errors
    ends = _line_ends(newline)
    return TextIOWrapper(__file_open(name, mode, code, policy, ends), name, mode, code, policy)


class BinaryFile:
    def __init__(self, handle, name, mode):
        self._handle = handle
        self.name = name
        self.mode = mode

    @property
    def closed(self):
        return __file_closed(self._handle)

    def read(self, size=-1, /):
        return __file_read_data(self._handle, size)

    def readline(self):
        return __file_line_data(self._handle)

    def readlines(self):
        lines: list[bytes] = []
        while line := __file_line_data(self._handle):
            lines.append(line)
        return lines

    def __iter__(self):
        return self

    def __next__(self):
        line = __file_line_data(self._handle)
        if not line:
            raise StopIteration
        return line

    def write(self, data, /):
        return __file_write_data(self._handle, data)

    def writelines(self, lines, /):
        for line in lines:
            __file_write_data(self._handle, line)

    def flush(self):
        __file_flush(self._handle)

    def seek(self, offset, whence=0, /):
        return __file_seek(self._handle, offset, whence, True)

    def tell(self):
        return __file_tell(self._handle, True)

    def truncate(self, size=None, /):
        if size is None:
            return __file_truncate(self._handle, 0, True, True)
        return __file_truncate(self._handle, size, False, True)

    def close(self):
        __file_close(self._handle)

    def fileno(self):
        if self.closed:
            raise ValueError("I/O operation on closed file")
        return self._handle

    def seekable(self):
        if self.closed:
            raise ValueError("I/O operation on closed file")
        return self._handle > 2

    def readable(self):
        return "r" in self.mode or "+" in self.mode

    def writable(self):
        return "r" not in self.mode or "+" in self.mode

    def __enter__(self):
        if self.closed:
            raise ValueError("I/O operation on closed file.")
        return self

    def __exit__(self, kind, error, trace):
        self.close()

    def __repr__(self):
        if "+" in self.mode:
            kind = "BufferedRandom"
        elif "r" in self.mode:
            kind = "BufferedReader"
        else:
            kind = "BufferedWriter"
        return f"<_io.{kind} name={self.name!r}>"


def _binary_mode(mode):
    if "+" in mode:
        return "ab+" if "a" in mode else "rb+"
    for letter in mode:
        if letter in "rwax":
            return letter + "b"
    return mode


def _open_binary(file, mode="r", buffering=-1):
    name = __os_path(file)
    # What is given as the encoding tells the runtime that this is intended.
    return BinaryFile(__file_open(name, mode, "@binary", "strict", 0), name, _binary_mode(mode))


# What open() returns if only the running program knows whether the mode is for
# bytes. Reading gives a string or bytes.
class AnyFile:
    def __init__(self, handle, name, mode, encoding, errors):
        self._handle = handle
        self._is_binary = "b" in mode
        self.name = name
        self.mode = _binary_mode(mode) if "b" in mode else mode
        self.encoding = encoding
        self.errors = errors

    @property
    def closed(self):
        return __file_closed(self._handle)

    def read(self, size=-1, /):
        if self._is_binary:
            return __file_read_data(self._handle, size)
        return __file_read(self._handle, size)

    def readline(self):
        if self._is_binary:
            return __file_line_data(self._handle)
        return __file_line(self._handle)

    def readlines(self):
        return [line for line in self]

    def __iter__(self):
        return self

    def __next__(self):
        line = self.readline()
        if not line:
            raise StopIteration
        return line

    def write(self, data, /):
        if isinstance(data, str):
            if self._is_binary:
                raise TypeError("a bytes-like object is required, not 'str'")
            return __file_write(self._handle, data)
        if isinstance(data, bytes):
            if not self._is_binary:
                raise TypeError("write() argument must be str, not bytes")
            return __file_write_data(self._handle, data)
        if self._is_binary:
            raise TypeError(f"a bytes-like object is required, not '{type(data).__name__}'")
        raise TypeError(f"write() argument must be str, not {type(data).__name__}")

    def writelines(self, lines, /):
        for line in lines:
            self.write(line)

    def flush(self):
        __file_flush(self._handle)

    def seek(self, offset, whence=0, /):
        return __file_seek(self._handle, offset, whence, self._is_binary)

    def tell(self):
        return __file_tell(self._handle, self._is_binary)

    def truncate(self, size=None, /):
        if size is None:
            return __file_truncate(self._handle, 0, True, self._is_binary)
        return __file_truncate(self._handle, size, False, self._is_binary)

    def close(self):
        __file_close(self._handle)

    def fileno(self):
        if self.closed:
            raise ValueError("I/O operation on closed file")
        return self._handle

    def seekable(self):
        if self.closed:
            raise ValueError("I/O operation on closed file")
        return True

    def readable(self):
        return "r" in self.mode or "+" in self.mode

    def writable(self):
        return "r" not in self.mode or "+" in self.mode

    def __enter__(self):
        if self.closed:
            raise ValueError("I/O operation on closed file.")
        return self

    def __exit__(self, kind, error, trace):
        self.close()

    def __repr__(self):
        if not self._is_binary:
            return f"<_io.TextIOWrapper name={self.name!r} mode={self.mode!r} encoding={self.encoding!r}>"
        if "+" in self.mode:
            kind = "BufferedRandom"
        elif "r" in self.mode:
            kind = "BufferedReader"
        else:
            kind = "BufferedWriter"
        return f"<_io.{kind} name={self.name!r}>"


def _open_any(file, mode="r", buffering=-1, encoding=None, errors=None, newline=None):
    name = __os_path(file)
    if "b" not in mode:
        code = "utf-8" if encoding is None else encoding
        policy = "strict" if errors is None else errors
        return AnyFile(__file_open(name, mode, code, policy, _line_ends(newline)), name, mode, code, policy)
    if encoding is not None:
        raise ValueError("binary mode doesn't take an encoding argument")
    if errors is not None:
        raise ValueError("binary mode doesn't take an errors argument")
    if newline is not None:
        raise ValueError("binary mode doesn't take a newline argument")
    return AnyFile(__file_open(name, mode, "@binary", "strict", 0), name, mode, "", "")
