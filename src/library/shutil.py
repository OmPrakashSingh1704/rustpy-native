import os
from fnmatch import filter as _filter
from os import path
from os.path import _WINDOWS


class Error(OSError):
    pass


class SameFileError(Error):
    pass


def copyfileobj(fsrc, fdst, length=0):
    size = length if length > 0 else 1048576
    while True:
        part = fsrc.read(size)
        if not part:
            break
        fdst.write(part)


def _copy(source, target):
    if path.exists(target) and path.abspath(source) == path.abspath(target):
        raise SameFileError(f"{source!r} and {target!r} are the same file")
    with open(source, "rb") as old:
        with open(target, "wb") as new:
            while True:
                part = old.read(1048576)
                if not part:
                    break
                new.write(part)


def copyfile(src, dst):
    _copy(os.fspath(src), os.fspath(dst))
    return dst


def _into(source, target):
    # What is copied to a folder keeps its name.
    return path.join(target, path.basename(source)) if path.isdir(target) else target


def copy(src, dst):
    source = os.fspath(src)
    target = _into(source, os.fspath(dst))
    _copy(source, target)
    return target


def copymode(src, dst):
    os.chmod(dst, os.stat(src).st_mode & 0o7777)


def copystat(src, dst):
    known = os.stat(src)
    os.utime(dst, ns=(known.st_atime_ns, known.st_mtime_ns))
    os.chmod(dst, known.st_mode & 0o7777)


def copy2(src, dst):
    source = os.fspath(src)
    target = _into(source, os.fspath(dst))
    _copy(source, target)
    copystat(source, target)
    return target


def ignore_patterns(*patterns):
    return lambda folder, names: {name for pattern in patterns for name in _filter(names, pattern)}


def get_terminal_size(fallback=(80, 24)):
    columns = _number("COLUMNS")
    lines = _number("LINES")
    if columns <= 0 or lines <= 0:
        found = __os_terminal()
        if columns <= 0:
            columns = found >> 16 or fallback[0]
        if lines <= 0:
            lines = found & 65535 or fallback[1]
    return os.terminal_size((columns, lines))


def _number(name):
    text = os.getenv(name, "")
    return int(text) if text.isdecimal() else 0


def _runs(name, mode):
    return path.exists(name) and os.access(name, mode) and not path.isdir(name)


def which(cmd, mode=os.F_OK | os.X_OK, path=None):
    name = os.fspath(cmd)
    names = [name]
    if _WINDOWS:
        endings = [ending for ending in (os.getenv("PATHEXT") or ".COM;.EXE;.BAT;.CMD;.VBS;.JS;.WS;.MSC").split(";") if ending]
        full = [name + ending for ending in endings]
        # A name with such an ending counts as it is.
        has_ending = any([name.lower().endswith(ending.lower()) for ending in endings])
        names = names + full if has_ending or not mode & os.X_OK else full + names
    if os.path.dirname(name):
        folders = [""]
    else:
        places = os.getenv("PATH", "") if path is None else os.fspath(path)
        if not places:
            return None
        folders = places.split(os.pathsep)
        if _WINDOWS and "." not in folders:
            folders.insert(0, ".")
    seen = set()
    for folder in folders:
        known = os.path.normcase(folder)
        if known in seen:
            continue
        seen.add(known)
        for file in names:
            full_name = os.path.join(folder, file) if folder else file
            if _runs(full_name, mode):
                return full_name
    return None


def copytree(src, dst, symlinks=False, ignore=None, dirs_exist_ok=False):
    source = os.fspath(src)
    target = os.fspath(dst)
    names = os.listdir(source)
    os.makedirs(target, exist_ok=dirs_exist_ok)
    skipped = set() if ignore is None else set(ignore(source, names))
    for name in names:
        if name in skipped:
            continue
        part = path.join(source, name)
        if symlinks and path.islink(part):
            os.symlink(os.readlink(part), path.join(target, name))
        elif path.isdir(part):
            copytree(part, path.join(target, name), symlinks, ignore, dirs_exist_ok)
        else:
            copy2(part, path.join(target, name))
    copystat(source, target)
    return dst


def _remove(folder, ignore_errors):
    try:
        for name in os.listdir(folder):
            part = path.join(folder, name)
            # A link to a folder is not followed.
            if path.isdir(part) and not path.islink(part):
                _remove(part, ignore_errors)
            else:
                os.remove(part)
        os.rmdir(folder)
    except OSError:
        if not ignore_errors:
            raise


def rmtree(path, ignore_errors=False):
    _remove(os.fspath(path), ignore_errors)


def move(src, dst):
    source = os.fspath(src)
    target = os.fspath(dst)
    if path.isdir(target):
        target = path.join(target, path.basename(source.rstrip("/\\")))
        if path.exists(target):
            raise Error(f"Destination path '{target}' already exists")
    try:
        os.rename(source, target)
    except OSError:
        # It can be on another disk.
        if path.isdir(source):
            copytree(source, target)
            rmtree(source)
        elif path.isfile(source):
            copy2(source, target)
            os.remove(source)
        else:
            raise
    return target
