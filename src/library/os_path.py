_WINDOWS = __sys_platform() == "win32"
sep = "\\" if _WINDOWS else "/"
altsep: str | None = "/" if _WINDOWS else None
curdir = "."
pardir = ".."
extsep = "."
pathsep = ";" if _WINDOWS else ":"
devnull = "nul" if _WINDOWS else "/dev/null"
defpath = ".;C:\\bin" if _WINDOWS else "/bin:/usr/bin"


def exists(path):
    return __os_is(path, 0)


def isfile(path):
    return __os_is(path, 1)


def isdir(path):
    return __os_is(path, 2)


def islink(path):
    return __os_is(path, 3)


def lexists(path):
    return __os_is(path, 0) or __os_is(path, 3)


def getsize(filename):
    return __os_size(filename)


def getatime(filename):
    return __os_stat(filename, True)[7] / 1000000000


def getmtime(filename):
    return __os_stat(filename, True)[8] / 1000000000


def getctime(filename):
    return __os_stat(filename, True)[9] / 1000000000


def samefile(f1, f2):
    first, second = __os_stat(f1, True), __os_stat(f2, True)
    return first[1] == second[1] and first[2] == second[2]


def ismount(path):
    if _WINDOWS:
        drive, rest = splitdrive(abspath(path))
        return rest in ("\\", "/") or drive[:2] == "\\\\" and not rest
    if __os_is(path, 3) or not __os_is(path, 0):
        return False
    here, above = __os_stat(path, False), __os_stat(realpath(join(path, "..")), False)
    return here[2] != above[2] or here[1] == above[1]


def splitdrive(p):
    whole = __os_path(p)
    if not _WINDOWS:
        return "", whole
    normal = whole.replace("/", "\\")
    if normal[:2] == "\\\\":
        # \\server\share\folder
        server = normal.find("\\", 2)
        if server == -1:
            return whole, ""
        share = normal.find("\\", server + 1)
        if share == -1:
            return whole, ""
        return whole[:share], whole[share:]
    if normal[1:2] == ":":
        return whole[:2], whole[2:]
    return "", whole


def splitroot(p):
    drive, rest = splitdrive(p)
    if _WINDOWS:
        size = 1 if _is_sep(rest[:1]) else 0
    else:
        size = len(_root_of(rest))
    return drive, rest[:size], rest[size:]


def isabs(s):
    text = __os_path(s)
    if not _WINDOWS:
        return text.startswith("/")
    text = text[:3].replace("/", "\\")
    return text[1:3] == ":\\" or text[:2] == "\\\\"


def _is_sep(text):
    return text == "/" or (_WINDOWS and text == "\\")


def join(path, *paths):
    drive, rest = splitdrive(path)
    for other in paths:
        part = __os_path(other)
        part_drive, part_rest = splitdrive(part)
        if _is_sep(part_rest[:1]):
            if part_drive or not drive:
                drive = part_drive
            rest = part_rest
            continue
        if part_drive and part_drive != drive:
            if part_drive.lower() != drive.lower():
                drive = part_drive
                rest = part_rest
                continue
            drive = part_drive
        if rest and not _is_sep(rest[-1:]):
            rest += sep
        rest += part_rest
    if rest and not _is_sep(rest[:1]) and drive and drive[-1:] != ":" and not _is_sep(drive[-1:]):
        return drive + sep + rest
    return drive + rest


def split(p):
    whole = __os_path(p)
    drive, rest = splitdrive(whole)
    i = len(rest)
    while i > 0 and not _is_sep(rest[i - 1]):
        i -= 1
    head = rest[:i]
    tail = rest[i:]
    stripped = head.rstrip("/\\") if _WINDOWS else head.rstrip("/")
    return drive + (stripped or (head[:1] if _WINDOWS else head)), tail


def basename(p):
    return split(p)[1]


def dirname(p):
    return split(p)[0]


def splitext(p):
    whole = __os_path(p)
    tail = split(whole)[1]
    name = tail.lstrip(".")
    dot = name.rfind(".")
    if dot == -1:
        return whole, ""
    size = len(name) - dot
    return whole[:-size], whole[-size:]


def _root_of(rest):
    # The separators at the start of a path without its drive.
    if _is_sep(rest[:1]):
        # POSIX gives two slashes, but not three, a meaning of their own.
        if not _WINDOWS and rest[:2] == "//" and rest[:3] != "///":
            return "//"
        return sep
    return ""


