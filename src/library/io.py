from _io import TextIOWrapper, UnsupportedOperation, _line_ends, open

SEEK_SET = 0
SEEK_CUR = 1
SEEK_END = 2
DEFAULT_BUFFER_SIZE = 131072


# The runtime keeps the data like that of a file. Positions count letters, but
# those of the runtime count bytes.
class StringIO:
    def __init__(self, initial_value="", newline="\n"):
        ends = _line_ends(newline)
        text = initial_value
        if text is None:
            data = b""
        else:
            if ends == 0:
                text = text.replace("\r\n", "\n").replace("\r", "\n")
            elif ends == 3:
                text = text.replace("\n", "\r\n")
            data = text.encode()
        self._file = TextIOWrapper(__file_memory(data, ends), "", "w+", "utf-8")
        self.newlines = None
        self.encoding = None
        self.errors = None
        self.line_buffering = False

    @property
    def _handle(self):
        return self._file._handle

    @property
    def closed(self):
        return self._file.closed

    def _check(self):
        if self._file.closed:
            raise ValueError("I/O operation on closed file")

    def getvalue(self):
        self._check()
        return __file_contents(self._file._handle).decode()

    def read(self, size=-1, /):
        self._check()
        return __file_read(self._file._handle, -1 if size is None else size)

    def readline(self, size=-1, /):
        self._check()
        if size is None or size < 0:
            return __file_line(self._file._handle)
        before = self.tell()
        line = __file_line(self._file._handle)
        if len(line) > size:
            line = line[:size]
            self.seek(before + size)
        return line

    def readlines(self, hint=-1, /):
        self._check()
        lines: list[str] = []
        count = 0
        while line := __file_line(self._file._handle):
            lines.append(line)
            count += len(line)
            if hint is not None and 0 < hint <= count:
                break
        return lines

    def __iter__(self):
        self._check()
        return self

    def __next__(self):
        self._check()
        line = __file_line(self._file._handle)
        if not line:
            raise StopIteration
        return line

    def write(self, s, /):
        self._check()
        return __file_write(self._file._handle, s)

    def writelines(self, lines, /):
        self._check()
        for line in lines:
            __file_write(self._file._handle, line)

    def tell(self):
        self._check()
        place = __file_tell(self._file._handle, True)
        data = __file_contents(self._file._handle)
        if data.isascii():
            return place
        return len(data[:place].decode()) + max(0, place - len(data))

    def seek(self, pos, whence=0, /):
        self._check()
        if whence == 0:
            if pos < 0:
                raise ValueError(f"Negative seek position {pos}")
        elif whence == 1 or whence == 2:
            if pos != 0:
                raise OSError("Can't do nonzero cur-relative seeks")
            pos = self.tell() if whence == 1 else len(self.getvalue())
        else:
            raise ValueError(f"Invalid whence ({whence}, should be 0, 1 or 2)")
        data = __file_contents(self._file._handle)
        place = pos
        if not data.isascii():
            text = data.decode()
            place = len(text[:pos].encode()) + max(0, pos - len(text))
        __file_seek(self._file._handle, place, 0, True)
        return pos

    def truncate(self, pos=None, /):
        self._check()
        if pos is None:
            pos = self.tell()
        elif pos < 0:
            raise ValueError(f"Negative size value {pos}")
        __file_truncate(self._file._handle, len(self.getvalue()[:pos].encode()), False, True)
        return pos

    def flush(self):
        self._check()

    def close(self):
        self._file.close()

    def isatty(self):
        self._check()
        return False

    def fileno(self):
        raise UnsupportedOperation("fileno")

    def seekable(self):
        self._check()
        return True

    def readable(self):
        self._check()
        return True

    def writable(self):
        self._check()
        return True

    def __enter__(self):
        self._check()
        return self

    def __exit__(self, kind, error, trace):
        self.close()


class BytesIO:
    def __init__(self, initial_bytes=b""):
        self._handle = -1
        data = initial_bytes
        if data is None:
            data = b""
        self._file = TextIOWrapper(__file_memory(bytes(data), -1), "", "w+", "utf-8")
        self._handle = self._file._handle

    @property
    def closed(self):
        return self._file.closed

    def _check(self):
        if self._file.closed:
            raise ValueError("I/O operation on closed file.")

    def getvalue(self):
        self._check()
        return __file_contents(self._handle)

    def getbuffer(self):
        raise NotImplementedError("natrix does not support getbuffer(); getvalue() gives a copy")

    def read(self, size=-1, /):
        self._check()
        return __file_read_data(self._handle, -1 if size is None else size)

    def read1(self, size=-1, /):
        return self.read(size)

    def readline(self, size=-1, /):
        self._check()
        if size is None or size < 0:
            return __file_line_data(self._handle)
        before = self.tell()
        line = __file_line_data(self._handle)
        if len(line) > size:
            line = line[:size]
            self.seek(before + size)
        return line

    def readlines(self, hint=-1, /):
        self._check()
        lines: list[bytes] = []
        count = 0
        while line := __file_line_data(self._handle):
            lines.append(line)
            count += len(line)
            if hint is not None and 0 < hint <= count:
                break
        return lines

    def readinto(self, b, /):
        data = self.read(len(b))
        b[:len(data)] = data
        return len(data)

    def __iter__(self):
        self._check()
        return self

    def __next__(self):
        self._check()
        line = __file_line_data(self._handle)
        if not line:
            raise StopIteration
        return line

    def write(self, b, /):
        self._check()
        data = bytes(b)
        if not data:
            return 0
        return __file_write_data(self._handle, data)

    def writelines(self, lines, /):
        self._check()
        for line in lines:
            self.write(line)

    def tell(self):
        self._check()
        return __file_tell(self._handle, True)

    def seek(self, pos, whence=0, /):
        self._check()
        if whence == 0:
            if pos < 0:
                raise ValueError(f"negative seek value {pos}")
        elif whence == 1:
            pos = max(0, self.tell() + pos)
        elif whence == 2:
            pos = max(0, len(self.getvalue()) + pos)
        else:
            raise ValueError(f"invalid whence ({whence}, should be 0, 1 or 2)")
        return __file_seek(self._handle, pos, 0, True)

    def truncate(self, size=None, /):
        self._check()
        if size is None:
            size = self.tell()
        elif size < 0:
            raise ValueError(f"negative size value {size}")
        __file_truncate(self._handle, size, False, True)
        return size

    def flush(self):
        self._check()

    def close(self):
        self._file.close()

    def isatty(self):
        self._check()
        return False

    def fileno(self):
        raise UnsupportedOperation("fileno")

    def seekable(self):
        self._check()
        return True

    def readable(self):
        self._check()
        return True

    def writable(self):
        self._check()
        return True

    def __enter__(self):
        self._check()
        return self

    def __exit__(self, kind, error, trace):
        self.close()
