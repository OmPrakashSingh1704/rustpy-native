import sys as _sys
from collections import Counter as _Counter, OrderedDict as _OrderedDict, defaultdict as _defaultdict, deque as _deque
from dataclasses import _Data


class PrettyPrinter:
    def __init__(self, indent=1, width=80, depth=None, stream=None, *, compact=False, sort_dicts=True, underscore_numbers=False):
        if indent < 0:
            raise ValueError("indent must be >= 0")
        if depth is not None and depth <= 0:
            raise ValueError("depth must be > 0")
        if not width:
            raise ValueError("width must be != 0")
        self._step = indent
        self._width = width
        self._depth = 1000000000 if depth is None else depth
        self._stream = _sys.stdout if stream is None else stream
        self._compact = compact
        self._sorts = sort_dicts
        self._marks = underscore_numbers
        self._parts: list[str] = []

    def pprint(self, object):
        self._stream.write(self.pformat(object) + "\n")

    def pformat(self, object):
        self._parts = []
        self._show(object, 0, 0, 1)
        return "".join(self._parts)

    def isrecursive(self, object):
        return False

    def isreadable(self, object):
        text = self._text(object, 1)
        return "<" not in text and "...}" not in text and "...]" not in text and "...)" not in text

    def format(self, object, context, maxlevels, level):
        return self._text(object, level + 1), True, False

    def _ordered(self, items):
        # Keys that cannot be compared with each other are sorted by their types.
        if not self._sorts:
            return items
        return _sorted_pairs(items)

    def _text(self, x, level):
        # In one line. The level counts from 1.
        if isinstance(x, (bool, str, bytes)):
            return repr(x)
        elif isinstance(x, int):
            return f"{x:_d}" if self._marks else repr(x)
        elif isinstance(x, (_OrderedDict, _defaultdict, _Counter)):
            return repr(x)
        elif isinstance(x, dict):
            if not x:
                return "{}"
            if level > self._depth:
                return "{...}"
            return "{" + ", ".join([self._text(key, level + 1) + ": " + self._text(value, level + 1)
                                    for key, value in self._ordered(list(x.items()))]) + "}"
        elif isinstance(x, list):
            if not x:
                return "[]"
            if level > self._depth:
                return "[...]"
            return "[" + ", ".join([self._text(item, level + 1) for item in x]) + "]"
        elif isinstance(x, tuple) and type(x).__name__ == "tuple":
            if not x:
                return "()"
            if level > self._depth:
                return "(...)"
            parts = [self._text(item, level + 1) for item in x]
            return "(" + ", ".join(parts) + (",)" if len(parts) == 1 else ")")
        elif isinstance(x, (set, frozenset)):
            return _set_text(x)
        else:
            return repr(x)

    def _show(self, x, indent, allowance, level):
        text = self._text(x, level)
        if len(text) <= self._width - indent - allowance or level > self._depth:
            self._parts.append(text)
        elif isinstance(x, (bool, int)):
            self._parts.append(text)
        elif isinstance(x, str):
            self._show_str(x, text, indent, allowance, level)
        elif isinstance(x, bytes):
            self._show_bytes(x, text, indent, allowance, level == 1)
        elif isinstance(x, _OrderedDict):
            self._parts.append("OrderedDict([")
            self._show_items(list(x.items()), indent + 12, allowance + 2, level)
            self._parts.append("])")
        elif isinstance(x, _defaultdict):
            start = repr(x).partition(", {")[0] + ","
            self._parts.append(start + "\n" + " " * (indent + 12))
            self._show_dict(x, indent + 12, allowance + 1, level + 1)
            self._parts.append(")")
        elif isinstance(x, _Counter):
            self._parts.append("Counter({")
            if self._step > 1:
                self._parts.append(" " * (self._step - 1))
            self._show_pairs(x.most_common(), indent + 8, allowance + 2, level)
            self._parts.append("})")
        elif isinstance(x, dict):
            self._show_dict(x, indent, allowance, level)
        elif isinstance(x, list):
            self._parts.append("[")
            self._show_items(x, indent, allowance + 1, level)
            self._parts.append("]")
        elif isinstance(x, tuple) and type(x).__name__ == "tuple":
            self._parts.append("(")
            self._show_items(list(x), indent, allowance + (2 if len(x) == 1 else 1), level)
            self._parts.append(",)" if len(x) == 1 else ")")
        elif isinstance(x, set):
            self._parts.append("{")
            self._show_items(sorted(x), indent, allowance + 1, level)
            self._parts.append("}")
        elif isinstance(x, frozenset):
            self._parts.append("frozenset({")
            self._show_items(sorted(x), indent + 10, allowance + 2, level)
            self._parts.append("})")
        elif isinstance(x, _deque):
            self._parts.append("deque([")
            most = x.maxlen
            if most is None:
                self._show_items(list(x), indent + 6, allowance + 2, level)
                self._parts.append("])")
            else:
                self._show_items(list(x), indent + 6, 2, level)
                self._parts.append("],\n" + " " * (indent + 6) + f"maxlen={most})")
        elif isinstance(x, bytearray):
            self._parts.append("bytearray(")
            self._show_bytes(bytes(x), repr(bytes(x)), indent + 10, allowance + 1, False)
            self._parts.append(")")
        elif isinstance(x, _Data):
            self._parts.append(type(x).__name__ + "(")
            x._dataclass_pretty(self, indent + len(type(x).__name__) + 1, allowance, level)
            self._parts.append(")")
        else:
            self._parts.append(text)

    # Dataclasses call it for each of their fields.
    def _show_field(self, name, value, indent, allowance, level, last):
        self._parts.append(name + "=")
        self._show(value, indent + len(name) + 1, allowance if last else 1, level + 1)
        if not last:
            self._parts.append(",\n" + " " * indent)

    def _show_dict(self, x, indent, allowance, level):
        self._parts.append("{")
        if self._step > 1:
            self._parts.append(" " * (self._step - 1))
        if len(x):
            self._show_pairs(self._ordered(list(x.items())), indent, allowance + 1, level)
        self._parts.append("}")

    def _show_pairs(self, pairs, indent, allowance, level):
        indent += self._step
        left = len(pairs)
        for key, value in pairs:
            left -= 1
            text = self._text(key, level + 1)
            self._parts.append(text + ": ")
            self._show(value, indent + len(text) + 2, allowance if not left else 1, level + 1)
            if left:
                self._parts.append(",\n" + " " * indent)

    def _show_items(self, items, indent, allowance, level):
        indent += self._step
        if self._step > 1:
            self._parts.append(" " * (self._step - 1))
        space = self._width - indent + 1
        room = space
        left = len(items)
        between = ""
        for item in items:
            left -= 1
            if not left:
                space -= allowance
                room -= allowance
            if self._compact:
                text = self._text(item, level + 1)
                size = len(text) + 2
                if room < size:
                    room = space
                    if between:
                        between = ",\n" + " " * indent
                if room >= size:
                    room -= size
                    self._parts.append(between + text)
                    between = ", "
                    continue
            self._parts.append(between)
            between = ",\n" + " " * indent
            self._show(item, indent, 1 if left else allowance, level + 1)

    def _show_str(self, x, text, indent, allowance, level):
        if level == 1:
            indent += 1
            allowance += 1
        space = self._width - indent
        chunks: list[str] = []
        lines = x.splitlines(True)
        for i in range(len(lines)):
            line = lines[i]
            is_last = i == len(lines) - 1
            if len(repr(line)) <= (space - allowance if is_last else space):
                chunks.append(repr(line))
                continue
            words = _words(line)
            current = ""
            for j in range(len(words)):
                room = space - allowance if is_last and j == len(words) - 1 else space
                if current and len(repr(current + words[j])) > room:
                    chunks.append(repr(current))
                    current = words[j]
                else:
                    current += words[j]
            if current:
                chunks.append(repr(current))
        if len(chunks) == 1:
            self._parts.append(text)
            return
        joined = ("\n" + " " * indent).join(chunks)
        self._parts.append("(" + joined + ")" if level == 1 else joined)

    def _show_bytes(self, x, text, indent, allowance, outermost):
        if len(x) <= 4:
            self._parts.append(text)
            return
        if outermost:
            indent += 1
            allowance += 1
        chunks: list[str] = []
        current = b""
        space = self._width - indent
        last = len(x) // 4 * 4
        for i in range(0, len(x), 4):
            part = x[i:i + 4]
            if i == last:
                space -= allowance
            if current and len(repr(current + part)) > space:
                chunks.append(repr(current))
                current = part
            else:
                current += part
        if current:
            chunks.append(repr(current))
        joined = ("\n" + " " * indent).join(chunks)
        self._parts.append("(" + joined + ")" if outermost else joined)


