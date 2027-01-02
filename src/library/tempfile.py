import os
from os import path
from shutil import rmtree
from time import time_ns
from _io import open as _open, _open_binary

_LETTERS = "abcdefghijklmnopqrstuvwxyz0123456789_"
_count = 0


def gettempdir():
    for name in ["TMPDIR", "TEMP", "TMP"]:
        folder = os.getenv(name)
        if folder is not None and path.isdir(folder):
            return path.abspath(folder)
    for folder in ["/tmp", "/var/tmp", "/usr/tmp"]:
        if path.isdir(folder):
            return folder
    return os.getcwd()


def _new_name():
    # The seed of `random` belongs to the program, so this uses the time.
    global _count
    _count += 1
    number = (time_ns() // 100 * 6364136223846793005 + _count * 1442695040888963407) % 2**61
    letters = []
    for _ in range(8):
        letters.append(_LETTERS[number % 37])
        number //= 37
    return "".join(letters)


def gettempprefix():
    return "tmp"


def mktemp(suffix="", prefix="tmp", dir=None):
    parent = gettempdir() if dir is None else path.abspath(os.fspath(dir))
    while True:
        name = path.join(parent, prefix + _new_name() + suffix)
        if not path.exists(name):
            return name


def mkdtemp(suffix=None, prefix=None, dir=None):
    parent = gettempdir() if dir is None else path.abspath(os.fspath(dir))
    start = "tmp" if prefix is None else prefix
    end = "" if suffix is None else suffix
    while True:
        folder = path.join(parent, start + _new_name() + end)
        if not path.exists(folder):
            os.mkdir(folder)
            return folder


class TemporaryDirectory:
    def __init__(self, suffix=None, prefix=None, dir=None, ignore_cleanup_errors=False, *, delete=True):
        self.name = mkdtemp(suffix, prefix, dir)
        self._ignores = ignore_cleanup_errors
        self._deletes = delete

    def __repr__(self):
        return f"<TemporaryDirectory {self.name!r}>"

    def __enter__(self):
        return self.name

    def __exit__(self, kind, error, trace):
        if self._deletes:
            self.cleanup()

    def cleanup(self):
        if path.exists(self.name):
            rmtree(self.name, self._ignores)


# Without close() or `with`, the file stays. The loader chooses a class that fits the mode, like for open().
class NamedTemporaryFile:
    def __init__(self, mode="w+", buffering=-1, encoding=None, newline=None, suffix=None, prefix=None, dir=None, delete=True,
                 *, errors=None, delete_on_close=True):
        self.name = mktemp("" if suffix is None else suffix, "tmp" if prefix is None else prefix, dir)
        self.file = _open(self.name, mode, buffering, encoding, errors, newline)
        self.delete = delete
        self._at_close = delete_on_close
        self._is_there = True

    @property
    def closed(self):
        return self.file.closed

    @property
    def mode(self):
        return self.file.mode

    def read(self, size=-1, /):
        return self.file.read(size)

    def readline(self):
        return self.file.readline()

    def readlines(self):
        return self.file.readlines()

    def __iter__(self):
        return iter(self.file)

    def write(self, data, /):
        return self.file.write(data)

    def writelines(self, lines, /):
        self.file.writelines(lines)

    def flush(self):
        self.file.flush()

    def seek(self, offset, whence=0, /):
        return self.file.seek(offset, whence)

    def tell(self):
        return self.file.tell()

    def truncate(self, size=None, /):
        return self.file.truncate(size)

    def fileno(self):
        return self.file.fileno()

    def readable(self):
        return self.file.readable()

    def writable(self):
        return self.file.writable()

    def seekable(self):
        return self.file.seekable()

    def _remove(self):
        if self.delete and self._is_there:
            self._is_there = False
            os.unlink(self.name)

    def close(self):
        self.file.close()
        if self._at_close:
            self._remove()

    def __enter__(self):
        return self

    def __exit__(self, kind, error, trace):
        self.close()
        self._remove()


class _BinaryTemporaryFile:
    def __init__(self, mode="w+b", buffering=-1, encoding=None, newline=None, suffix=None, prefix=None, dir=None, delete=True,
                 *, errors=None, delete_on_close=True):
        if encoding is not None:
            raise ValueError("binary mode doesn't take an encoding argument")
        self.name = mktemp("" if suffix is None else suffix, "tmp" if prefix is None else prefix, dir)
        self.file = _open_binary(self.name, mode, buffering)
        self.delete = delete
        self._at_close = delete_on_close
        self._is_there = True

    @property
    def closed(self):
        return self.file.closed

    @property
    def mode(self):
        return self.file.mode

    def read(self, size=-1, /):
        return self.file.read(size)

    def readline(self):
        return self.file.readline()

    def readlines(self):
        return self.file.readlines()

    def __iter__(self):
        return iter(self.file)

    def write(self, data, /):
        return self.file.write(data)

    def writelines(self, lines, /):
        self.file.writelines(lines)

    def flush(self):
        self.file.flush()

    def seek(self, offset, whence=0, /):
        return self.file.seek(offset, whence)

    def tell(self):
        return self.file.tell()

    def truncate(self, size=None, /):
        return self.file.truncate(size)

    def fileno(self):
        return self.file.fileno()

    def readable(self):
        return self.file.readable()

    def writable(self):
        return self.file.writable()

    def seekable(self):
        return self.file.seekable()

    def _remove(self):
        if self.delete and self._is_there:
            self._is_there = False
            os.unlink(self.name)

    def close(self):
        self.file.close()
        if self._at_close:
            self._remove()

    def __enter__(self):
        return self

    def __exit__(self, kind, error, trace):
        self.close()
        self._remove()
