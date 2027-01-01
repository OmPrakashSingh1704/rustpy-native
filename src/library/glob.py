from fnmatch import _fits_steps, _normal, _steps
from os import listdir, path


def has_magic(s):
    return "*" in s or "?" in s or "[" in s


def escape(pathname):
    drive, rest = path.splitdrive(pathname)
    return drive + "".join(["[" + c + "]" if c in "*?[" else c for c in rest])


def _names(folder):
    try:
        return listdir(folder or ".")
    except OSError:
        return []


def _below(folder, hidden):
    # All that is in a folder and in those inside it, relative to it.
    found = []
    for name in _names(folder):
        if hidden or name[:1] != ".":
            found.append(name)
            inside = path.join(folder, name)
            if path.isdir(inside):
                found.extend([path.join(name, rest) for rest in _below(inside, hidden)])
    return found


def _find(pathname, recursive, hidden, only_folders):
    if not has_magic(pathname):
        # The separator at the end stands for a folder.
        if path.basename(pathname):
            exists = path.exists(pathname)
        else:
            exists = path.isdir(pathname)
        return [pathname] if exists else []
    folder, pattern = path.split(pathname)
    if folder and folder != pathname and has_magic(folder):
        folders = _find(folder, recursive, hidden, True)
    else:
        folders = [folder]
    found = []
    for folder in folders:
        if recursive and pattern == "**":
            if folder == "" or path.isdir(folder):
                found.append(path.join(folder, ""))
                found.extend([path.join(folder, name) for name in _below(folder, hidden)])
        elif has_magic(pattern):
            steps = _steps(_normal(pattern))
            for name in _names(folder):
                if (hidden or name[:1] != "." or pattern[:1] == ".") and _fits_steps(_normal(name), steps):
                    found.append(path.join(folder, name))
        elif pattern == "":
            if path.isdir(folder):
                found.append(path.join(folder, ""))
        elif path.exists(path.join(folder, pattern)):
            found.append(path.join(folder, pattern))
    if only_folders:
        return [name for name in found if name == "" or path.isdir(name)]
    return found


def glob(pathname, *, recursive=False, include_hidden=False):
    found = _find(pathname, recursive, include_hidden, False)
    return [name for name in found if name != ""]


def iglob(pathname, *, recursive=False, include_hidden=False):
    for name in glob(pathname, recursive=recursive, include_hidden=include_hidden):
        yield name
