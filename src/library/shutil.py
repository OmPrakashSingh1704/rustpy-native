import os
from os import path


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


def copytree(src, dst, dirs_exist_ok=False):
    source = os.fspath(src)
    target = os.fspath(dst)
    names = os.listdir(source)
    os.makedirs(target, exist_ok=dirs_exist_ok)
    for name in names:
        part = path.join(source, name)
        if path.isdir(part):
            copytree(part, path.join(target, name), dirs_exist_ok)
        else:
            _copy(part, path.join(target, name))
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
            _copy(source, target)
            os.remove(source)
        else:
            raise
    return target