def _sorted_pairs(items):
    return sorted(items, key=lambda pair: pair[0])


def _set_text(x):
    return repr(x)


def _words(line):
    # Each with the space after it
    words: list[str] = []
    start = 0
    for i in range(1, len(line)):
        if line[i - 1].isspace() and not line[i].isspace():
            words.append(line[start:i])
            start = i
    words.append(line[start:])
    return words


def pformat(object, indent=1, width=80, depth=None, *, compact=False, sort_dicts=True, underscore_numbers=False):
    return PrettyPrinter(indent, width, depth, compact=compact, sort_dicts=sort_dicts,
                         underscore_numbers=underscore_numbers).pformat(object)


def pprint(object, stream=None, indent=1, width=80, depth=None, *, compact=False, sort_dicts=True, underscore_numbers=False):
    text = PrettyPrinter(indent, width, depth, compact=compact, sort_dicts=sort_dicts,
                         underscore_numbers=underscore_numbers).pformat(object)
    if stream is None:
        _sys.stdout.write(text + "\n")
    else:
        stream.write(text + "\n")


def pp(object, stream=None, indent=1, width=80, depth=None, *, compact=False, sort_dicts=False, underscore_numbers=False):
    pprint(object, stream, indent, width, depth, compact=compact, sort_dicts=sort_dicts, underscore_numbers=underscore_numbers)


def saferepr(object):
    return PrettyPrinter()._text(object, 1)


def isreadable(object):
    return PrettyPrinter().isreadable(object)


def isrecursive(object):
    return False
