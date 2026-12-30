# Files, for the builtin function open(). The runtime keeps the open files; an
# object only has the number of its file. The runtime closes the file when the
# object is freed.


class TextIOWrapper:
    def __init__(self, handle, name, mode, encoding):
        self._handle = handle
        self.name = name
        self.mode = mode
        self.encoding = encoding
        self.closed = False

    def read(self, size=-1, /):
        return __file_read(self._handle, size)

    def readline(self):
        return __file_line(self._handle)

    def readlines(self):
        lines: list[str] = []
        while line := __file_line(self._handle):
            lines.append(line)
        return lines

    def write(self, text, /):
        return __file_write(self._handle, text)

    def writelines(self, lines, /):
        for line in lines:
            __file_write(self._handle, line)

    def flush(self):
        __file_flush(self._handle)

    def seek(self, offset, whence=0, /):
        return __file_seek(self._handle, offset, whence)

    def tell(self):
        return __file_tell(self._handle)

    def close(self):
        if not self.closed:
            handle = self._handle
            self.closed = True
            self._handle = -1
            __file_close(handle)

    def fileno(self):
        return self._handle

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


def open(file, mode="r", buffering=-1, encoding=None, errors=None, newline=None):
    if encoding is None:
        code = "utf-8"
    else:
        code = encoding
    if errors is None:
        policy = "strict"
    else:
        policy = errors
    if newline is None:
        ends = 0
    elif newline == "":
        ends = 1
    elif newline == "\n":
        ends = 2
    elif newline == "\r\n":
        ends = 3
    else:
        raise ValueError(f"illegal newline value: {newline!r}")
    return TextIOWrapper(__file_open(file, mode, code, policy, ends), file, mode, code)


class BinaryFile:
    def __init__(self, handle, name, mode):
        self._handle = handle
        self.name = name
        self.mode = mode
        self.closed = False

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
        return __file_seek(self._handle, offset, whence)

    def tell(self):
        return __file_tell(self._handle)

    def close(self):
        if not self.closed:
            handle = self._handle
            self.closed = True
            self._handle = -1
            __file_close(handle)

    def fileno(self):
        return self._handle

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


def _open_binary(file, mode="r", buffering=-1):
    # What is given as the encoding tells the runtime that this is intended.
    shown = mode
    if "+" in mode:
        shown = "ab+" if "a" in mode else "rb+"
    else:
        shown = mode[0] + "b" if mode[0] != "b" else mode[1] + "b"
    return BinaryFile(__file_open(file, mode, "@binary", "strict", 0), file, shown)
