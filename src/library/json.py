# What `loads` returns has the type `Json` of the compiler: a value that says
# itself whether it is a text, a number, a list and so on, see
# `src/semantic/typed.rs`. The runtime reads it. Writing is done here, because it
# must work for all types. For the usual ones, the runtime does it.


class JSONDecodeError(ValueError):
    def __init__(self, msg, doc, pos):
        start = doc.rfind("\n", 0, pos) + 1
        self.lineno = doc.count("\n", 0, pos) + 1
        self.colno = pos - start + 1
        super().__init__(f"{msg}: line {self.lineno} column {self.colno} (char {pos})")
        self.msg = msg
        self.doc = doc
        self.pos = pos


def _read(text):
    value = __json_read(text)
    if __json_problem_place() >= 0:
        raise JSONDecodeError(__json_problem(), text, __json_problem_place())
    return value


def _wrong_type(name):
    raise TypeError(f"the JSON object must be str, bytes or bytearray, not {name}")


def loads(s):
    if isinstance(s, str):
        if s.startswith("\ufeff"):
            raise JSONDecodeError("Unexpected UTF-8 BOM (decode using utf-8-sig)", s, 0)
        return _read(s)
    elif isinstance(s, bytes):
        return _read((s[3:] if s.startswith(b"\xef\xbb\xbf") else s).decode())
    else:
        _wrong_type(type(s).__name__)
        return _read("null")


def load(fp):
    return loads(fp.read())


class _Options:
    def __init__(self, skipkeys, ensure_ascii, allow_nan, indent, item_separator, key_separator, sort_keys):
        self.skipkeys = skipkeys
        self.ensure_ascii = ensure_ascii
        self.allow_nan = allow_nan
        self.is_split = indent is not None
        self.indent = "" if indent is None else indent
        self.item_separator = item_separator
        self.key_separator = key_separator
        self.sort_keys = sort_keys
        self.defaults = 0

    def newline(self, level):
        return "\n" + self.indent * level if self.is_split else ""


# With more, CPython has not enough stack.
_MOST_LEVELS = 2998


def _refuse(message):
    raise TypeError(message)


def _float(value, options):
    if value == value and value not in (float("inf"), float("-inf")):
        return repr(value)
    if not options.allow_nan:
        raise ValueError("Out of range float values are not JSON compliant: " + repr(value))
    return "NaN" if value != value else "Infinity" if value > 0 else "-Infinity"


def _key(key, options):
    if isinstance(key, str):
        return key
    elif key is None:
        return "null"
    elif isinstance(key, bool):
        return "true" if key else "false"
    elif isinstance(key, int):
        return str(int(key))
    elif isinstance(key, float):
        return _float(key, options)
    else:
        if not options.skipkeys:
            _refuse("keys must be str, int, float, bool or None, not " + type(key).__name__)
        return None


def _write_list(value, level, options, default):
    if not value:
        __json_put("[]")
        return
    separator = "[" + options.newline(level + 1)
    later = options.item_separator + options.newline(level + 1)
    for item in value:
        __json_put(separator)
        separator = later
        _write(item, level + 1, options, default)
    __json_put(options.newline(level) + "]")


def _write_item(key, value, separator, level, options, default):
    name = _key(key, options)
    if name is None:
        return False
    __json_put(separator)
    __json_put_quoted(name, options.ensure_ascii)
    __json_put(options.key_separator)
    _write(value, level + 1, options, default)
    return True


def _write_dict(value, level, options, default):
    if not value:
        __json_put("{}")
        return
    __json_put("{" + options.newline(level + 1))
    separator = ""
    later = options.item_separator + options.newline(level + 1)
    if options.sort_keys:
        for key in sorted(value):
            if _write_item(key, value[key], separator, level, options, default):
                separator = later
    else:
        for key, item in value.items():
            if _write_item(key, item, separator, level, options, default):
                separator = later
    __json_put(options.newline(level) + "}")


def _write(value, level, options, default):
    if level > _MOST_LEVELS:
        raise RecursionError("maximum recursion depth exceeded while encoding a JSON object")
    if value is None:
        __json_put("null")
    elif isinstance(value, str):
        __json_put_quoted(value, options.ensure_ascii)
    elif isinstance(value, bool):
        __json_put("true" if value else "false")
    elif isinstance(value, int):
        __json_put_int(int(value))
    elif isinstance(value, float):
        if value - value == 0.0:
            __json_put_float(value)
        else:
            __json_put(_float(value, options))
    elif isinstance(value, (list, tuple)):
        _write_list(value, level, options, default)
    elif isinstance(value, dict):
        _write_dict(value, level, options, default)
    elif default is not None:
        # It can return its argument.
        options.defaults += 1
        if options.defaults > _MOST_LEVELS:
            raise ValueError("Circular reference detected")
        _write(default(value), level, options, default)
        options.defaults -= 1
    else:
        _refuse(f"Object of type {type(value).__name__} is not JSON serializable")


def _spaces(indent):
    if indent is None:
        return None
    elif isinstance(indent, str):
        return indent
    else:
        return " " * indent


def _is_circular(value):
    try:
        shown = repr(value)
    except RecursionError:
        return False
    return "[...]" in shown or "{...}" in shown


def dumps(obj, *, skipkeys=False, ensure_ascii=True, check_circular=True, allow_nan=True, indent=None, separators=None, default=None, sort_keys=False):
    spaces = _spaces(indent)
    if separators is None:
        item_separator, key_separator = ", " if spaces is None else ",", ": "
    else:
        item_separator, key_separator = separators
    options = _Options(skipkeys, ensure_ascii, allow_nan, spaces, item_separator, key_separator, sort_keys)
    __json_begin()
    try:
        if not __json_write([obj], item_separator, key_separator, options.indent, options.is_split, ensure_ascii, allow_nan, sort_keys):
            _write(obj, 0, options, default)
    except RecursionError:
        # In a browser, the stack can end before `_MOST_LEVELS`.
        if check_circular and _is_circular(obj):
            raise ValueError("Circular reference detected")
        raise
    finally:
        text = __json_result()
        __json_end()
    return text


def dump(obj, fp, *, skipkeys=False, ensure_ascii=True, check_circular=True, allow_nan=True, indent=None, separators=None, default=None, sort_keys=False):
    text = dumps(obj, skipkeys=skipkeys, ensure_ascii=ensure_ascii, check_circular=check_circular, allow_nan=allow_nan, indent=indent, separators=separators, default=default, sort_keys=sort_keys)
    fp.write(text)
