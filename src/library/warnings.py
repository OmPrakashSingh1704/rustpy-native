# What is shown goes to the standard error output, like in CPython. Of the functions
# around a warning, only the line that calls warn() is known: with a stacklevel above 1,
# no line is shown.

import re as _re
import sys as _sys
from os.path import basename as _basename


class WarningMessage:
    def __init__(self, message, category, filename, lineno, file=None, line=None, source=None):
        self.message: Warning = message
        self.category = category
        self.filename = filename
        self.lineno = lineno
        self.file: str | None = None
        self.line: str | None = line
        self.source: str | None = None
        self._category_name = category.__name__

    def __str__(self):
        return (f"{{message : {self.message!r}, category : {self._category_name!r}, filename : {self.filename!r}, "
                f"lineno : {self.lineno}, line : {self.line!r}}}")


# A filter: what to do, for which texts, classes, modules and lines
class _Filter:
    def __init__(self, action, message, category, module, lineno):
        self.action = action
        self.message = message
        self.category = category
        self.module = module
        self.lineno = lineno

    def fits(self, error, text, module, lineno):
        if self.lineno and self.lineno != lineno:
            return False
        if not isinstance(error, self.category):
            return False
        if self.message and not _re.match(self.message, text, _re.IGNORECASE):
            return False
        return not self.module or _re.match(self.module, module) is not None


class _State:
    def __init__(self):
        self.filters = [
            _Filter("default", "", DeprecationWarning, "__main__$", 0),
            _Filter("ignore", "", DeprecationWarning, "", 0),
            _Filter("ignore", "", PendingDeprecationWarning, "", 0),
            _Filter("ignore", "", ImportWarning, "", 0),
            _Filter("ignore", "", ResourceWarning, "", 0),
        ]
        # What has been shown
        self.seen: set[str] = set()
        self.records: list[list[WarningMessage]] = []


_state = _State()


def _check(action, lineno):
    if action not in ("default", "error", "ignore", "always", "all", "module", "once"):
        raise ValueError(f"invalid action: {action!r}")
    if lineno < 0:
        raise ValueError("lineno must be an int >= 0")


def _add(new, append):
    _state.seen.clear()
    if append:
        _state.filters.append(new)
    else:
        _state.filters.insert(0, new)


def simplefilter(action, category=Warning, lineno=0, append=False):
    _check(action, lineno)
    _add(_Filter(action, "", category, "", lineno), append)


def filterwarnings(action, message="", category=Warning, module="", lineno=0, append=False):
    _check(action, lineno)
    _add(_Filter(action, message, category, module + r"\Z" if module else "", lineno), append)


def resetwarnings():
    _state.seen.clear()
    _state.filters.clear()


class catch_warnings:
    def __init__(self, *, record=False, module=None, action=None, category=Warning, lineno=0, append=False):
        self._record = record
        self._action: str | None = action
        self._category = category
        self._lineno = lineno
        self._append = append
        self._filters = _state.filters

    def __enter__(self):
        self._filters = _state.filters
        _state.filters = self._filters.copy()
        _state.seen.clear()
        found: list[WarningMessage] = []
        if self._record:
            _state.records.append(found)
        action = self._action
        if action is not None:
            simplefilter(action, self._category, self._lineno, self._append)
        return found if self._record else None

    def __exit__(self, kind, error, trace):
        _state.filters = self._filters
        _state.seen.clear()
        if self._record:
            _state.records.pop()


def formatwarning(message, category, filename, lineno, line=None):
    return _formatted(str(message), category.__name__, filename, lineno, line)


def _formatted(text, name, filename, lineno, line):
    source = __source_line(filename, lineno) if line is None else line.strip()
    place = f"{filename}:{lineno}" if lineno else filename
    return f"{place}: {name}: {text}\n" + (f"  {source}\n" if source else "")


def showwarning(message, category, filename, lineno, file=None, line=None):
    text = _formatted(str(message), category.__name__, filename, lineno, line)
    if file is None:
        _sys.stderr.write(text)
    else:
        file.write(text)


def warn(message, category=None, stacklevel=1, source=None, *, skip_file_prefixes=()):
    filename = __call_path()
    lineno = __call_line() if stacklevel <= 1 else 0
    _warn(message, category, filename, lineno, __call_module())


def warn_explicit(message, category, filename, lineno, module=None, registry=None, module_globals=None, source=None):
    _warn(message, category, filename, lineno, (filename or "<unknown>") if module is None else module)


def _warn(message, category, filename, lineno, module):
    if isinstance(message, Warning):
        _emit(message, type(message), filename, lineno, module)
    elif category is None:
        _emit(UserWarning(message), UserWarning, filename, lineno, module)
    else:
        if not issubclass(category, Warning):
            raise TypeError(f"category must be a Warning subclass, not '{category.__name__}'")
        _emit(category(message), category, filename, lineno, module)


def _emit(error, category, filename, lineno, module):
    text = str(error)
    action = "default"
    for known in _state.filters:
        if known.fits(error, text, module, lineno):
            action = known.action
            break
    if action == "error":
        raise error
    if action == "ignore":
        return
    key = f"{category.__name__}\n{text}"
    if action == "default":
        key = f"{filename}\n{lineno}\n{key}"
    elif action == "module":
        key = f"{filename}\n{key}"
    if action not in ("always", "all"):
        if key in _state.seen:
            return
        _state.seen.add(key)
    if _state.records:
        _state.records[-1].append(WarningMessage(error, category, filename, lineno))
    else:
        showwarning(error, category, filename, lineno)
