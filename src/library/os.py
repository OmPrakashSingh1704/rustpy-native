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


def fspath(path):
    return __os_path(path)


def makedirs(name, exist_ok=False):
    folder = __os_path(name)
    head = path.dirname(folder.rstrip("/\\") if _WINDOWS else folder.rstrip("/"))
    if head and not path.exists(head):
        makedirs(head, True)
    if not (exist_ok and path.isdir(folder)):
        __os_change(folder, 1)


def rename(src, dst):
    __os_rename(src, dst, False)


def replace(src, dst):
    __os_rename(src, dst, True)


def listdir(path="."):
    return __os_list(path)


def walk(top, topdown=True):
    folder = __os_path(top)
    try:
        names = __os_list(folder)
    except OSError:
        return
    folders = [name for name in names if path.isdir(path.join(folder, name))]
    files = [name for name in names if not path.isdir(path.join(folder, name))]
    if topdown:
        yield folder, folders, files
    # The program can have changed the list.
    for name in folders:
        inside = path.join(folder, name)
        if not path.islink(inside):
            for found in walk(inside, topdown):
                yield found
    if not topdown:
        yield folder, folders, files


def getcwd():
    return __os_folder()


def getenv(key, default=None):
    if __os_has_variable(key):
        return __os_variable(key)
    return default
