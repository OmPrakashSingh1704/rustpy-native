# Regular expressions. The runtime finds matches and gives the places of their
# groups as one list of numbers: start and end of the match, start and end of
# each group (-1 if it is not part of the match), and the group that ended last.
#
# `findall` returns texts, or tuples if the pattern has more than one group, and
# `split` can return None for a group. Types must be known at compile time, so
# there is a class for each case. The compiler looks at the pattern and calls
# `_compile_tuples` and the like in place of `compile`, see `src/patterns.rs`.

_FLAGS = ("IGNORECASE", "LOCALE", "MULTILINE", "DOTALL", "UNICODE", "VERBOSE", "DEBUG", "ASCII")


def _flag_names(value):
    names = []
    bit = 2
    for name in _FLAGS:
        if value & bit:
            names.append("re." + name)
        bit *= 2
    return "|".join(names)


class RegexFlag:
    def __init__(self, value, /):
        self._value = value

    @property
    def value(self):
        return self._value

    def __or__(self, other, /):
        return RegexFlag(self._value | _number(other))

    def __and__(self, other, /):
        return RegexFlag(self._value & _number(other))

    def __xor__(self, other, /):
        return RegexFlag(self._value ^ _number(other))

    __ror__ = __or__
    __rand__ = __and__
    __rxor__ = __xor__

    def __eq__(self, other, /):
        if isinstance(other, RegexFlag):
            return self._value == other._value
        if isinstance(other, int):
            return self._value == other
        return False

    def __hash__(self):
        return hash(self._value)

    def __bool__(self):
        return self._value != 0

    def __int__(self):
        return self._value

    def __repr__(self):
        return _flag_names(self._value) or "re.NOFLAG"


def _number(flags):
    if isinstance(flags, RegexFlag):
        return flags._value
    return int(flags)


NOFLAG = RegexFlag(0)
I = IGNORECASE = RegexFlag(2)
M = MULTILINE = RegexFlag(8)
S = DOTALL = RegexFlag(16)
U = UNICODE = RegexFlag(32)
X = VERBOSE = RegexFlag(64)
A = ASCII = RegexFlag(256)


class PatternError(Exception):
    def __init__(self, msg, pattern=None, pos=None):
        self.msg = msg
        self.pattern = pattern
        self.pos = pos
        self.lineno = None
        self.colno = None
        if pattern is not None and pos is not None:
            line = pattern.count("\n", 0, pos) + 1
            column = pos - pattern.rfind("\n", 0, pos)
            self.lineno = line
            self.colno = column
            msg = f"{msg} at position {pos}"
            if "\n" in pattern:
                msg = f"{msg} (line {line}, column {column})"
        super().__init__(msg)


def _fail(text):
    place = __re_error_place()
    raise PatternError(__re_error(), text, None if place < 0 else place)


def _refuse(pattern):
    if isinstance(pattern, bytes):
        raise NotImplementedError("patterns of bytes are not supported yet")
    raise TypeError("first argument must be string or compiled pattern")


def _handle(pattern, flags):
    # This returns a number for all types, so that the type checker knows it.
    handle = -1
    if isinstance(pattern, str):
        handle = __re_compile(pattern, _number(flags))
        if handle < 0:
            _fail(pattern)
    else:
        _refuse(pattern)
    return handle


def _template(handle, text):
    template = __re_template(handle, text)
    if template < 0:
        _fail(text)
    return template


