from os import path
from os.path import _WINDOWS

if _WINDOWS:
    name = "nt"
    sep = "\\"
    linesep = "\r\n"
    pathsep = ";"
else:
    name = "posix"
    sep = "/"
    linesep = "\n"
    pathsep = ":"
curdir = "."
pardir = ".."


def remove(path):
    __os_change(path, 0)


def unlink(path):
    __os_change(path, 0)


def mkdir(path):
    __os_change(path, 1)


def rmdir(path):
    __os_change(path, 2)


def makedirs(name, exist_ok=False):
    head = path.dirname(name.rstrip("/\\") if _WINDOWS else name.rstrip("/"))
    if head and not path.exists(head):
        makedirs(head, True)
    if not (exist_ok and path.isdir(name)):
        __os_change(name, 1)


def rename(src, dst):
    __os_rename(src, dst, False)


def replace(src, dst):
    __os_rename(src, dst, True)


def listdir(path="."):
    return __os_list(path)


def getcwd():
    return __os_folder()


def getenv(key, default=None):
    if __os_has_variable(key):
        return __os_variable(key)
    return default
