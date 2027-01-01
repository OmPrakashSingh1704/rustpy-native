from os.path import _WINDOWS


def _in_set(c, text):
    # Whether a character is in what [...] has inside, such as "a-z_".
    at = 0
    while at < len(text):
        if at + 2 < len(text) and text[at + 1] == "-":
            if text[at] <= c <= text[at + 2]:
                return True
            at += 3
        else:
            if text[at] == c:
                return True
            at += 1
    return False


def _steps(pattern):
    # Each step is a kind and a text: one character, any one, any number, one of a
    # set, or one that is not in a set.
    steps = []
    at = 0
    while at < len(pattern):
        c = pattern[at]
        at += 1
        if c == "*":
            if not steps or steps[-1][0] != "*":
                steps.append(("*", ""))
        elif c == "?":
            steps.append(("?", ""))
        elif c == "[":
            start = at + 1 if pattern[at:at + 1] == "!" else at
            # A bracket that comes first is part of the set.
            end = pattern.find("]", start + 1)
            if end == -1:
                steps.append(("=", "["))
            else:
                steps.append(("!" if start > at else "[", pattern[start:end]))
                at = end + 1
        else:
            steps.append(("=", c))
    return steps


def _fits_steps(name, steps):
    at = 0
    step = 0
    # Where to go on if the last "*" has to take one character more.
    star = -1
    retry = 0
    while at < len(name):
        fits = False
        if step < len(steps):
            kind, text = steps[step]
            if kind == "*":
                star = step
                retry = at
                step += 1
                continue
            if kind == "=":
                fits = text == name[at]
            elif kind == "?":
                fits = True
            else:
                fits = _in_set(name[at], text) == (kind == "[")
        if fits:
            at += 1
            step += 1
        elif star >= 0:
            retry += 1
            at = retry
            step = star + 1
        else:
            return False
    while step < len(steps) and steps[step][0] == "*":
        step += 1
    return step == len(steps)


def _normal(text):
    return text.lower().replace("/", "\\") if _WINDOWS else text


def fnmatchcase(name, pat):
    return _fits_steps(name, _steps(pat))


def fnmatch(name, pat):
    return _fits_steps(_normal(name), _steps(_normal(pat)))


def filter(names, pat):
    steps = _steps(_normal(pat))
    return [name for name in names if _fits_steps(_normal(name), steps)]
