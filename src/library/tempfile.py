import os
from os import path
from shutil import rmtree
from time import time_ns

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
