import os
from fnmatch import _fits_steps, _normal, _steps
from os import path
from os.path import _WINDOWS


class UnsupportedOperation(NotImplementedError):
    pass


def _parse(text):
    # The drive, the separator after it, and the names that follow.
    drive, rest = path.splitdrive(text)
    if _WINDOWS:
        drive = drive.replace("/", "\\")
        rest = rest.replace("/", "\\")
    root = path._root_of(rest)
    # A server with a share is a whole place, but not the name of a server alone.
    server = drive.split("\\")
    if root == "" and drive[:2] == "\\\\" and len(server) in (4, 6) and server[2] not in ("", "?", ".") and drive[-1] != "\\":
        root = "\\"
    return drive, root, [part for part in rest.split(path.sep) if part != "" and part != "."]


def _text(part):
    if isinstance(part, str):
        return part
    elif isinstance(part, Path):
        return str(part)
    else:
        raise TypeError("argument should be a str or an os.PathLike object where __fspath__ returns a str")


class Path:
    def __init__(self, *args):
        text = ""
        for part in args:
            new = _text(part)
            text = path.join(text, new) if text else new
        self.drive, self.root, self._names = _parse(text)

    def _with(self, names):
        new = Path()
        new.drive = self.drive
        new.root = self.root
        new._names = names
        return new

    def __fspath__(self):
        return str(self)

    def __str__(self):
        anchor = self.drive + self.root
        text = path.sep.join(self._names)
        if anchor == "" and self._names and path.splitdrive(self._names[0])[0]:
            # A name such as "C:" would look like a drive.
            return "." + path.sep + text
        return anchor + text or "."

    def __repr__(self):
        name = "WindowsPath" if _WINDOWS else "PosixPath"
        return f"{name}({self.as_posix()!r})"

    def as_posix(self):
        return str(self).replace("\\", "/") if _WINDOWS else str(self)

    def _key(self):
        return _normal(str(self)).split(path.sep)

    def __hash__(self):
        return hash(_normal(str(self)))

    def __eq__(self, other):
        if isinstance(other, Path):
            return _normal(str(self)) == _normal(str(other))
        else:
            return NotImplemented

    def __lt__(self, other):
        return self._key() < other._key()

    def __le__(self, other):
        return self._key() <= other._key()

    def __gt__(self, other):
        return self._key() > other._key()

    def __ge__(self, other):
        return self._key() >= other._key()

    def __truediv__(self, key):
        return Path(self, key)

    def __rtruediv__(self, key):
        return Path(key, self)

    def joinpath(self, *pathsegments):
        return Path(self, *pathsegments)

    @property
    def anchor(self):
        return self.drive + self.root

    @property
    def parts(self):
        start = [self.anchor] if self.anchor else []
        return tuple(start + self._names)

    @property
    def name(self):
        return self._names[-1] if self._names else ""

    @property
    def suffix(self):
        name = self.name
        dot = name.rfind(".")
        return name[dot:] if 0 < dot < len(name) - 1 else ""

    @property
    def suffixes(self):
        name = self.name
        if name.endswith("."):
            return []
        return ["." + part for part in name.lstrip(".").split(".")[1:]]

    @property
    def stem(self):
        name = self.name
        return name[:len(name) - len(self.suffix)]

    @property
    def parent(self):
        return self._with(self._names[:-1])

    @property
    def parents(self):
        return [self._with(self._names[:i]) for i in range(len(self._names) - 1, -1, -1)]

    def with_name(self, name):
        if not self._names:
            raise ValueError(f"{self!r} has an empty name")
        if name == "" or name == "." or path.sep in name or _WINDOWS and ("/" in name or ":" in name):
            raise ValueError(f"Invalid name {name!r}")
        return self._with(self._names[:-1] + [name])

    def with_stem(self, stem):
        return self.with_name(stem + self.suffix)

    def with_suffix(self, suffix):
        if suffix != "" and (suffix[0] != "." or suffix == "."):
            raise ValueError(f"Invalid suffix {suffix!r}")
        return self.with_name(self.stem + suffix)

    def is_absolute(self):
        return path.isabs(str(self))

    def is_relative_to(self, other):
        other = Path(other)
        return _normal(self.anchor) == _normal(other.anchor) and [_normal(name) for name in self._names[:len(other._names)]] == [
            _normal(name) for name in other._names
        ]

    def relative_to(self, other, *, walk_up=False):
        other = Path(other)
        up = 0
        while not self.is_relative_to(other):
            if not walk_up:
                raise ValueError(f"{str(self)!r} is not in the subpath of {str(other)!r}")
            if not other._names:
                raise ValueError(f"{str(self)!r} and {str(other)!r} have different anchors")
            if other.name == "..":
                raise ValueError(f"'..' segment in {str(other)!r} cannot be walked")
            other = other.parent
            up += 1
        new = Path()
        new._names = [".."] * up + self._names[len(other._names):]
        return new

    def match(self, path_pattern):
        pattern = Path(path_pattern)
        if not pattern._names and not pattern.anchor:
            raise ValueError("empty pattern")
        count = len(pattern._names)
        if pattern.anchor:
            if _normal(pattern.anchor) != _normal(self.anchor) or count != len(self._names):
                return False
        elif count > len(self._names):
            return False
        names = self._names[len(self._names) - count:]
        return all([_fits_steps(_normal(names[i]), _steps(_normal(pattern._names[i]))) for i in range(count)])

    @classmethod
    def cwd(cls):
        return Path(os.getcwd())

    @classmethod
    def home(cls):
        return Path(path.expanduser("~"))

    def expanduser(self):
        return Path(path.expanduser(str(self)))

    def absolute(self):
        return self if self.is_absolute() else Path(os.getcwd(), self)

    def resolve(self, strict=False):
        if strict and not self.exists():
            os.listdir(str(self))
        return Path(path.realpath(str(self)))

    def exists(self):
        return path.exists(str(self))

    def is_file(self):
        return path.isfile(str(self))

    def is_dir(self):
        return path.isdir(str(self))

    def is_symlink(self):
        return path.islink(str(self))

    def samefile(self, other_path):
        return path.realpath(str(self)) == path.realpath(os.fspath(other_path))

    def iterdir(self):
        for name in os.listdir(str(self)):
            yield self._with(self._names + [name])

    def _find(self, names, found, seen):
        if not names:
            # Several "**" can lead to the same place.
            if str(self) not in seen:
                seen.add(str(self))
                found.append(self)
            return
        name = names[0]
        rest = names[1:]
        if name == "**":
            self._find(rest, found, seen)
            for inside in self._listed():
                if inside.is_dir():
                    if not inside.is_symlink():
                        inside._find(names, found, seen)
                elif not rest:
                    inside._find(rest, found, seen)
        elif "*" in name or "?" in name or "[" in name:
            steps = _steps(_normal(name))
            for inside in self._listed():
                if _fits_steps(_normal(inside.name), steps) and (not rest or inside.is_dir()):
                    inside._find(rest, found, seen)
        else:
            inside = self._with(self._names + [name])
            if inside.exists():
                inside._find(rest, found, seen)

    def _listed(self):
        try:
            return list(self.iterdir())
        except OSError:
            empty = []
            return empty

    def glob(self, pattern):
        parsed = Path(pattern)
        if parsed.anchor:
            raise NotImplementedError("Non-relative patterns are unsupported")
        if not parsed._names:
            raise ValueError(f"Unacceptable pattern: {parsed!r}")
        found = []
        if self.exists():
            self._find(parsed._names, found, set())
        for one in found:
            yield one

    def rglob(self, pattern):
        return self.glob(path.join("**", os.fspath(pattern)))

    def open(self, mode="r", buffering=-1, encoding=None, errors=None, newline=None):
        return open(str(self), mode, buffering, encoding, errors, newline)

    def read_text(self, encoding=None, errors=None, newline=None):
        with open(str(self), "r", -1, encoding, errors, newline) as file:
            return file.read()

    def write_text(self, data, encoding=None, errors=None, newline=None):
        with open(str(self), "w", -1, encoding, errors, newline) as file:
            return file.write(data)

    def read_bytes(self):
        with open(str(self), "rb") as file:
            return file.read()

    def write_bytes(self, data):
        with open(str(self), "wb") as file:
            return file.write(data)

    def touch(self, mode=0o666, exist_ok=True):
        if self.exists():
            if not exist_ok:
                raise FileExistsError(17, "File exists", str(self))
            return
        with open(str(self), "ab"):
            pass

    def mkdir(self, mode=0o777, parents=False, exist_ok=False):
        if exist_ok and self.is_dir():
            return
        if parents and not self.parent.exists():
            self.parent.mkdir(mode, True, True)
        os.mkdir(str(self))

    def rmdir(self):
        os.rmdir(str(self))

    def unlink(self, missing_ok=False):
        if missing_ok and not self.exists() and not self.is_symlink():
            return
        os.remove(str(self))

    def rename(self, target):
        os.rename(str(self), os.fspath(target))
        return Path(target)

    def replace(self, target):
        os.replace(str(self), os.fspath(target))
        return Path(target)

    def walk(self, top_down=True):
        for folder, folders, files in os.walk(str(self), top_down):
            yield Path(folder), folders, files


PurePath = Path
