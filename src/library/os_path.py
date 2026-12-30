_WINDOWS = __sys_platform() == "win32"
sep = "\\" if _WINDOWS else "/"


def exists(path):
    return __os_is(path, 0)


def isfile(path):
    return __os_is(path, 1)


def isdir(path):
    return __os_is(path, 2)


def getsize(filename):
    return __os_size(filename)


def splitdrive(p):
    if not _WINDOWS:
        return "", p
    normal = p.replace("/", "\\")
    if normal[:2] == "\\\\":
        # \\server\share\folder
        server = normal.find("\\", 2)
        if server == -1:
            return p, ""
        share = normal.find("\\", server + 1)
        if share == -1:
            return p, ""
        return p[:share], p[share:]
    if normal[1:2] == ":":
        return p[:2], p[2:]
    return "", p


def isabs(s):
    if not _WINDOWS:
        return s.startswith("/")
    s = s[:3].replace("/", "\\")
    return s[1:3] == ":\\" or s[:2] == "\\\\"


def _is_sep(text):
    return text == "/" or (_WINDOWS and text == "\\")


def join(path, *paths):
    drive, rest = splitdrive(path)
    for part in paths:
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
    drive, rest = splitdrive(p)
    i = len(rest)
    while i > 0 and not _is_sep(rest[i - 1]):
        i -= 1
    head = rest[:i]
    tail = rest[i:]
    stripped = head.rstrip("/\\") if _WINDOWS else head.rstrip("/")
    return drive + (stripped or head), tail


def basename(p):
    return split(p)[1]


def dirname(p):
    return split(p)[0]


def splitext(p):
    tail = split(p)[1]
    name = tail.lstrip(".")
    dot = name.rfind(".")
    if dot == -1:
        return p, ""
    size = len(name) - dot
    return p[:-size], p[-size:]