def normpath(path):
    drive, rest = splitdrive(path)
    if _WINDOWS:
        drive = drive.replace("/", "\\")
        rest = rest.replace("/", "\\")
    root = _root_of(rest)
    parts = []
    for part in rest.split(sep):
        if part == "" or part == ".":
            continue
        if part != ".." or root == "" and (not parts or parts[-1] == ".."):
            parts.append(part)
        elif parts:
            parts.pop()
    return drive + root + sep.join(parts) or "."


def abspath(path):
    whole = __os_path(path)
    return normpath(whole if isabs(whole) else join(__os_folder(), whole))


def realpath(path):
    return __os_real(abspath(path))


def relpath(path, start="."):
    whole = __os_path(path)
    if not whole:
        raise ValueError("no whole specified")
    drive, rest = splitdrive(abspath(whole))
    start_drive, start_rest = splitdrive(abspath(start))
    if normcase(drive) != normcase(start_drive):
        raise ValueError(f"whole is on mount {drive!r}, start on mount {start_drive!r}")
    parts = [part for part in rest.split(sep) if part]
    others = [part for part in start_rest.split(sep) if part]
    same = 0
    while same < min(len(parts), len(others)) and normcase(parts[same]) == normcase(others[same]):
        same += 1
    return sep.join([".."] * (len(others) - same) + parts[same:]) or "."


def normcase(s):
    text = __os_path(s)
    return text.replace("/", "\\").lower() if _WINDOWS else text


def expanduser(path):
    whole = __os_path(path)
    variable = "USERPROFILE" if _WINDOWS else "HOME"
    if whole[:1] != "~" or len(whole) > 1 and not _is_sep(whole[1]) or not __os_has_variable(variable):
        return whole
    home = __os_variable(variable)
    return (home if _WINDOWS else home.rstrip("/")) + whole[1:] or "/"


def commonprefix(m):
    texts = list(m)
    if not texts:
        return ""
    first = min(texts)
    last = max(texts)
    same = 0
    while same < len(first) and first[same] == last[same]:
        same += 1
    return first[:same]


def commonpath(paths):
    given = [__os_path(path) for path in paths]
    if not given:
        raise ValueError("commonpath() arg is an empty iterable")
    drives = []
    roots = []
    pieces = []
    for text in given:
        drive, root, rest = splitroot(text.replace("/", "\\") if _WINDOWS else text)
        drives.append(drive)
        roots.append(root)
        pieces.append([part for part in rest.split(sep) if part and part != "."])
    for i in range(1, len(given)):
        if drives[i].lower() != drives[0].lower():
            raise ValueError("Paths don't have the same drive")
    for i in range(1, len(given)):
        if (roots[i] == "") != (roots[0] == ""):
            raise ValueError("Can't mix absolute and relative paths")
    same = pieces[0]
    for other in pieces[1:]:
        count = 0
        while count < min(len(same), len(other)) and normcase(same[count]) == normcase(other[count]):
            count += 1
        same = same[:count]
    return drives[0] + roots[0][:1] + sep.join(same)


def _is_word(letter):
    return letter.isascii() and (letter.isalnum() or letter == "_")


def _word_end(text, at):
    while at < len(text) and (_is_word(text[at]) or _WINDOWS and text[at] == "-"):
        at += 1
    return at


def expandvars(path):
    text = __os_path(path)
    parts: list[str] = []
    at = 0
    while at < len(text):
        letter = text[at]
        after = text[at + 1:at + 2]
        if _WINDOWS and letter == "'":
            end = text.find("'", at + 1)
            end = len(text) if end < 0 else end + 1
            parts.append(text[at:end])
            at = end
        elif _WINDOWS and letter == "%":
            end = text.find("%", at + 1)
            if after == "%":
                parts.append("%")
                at += 2
            elif end < 0:
                parts.append(text[at:])
                at = len(text)
            else:
                name = text[at + 1:end]
                parts.append(__os_variable(name) if __os_has_variable(name) else text[at:end + 1])
                at = end + 1
        elif letter == "$" and _WINDOWS and after == "$":
            parts.append("$")
            at += 2
        elif letter == "$" and after == "{":
            end = text.find("}", at + 2)
            if end < 0:
                parts.append(text[at:])
                at = len(text)
            else:
                name = text[at + 2:end]
                parts.append(__os_variable(name) if __os_has_variable(name) else text[at:end + 1])
                at = end + 1
        elif letter == "$" and _word_end(text, at + 1) > at + 1:
            end = _word_end(text, at + 1)
            name = text[at + 1:end]
            parts.append(__os_variable(name) if __os_has_variable(name) else text[at:end])
            at = end
        else:
            parts.append(letter)
            at += 1
    return "".join(parts)