class Match:
    def __init__(self, pattern, string, pos, endpos, spans):
        self.re = pattern
        self.string = string
        self._handle = pattern._handle
        size = len(string)
        self.pos = min(max(pos, 0), size)
        self.endpos = min(max(endpos, 0), size)
        self._spans = spans

    def _index(self, group):
        if isinstance(group, str):
            index = __re_group(self._handle, group)
        else:
            index = group
        if not 0 <= index < len(self._spans) // 2:
            raise IndexError("no such group")
        return index

    def _text(self, index):
        start = self._spans[2 * index]
        return None if start < 0 else self.string[start:self._spans[2 * index + 1]]

    def group(self, group=None, /, *more):
        if group is None:
            return self.string[self._spans[0]:self._spans[1]]
        if len(more) == 0:
            return self._text(self._index(group))
        return tuple([self._text(self._index(group))] + [self._text(self._index(other)) for other in more])

    def __getitem__(self, group, /):
        return self._text(self._index(group))

    def _text_or(self, index, default):
        text = self._text(index)
        return default if text is None else text

    def groups(self, default=None):
        return tuple([self._text_or(i, default) for i in range(1, len(self._spans) // 2)])

    def groupdict(self, default=None):
        found = {}
        for i in range(1, len(self._spans) // 2):
            name = __re_name(self._handle, i)
            if name:
                found[name] = self._text_or(i, default)
        return found

    def start(self, group=0, /):
        return self._spans[2 * self._index(group)]

    def end(self, group=0, /):
        return self._spans[2 * self._index(group) + 1]

    def span(self, group=0, /):
        index = self._index(group)
        return self._spans[2 * index], self._spans[2 * index + 1]

    @property
    def lastindex(self):
        return None if self._spans[-1] < 0 else self._spans[-1]

    @property
    def lastgroup(self):
        return __re_name(self._handle, self._spans[-1]) or None

    def expand(self, template):
        return __re_expand(_template(self._handle, template), self.string, self._spans)

    def __repr__(self):
        text = repr(self.string[self._spans[0]:self._spans[1]])
        return f"<re.Match object; span=({self._spans[0]}, {self._spans[1]}), match={text[:50]}>"


class Pattern:
    def __init__(self, pattern, handle):
        self.pattern = pattern
        self._handle = handle
        self.flags = __re_flags(handle)
        self.groups = __re_groups(handle)

    @property
    def groupindex(self):
        found = {}
        for i in range(1, self.groups + 1):
            name = __re_name(self._handle, i)
            if name:
                found[name] = i
        return mappingproxy(found)

    def _find(self, string, pos, endpos, how):
        spans = __re_find(self._handle, string, pos, endpos, how)
        return Match(self, string, pos, endpos, spans) if spans else None

    def match(self, string, pos=0, endpos=9223372036854775807):
        return self._find(string, pos, endpos, 1)

    def fullmatch(self, string, pos=0, endpos=9223372036854775807):
        return self._find(string, pos, endpos, 2)

    def search(self, string, pos=0, endpos=9223372036854775807):
        return self._find(string, pos, endpos, 0)

    def finditer(self, string, pos=0, endpos=9223372036854775807):
        spans = __re_find_all(self._handle, string, pos, endpos, 0)
        return _matches(self, string, pos, endpos, spans)

    def sub(self, repl, string, count=0):
        return self.subn(repl, string, count)[0]

    def subn(self, repl, string, count=0):
        if isinstance(repl, str):
            text = __re_replace(self._handle, _template(self._handle, repl), string, count)
            return text, __re_replaced()
        spans = __re_find_all(self._handle, string, 0, 9223372036854775807, count)
        parts = []
        end = n = 0
        for match in _matches(self, string, 0, 9223372036854775807, spans):
            parts.append(string[end:match._spans[0]])
            parts.append(repl(match))
            end = match._spans[1]
            n += 1
        parts.append(string[end:])
        return "".join(parts), n

    def __eq__(self, other, /):
        if isinstance(other, Pattern):
            return self.pattern == other.pattern and self.flags == other.flags
        return False

    def __hash__(self):
        return hash((self.pattern, self.flags))

    def __repr__(self):
        text = repr(self.pattern)[:200]
        # UNICODE is not worth mentioning.
        flags = _flag_names(self.flags & ~32)
        return f"re.compile({text}, {flags})" if flags else f"re.compile({text})"


def _matches(pattern, string, pos, endpos, spans):
    size = 2 * pattern.groups + 3
    for i in range(0, len(spans), size):
        yield Match(pattern, string, pos, endpos, spans[i:i + size])


def _texts(pattern, string, pos, endpos):
    if pattern.groups > 1:
        raise NotImplementedError("findall() with more than one group is only supported if the pattern is a constant")
    return __re_texts(pattern._handle, string, pos, endpos)


def _tuples(pattern, string, pos, endpos):
    size = pattern.groups
    if size < 2:
        raise NotImplementedError("findall() is only supported if the number of groups does not change")
    texts = __re_texts(pattern._handle, string, pos, endpos)
    return [tuple(texts[i:i + size]) for i in range(0, len(texts), size)]


def _pieces(pattern, string, maxsplit):
    spans = __re_find_all(pattern._handle, string, 0, 9223372036854775807, maxsplit)
    size = 2 * pattern.groups + 3
    parts = []
    end = 0
    for i in range(0, len(spans), size):
        parts.append(string[end:spans[i]])
        for group in range(i + 2, i + size - 1, 2):
            if spans[group] < 0:
                raise NotImplementedError("split() with a group that is not in each match is only supported if the pattern is a constant")
            parts.append(string[spans[group]:spans[group + 1]])
        end = spans[i + 1]
    parts.append(string[end:])
    return parts


def _pieces_gaps(pattern, string, maxsplit):
    spans = __re_find_all(pattern._handle, string, 0, 9223372036854775807, maxsplit)
    size = 2 * pattern.groups + 3
    parts = []
    end = 0
    for i in range(0, len(spans), size):
        parts.append(string[end:spans[i]])
        for group in range(i + 2, i + size - 1, 2):
            parts.append(None if spans[group] < 0 else string[spans[group]:spans[group + 1]])
        end = spans[i + 1]
    parts.append(string[end:])
    return parts


class _Pattern(Pattern):
    def findall(self, string, pos=0, endpos=9223372036854775807):
        return _texts(self, string, pos, endpos)

    def split(self, string, maxsplit=0):
        return _pieces(self, string, maxsplit)


class _Pattern_tuples(Pattern):
    def findall(self, string, pos=0, endpos=9223372036854775807):
        return _tuples(self, string, pos, endpos)

    def split(self, string, maxsplit=0):
        return _pieces(self, string, maxsplit)


class _Pattern_gaps(Pattern):
    def findall(self, string, pos=0, endpos=9223372036854775807):
        return _texts(self, string, pos, endpos)

    def split(self, string, maxsplit=0):
        return _pieces_gaps(self, string, maxsplit)


class _Pattern_tuples_gaps(Pattern):
    def findall(self, string, pos=0, endpos=9223372036854775807):
        return _tuples(self, string, pos, endpos)

    def split(self, string, maxsplit=0):
        return _pieces_gaps(self, string, maxsplit)


def _same(pattern, flags):
    if _number(flags):
        raise ValueError("cannot process flags argument with a compiled pattern")
    return pattern


def compile(pattern, flags=0):
    if isinstance(pattern, Pattern):
        return _same(pattern, flags)
    return _Pattern(pattern, _handle(pattern, flags))


def _compile_tuples(pattern, flags=0):
    return _Pattern_tuples(pattern, _handle(pattern, flags))


def _compile_gaps(pattern, flags=0):
    return _Pattern_gaps(pattern, _handle(pattern, flags))


def _compile_tuples_gaps(pattern, flags=0):
    return _Pattern_tuples_gaps(pattern, _handle(pattern, flags))


def match(pattern, string, flags=0):
    return compile(pattern, flags).match(string)


def fullmatch(pattern, string, flags=0):
    return compile(pattern, flags).fullmatch(string)


def search(pattern, string, flags=0):
    return compile(pattern, flags).search(string)


def finditer(pattern, string, flags=0):
    return compile(pattern, flags).finditer(string)


def findall(pattern, string, flags=0):
    return compile(pattern, flags).findall(string)


def _findall_tuples(pattern, string, flags=0):
    return _compile_tuples(pattern, flags).findall(string)


def split(pattern, string, maxsplit=0, flags=0):
    return compile(pattern, flags).split(string, maxsplit)


def _split_gaps(pattern, string, maxsplit=0, flags=0):
    return _compile_gaps(pattern, flags).split(string, maxsplit)


def sub(pattern, repl, string, count=0, flags=0):
    return compile(pattern, flags).sub(repl, string, count)


def subn(pattern, repl, string, count=0, flags=0):
    return compile(pattern, flags).subn(repl, string, count)


def escape(pattern):
    return __re_escape(pattern)


def purge():
    pass
