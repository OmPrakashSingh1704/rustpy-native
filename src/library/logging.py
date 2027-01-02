import os as _os
import string as _string
import sys as _sys
import time as _time

CRITICAL = 50
FATAL = CRITICAL
ERROR = 40
WARNING = 30
WARN = WARNING
INFO = 20
DEBUG = 10
NOTSET = 0

BASIC_FORMAT = "%(levelname)s:%(name)s:%(message)s"

raiseExceptions = True

_START = _time.time()


class _State:
    def __init__(self):
        self.names = {50: "CRITICAL", 40: "ERROR", 30: "WARNING", 20: "INFO", 10: "DEBUG", 0: "NOTSET"}
        self.levels = {"CRITICAL": 50, "FATAL": 50, "ERROR": 40, "WARN": 30, "WARNING": 30, "INFO": 20, "DEBUG": 10, "NOTSET": 0}
        self.disabled = 0
        # Numbers of changes, so that loggers can keep what they found out
        self.round = 0


_state = _State()


def addLevelName(level, levelName):
    _state.names[level] = levelName
    _state.levels[levelName] = level


def getLevelName(level):
    if isinstance(level, int):
        return _state.names.get(level, f"Level {level}")
    return _state.levels.get(level, f"Level {level}")


def getLevelNamesMapping():
    return dict(_state.levels)


def _level_name(level):
    return _state.names.get(level, f"Level {level}")


def _check_level(level):
    if isinstance(level, int):
        return level
    if isinstance(level, str):
        if level not in _state.levels:
            raise ValueError(f"Unknown level: {level!r}")
        return _state.levels[level]
    raise TypeError(f"Level not an integer or a valid string: {level!r}")


class LogRecord:
    def __init__(self, name, level, pathname, lineno, msg, args, exc_info, func=None, sinfo=None):
        now = _time.time()
        self.name = name
        self.levelno = level
        self.levelname = _level_name(level)
        self.pathname = pathname
        self.filename = _os.path.basename(pathname)
        self.module = _os.path.splitext(self.filename)[0]
        self.lineno = lineno
        self.funcName = "" if func is None else func
        self.created = now
        self.msecs = float(int(now * 1000) % 1000)
        self.relativeCreated = (now - _START) * 1000
        self.thread = 0
        self.threadName = "MainThread"
        self.processName = "MainProcess"
        self.process = _os.getpid()
        self.taskName = None
        self.msg = str(msg)
        # The arguments have another type in every call, so they are only kept as a text,
        # and the message is made here. If that fails, whatever wants it gets the error.
        self._arguments = repr(args)
        self._failure: Exception | None = None
        self._text = self.msg
        if args:
            try:
                self._text = _filled(self.msg, args)
            except Exception as error:
                self._failure = error
        self.message = ""
        self.asctime = ""
        self.exc_info = None
        self.exc_text = ""
        self.stack_info = None
        # The attributes from `extra`
        self._extra: dict[str, str] = {}

    def getMessage(self):
        failure = self._failure
        if failure is not None:
            raise failure
        return self._text

    def _fields(self):
        fields = {
            "name": self.name, "levelno": self.levelno, "levelname": self.levelname, "pathname": self.pathname,
            "filename": self.filename, "module": self.module, "lineno": self.lineno, "funcName": self.funcName,
            "created": self.created, "msecs": self.msecs, "relativeCreated": self.relativeCreated, "thread": self.thread,
            "threadName": self.threadName, "processName": self.processName, "process": self.process, "message": self.message,
            "asctime": self.asctime,
        }
        for name, value in self._extra.items():
            fields[name] = value
        return fields

    def __repr__(self):
        return f'<LogRecord: {self.name}, {self.levelno}, {self.pathname}, {self.lineno}, "{self.msg}">'


_record_factory = LogRecord


def makeLogRecord(dict):
    record = LogRecord("", NOTSET, "", 0, "", (), None)
    for name, value in dict.items():
        text = str(value)
        if name == "msg":
            record.msg = text
        elif name == "name":
            record.name = text
        elif name == "levelname":
            record.levelname = text
        elif name == "levelno":
            record.levelno = int(text)
        elif name == "lineno":
            record.lineno = int(text)
        elif name == "pathname":
            record.pathname = text
        elif name == "funcName":
            record.funcName = text
        else:
            record._extra[name] = text
    return record


class Formatter:
    default_time_format = "%Y-%m-%d %H:%M:%S"
    default_msec_format = "%s,%03d"

    def __init__(self, fmt=None, datefmt=None, style="%", validate=True, *, defaults=None):
        if style not in ("%", "{", "$"):
            raise ValueError("Style must be one of: %,{,$")
        self._style_name = style
        if fmt is None:
            self._fmt = {"%": "%(message)s", "{": "{message}", "$": "${message}"}[style]
        else:
            self._fmt = str(fmt)
            if validate:
                self._validate()
        self.datefmt = datefmt
        self._defaults: dict[str, str] = {}
        if defaults is not None:
            for name, value in defaults.items():
                self._defaults[name] = str(value)
        self._local = True

    def _validate(self):
        style = self._style_name
        fmt = self._fmt
        if style == "%":
            at = fmt.find("%(")
            known = False
            while at >= 0:
                end = fmt.find(")", at)
                if end > 0 and fmt[at + 2:end].isidentifier():
                    known = True
                at = fmt.find("%(", at + 1)
        elif style == "{":
            known = "{" in fmt.replace("{{", "")
        else:
            known = "$" in fmt.replace("$$", "")
        if not known:
            if style == "%":
                raise ValueError(f"Invalid format '{fmt}' for '%' style")
            raise ValueError("invalid format: no fields")

    def usesTime(self):
        if self._style_name == "%":
            return "%(asctime)" in self._fmt
        if self._style_name == "{":
            return "{asctime" in self._fmt
        return "$asctime" in self._fmt or "${asctime}" in self._fmt

    def converter(self, seconds):
        return _time.localtime(seconds)

    def formatTime(self, record, datefmt=None):
        parts = self.converter(record.created)
        if datefmt:
            return _time.strftime(datefmt, parts)
        text = _time.strftime(self.default_time_format, parts)
        if self.default_msec_format:
            return self.default_msec_format % (text, int(record.msecs))
        return text

    def formatException(self, ei):
        return ei

    def formatStack(self, stack_info):
        return stack_info

    def formatMessage(self, record):
        fields = record._fields()
        for name, value in self._defaults.items():
            if name not in fields:
                fields[name] = value
        try:
            if self._style_name == "%":
                return self._fmt % fields
            if self._style_name == "{":
                return self._fmt.format_map(fields)
            return _string.Template(self._fmt).substitute(fields)
        except KeyError as error:
            raise ValueError(f"Formatting field not found in record: {error}") from None

    def format(self, record):
        record.message = record.getMessage()
        if self.usesTime():
            record.asctime = self.formatTime(record, self.datefmt)
        text = self.formatMessage(record)
        if record.exc_text:
            if text[-1:] != "\n":
                text += "\n"
            text += self.formatException(record.exc_text)
        return text


class BufferingFormatter:
    def __init__(self, linefmt=None):
        self.linefmt = Formatter() if linefmt is None else linefmt

    def formatHeader(self, records):
        return ""

    def formatFooter(self, records):
        return ""

    def format(self, records):
        text = ""
        if len(records) > 0:
            text += self.formatHeader(records)
            for record in records:
                text += self.linefmt.format(record)
            text += self.formatFooter(records)
        return text


class Filter:
    def __init__(self, name=""):
        self.name = name

    def filter(self, record):
        if not self.name or self.name == record.name:
            return True
        return record.name.startswith(self.name + ".")


# So that there is always an object of this class
_everything = Filter()


class Filterer:
    def __init__(self):
        self.filters: list[Filter] = []

    def addFilter(self, filter):
        if isinstance(filter, Filter):
            if filter not in self.filters:
                self.filters.append(filter)
        else:
            self.filters.append(_Calling(filter))

    def removeFilter(self, filter):
        if filter in self.filters:
            self.filters.remove(filter)

    def filter(self, record):
        for filter in self.filters:
            if not filter.filter(record):
                return False
        return True


# A function as a filter
class _Calling(Filter):
    def __init__(self, function):
        super().__init__()
        self._function = function

    def filter(self, record):
        return bool(self._function(record))


_default_formatter = Formatter()


class Handler(Filterer):
    def __init__(self, level=NOTSET):
        super().__init__()
        self.level = _check_level(level)
        self.formatter: Formatter | None = None
        self.name: str | None = None
        self._closed = False
        _all_handlers.append(self)

    def get_name(self):
        return self.name

    def set_name(self, name):
        self.name = name

    # There is only one thread.
    def createLock(self):
        pass

    def acquire(self):
        pass

    def release(self):
        pass

    def setLevel(self, level):
        self.level = _check_level(level)

    def setFormatter(self, fmt):
        self.formatter = fmt

    def format(self, record):
        formatter = self.formatter
        if formatter is None:
            return _default_formatter.format(record)
        return formatter.format(record)

    def emit(self, record):
        raise NotImplementedError("emit must be implemented by Handler subclasses")

    def handle(self, record):
        found = self.filter(record)
        if found:
            self.emit(record)
        return found

    def handleError(self, record):
        if raiseExceptions:
            error = _sys.exception()
            _sys.stderr.write("--- Logging error ---\n")
            if error is not None:
                _sys.stderr.write("".join(__error_lines(error, True, 9223372036854775807)))
            _sys.stderr.write(f"Message: {record.msg!r}\nArguments: {record._arguments}\n")

    def flush(self):
        pass

    def close(self):
        self._closed = True

    def _shown(self):
        return f"<{type(self).__name__} ({_level_name(self.level)})>"

    def __repr__(self):
        return self._shown()


_all_handlers: list[Handler] = []


class StreamHandler(Handler):
    terminator = "\n"

    def __init__(self, stream=None):
        super().__init__()
        self.stream = _sys.stderr if stream is None else stream

    def setStream(self, stream):
        old = self.stream
        if stream is old:
            return None
        self.flush()
        self.stream = stream
        return old

    def flush(self):
        self.stream.flush()

    def emit(self, record):
        try:
            text = self.format(record)
            self.stream.write(text + self.terminator)
            self.flush()
        except Exception:
            self.handleError(record)

    def __repr__(self):
        name = getattr(self.stream, "name")
        return f"<{type(self).__name__} {name} ({_level_name(self.level)})>"


class FileHandler(Handler):
    terminator = "\n"

    def __init__(self, filename, mode="a", encoding=None, delay=False, errors=None):
        super().__init__()
        self.baseFilename = _os.path.abspath(filename)
        self.mode = mode
        self.encoding = encoding
        self.errors = errors
        self.delay = delay
        self.stream = None
        if not delay:
            self.stream = self._open()

    def _open(self):
        if "b" in self.mode:
            raise ValueError("binary mode doesn't take an encoding argument")
        return open(self.baseFilename, self.mode, encoding=self.encoding, errors=self.errors)

    def flush(self):
        stream = self.stream
        if stream is not None:
            stream.flush()

    def close(self):
        stream = self.stream
        if stream is not None:
            stream.close()
            self.stream = None
        self._closed = True

    def emit(self, record):
        if self.stream is None and (self.mode != "w" or not self._closed):
            self.stream = self._open()
        stream = self.stream
        if stream is not None:
            try:
                text = self.format(record)
                stream.write(text + self.terminator)
                stream.flush()
            except Exception:
                self.handleError(record)

    def __repr__(self):
        return f"<{type(self).__name__} {self.baseFilename} ({_level_name(self.level)})>"


class NullHandler(Handler):
    def handle(self, record):
        return True

    def emit(self, record):
        pass


lastResort = StreamHandler()
lastResort.level = WARNING
_all_handlers.clear()


class Logger(Filterer):
    def __init__(self, name, level=NOTSET):
        super().__init__()
        self.name = name
        self.level = _check_level(level)
        self.parent: Logger | None = None
        self.propagate = True
        self.handlers: list[Handler] = []
        self.disabled = False
        self._round = -1
        self._effective = 0

    def setLevel(self, level):
        self.level = _check_level(level)
        _state.round += 1

    def getEffectiveLevel(self):
        if self._round != _state.round:
            self._effective = self._find_level()
            self._round = _state.round
        return self._effective

    def _find_level(self):
        logger = self
        while logger is not None:
            if logger.level:
                return logger.level
            logger = logger.parent
        return NOTSET

    def isEnabledFor(self, level):
        return not self.disabled and level > _state.disabled and level >= self.getEffectiveLevel()

    def getChild(self, suffix):
        if self.parent is not None:
            suffix = self.name + "." + suffix
        return getLogger(suffix)

    def getChildren(self):
        return {logger for logger in _loggers.values() if logger.parent is self}

    def debug(self, msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
        if self.isEnabledFor(DEBUG):
            self._log(DEBUG, msg, args, exc_info, extra)

    def info(self, msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
        if self.isEnabledFor(INFO):
            self._log(INFO, msg, args, exc_info, extra)

    def warning(self, msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
        if self.isEnabledFor(WARNING):
            self._log(WARNING, msg, args, exc_info, extra)

    def warn(self, msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
        if self.isEnabledFor(WARNING):
            self._log(WARNING, msg, args, exc_info, extra)

    def error(self, msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
        if self.isEnabledFor(ERROR):
            self._log(ERROR, msg, args, exc_info, extra)

    def exception(self, msg, *args, exc_info=True, stack_info=False, stacklevel=1, extra=None):
        if self.isEnabledFor(ERROR):
            self._log(ERROR, msg, args, exc_info, extra)

    def critical(self, msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
        if self.isEnabledFor(CRITICAL):
            self._log(CRITICAL, msg, args, exc_info, extra)

    def fatal(self, msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
        if self.isEnabledFor(CRITICAL):
            self._log(CRITICAL, msg, args, exc_info, extra)

    def log(self, level, msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
        if not isinstance(level, int):
            raise TypeError("level must be an integer")
        if self.isEnabledFor(level):
            self._log(level, msg, args, exc_info, extra)

    def _log(self, level, msg, args, exc_info, extra):
        record = LogRecord(self.name, level, __call_path(), __call_line(), str(msg), args, None, __call_function())
        if exc_info is not None:
            record.exc_text = _exception_text(exc_info)
        if extra is not None:
            for name, value in extra.items():
                if name in ("message", "asctime") or name in record._fields():
                    raise KeyError(f"Attempt to overwrite {name!r} in LogRecord")
                record._extra[name] = str(value)
        self.handle(record)

    def handle(self, record):
        if not self.disabled and self.filter(record):
            self.callHandlers(record)

    def addHandler(self, hdlr):
        if hdlr not in self.handlers:
            self.handlers.append(hdlr)

    def removeHandler(self, hdlr):
        if hdlr in self.handlers:
            self.handlers.remove(hdlr)

    def hasHandlers(self):
        logger = self
        while logger is not None:
            if logger.handlers:
                return True
            if not logger.propagate:
                break
            logger = logger.parent
        return False

    def callHandlers(self, record):
        found = 0
        logger = self
        while logger is not None:
            for handler in logger.handlers:
                found += 1
                if record.levelno >= handler.level:
                    handler.handle(record)
            if not logger.propagate:
                break
            logger = logger.parent
        if found == 0 and record.levelno >= lastResort.level:
            lastResort.handle(record)

    def __repr__(self):
        return f"<{type(self).__name__} {self.name} ({_level_name(self.getEffectiveLevel())})>"


class RootLogger(Logger):
    def __init__(self, level):
        super().__init__("root", level)


# "%s" % values, where one dict stands for its items
def _filled(msg, args):
    if len(args) == 1:
        first = args[0]
        if isinstance(first, dict):
            if first:
                return msg % first
    return msg % args


def _exception_text(exc_info):
    if isinstance(exc_info, BaseException):
        return _joined(exc_info)
    if isinstance(exc_info, tuple):
        if exc_info[1] is None:
            return "NoneType: None"
        return _joined(exc_info[1])
    if exc_info:
        error = __error_current()
        if error is None:
            return "NoneType: None"
        return _joined(error)
    return ""


def _joined(error):
    return "".join(__error_lines(error, True, 9223372036854775807)).removesuffix("\n")


root = RootLogger(WARNING)
_loggers: dict[str, Logger] = {}


def getLogger(name=None):
    if not name or name == "root":
        return root
    if name in _loggers:
        return _loggers[name]
    logger = Logger(name)
    _loggers[name] = logger
    parent = root
    at = name.rfind(".")
    while at > 0:
        if name[:at] in _loggers:
            parent = _loggers[name[:at]]
            break
        at = name.rfind(".", 0, at)
    logger.parent = parent
    # Loggers below it can already exist.
    for other in _loggers.values():
        if other.name.startswith(name + "."):
            above = other.parent
            if above is None or len(above.name) < len(name) or above is root:
                other.parent = logger
    _state.round += 1
    return logger


def getLoggerClass():
    return Logger


class LoggerAdapter:
    def __init__(self, logger, extra=None, merge_extra=False):
        self.logger = logger
        self.extra = extra
        self.merge_extra = merge_extra

    def process(self, msg, kwargs):
        return msg, kwargs

    def debug(self, msg, *args, exc_info=None):
        self.log(DEBUG, msg, *args, exc_info=exc_info)

    def info(self, msg, *args, exc_info=None):
        self.log(INFO, msg, *args, exc_info=exc_info)

    def warning(self, msg, *args, exc_info=None):
        self.log(WARNING, msg, *args, exc_info=exc_info)

    def error(self, msg, *args, exc_info=None):
        self.log(ERROR, msg, *args, exc_info=exc_info)

    def exception(self, msg, *args, exc_info=True):
        self.log(ERROR, msg, *args, exc_info=exc_info)

    def critical(self, msg, *args, exc_info=None):
        self.log(CRITICAL, msg, *args, exc_info=exc_info)

    def log(self, level, msg, *args, exc_info=None):
        if self.logger.isEnabledFor(level):
            text, _ = self.process(msg, {"extra": self.extra})
            self.logger._log(level, text, args, exc_info, self.extra)

    def isEnabledFor(self, level):
        return self.logger.isEnabledFor(level)

    def setLevel(self, level):
        self.logger.setLevel(level)

    def getEffectiveLevel(self):
        return self.logger.getEffectiveLevel()

    def hasHandlers(self):
        return self.logger.hasHandlers()

    @property
    def name(self):
        return self.logger.name

    def __repr__(self):
        return f"<{type(self).__name__} {self.logger.name} ({_level_name(self.logger.getEffectiveLevel())})>"


def basicConfig(*, filename=None, filemode="a", format=None, datefmt=None, style="%", level=None, stream=None,
                handlers=None, force=False, encoding=None, errors="backslashreplace"):
    if force:
        for handler in list(root.handlers):
            root.removeHandler(handler)
            handler.close()
    if root.handlers:
        return
    if stream is not None and filename is not None:
        raise ValueError("'stream' and 'filename' should not be specified together")
    if handlers is not None and (stream is not None or filename is not None):
        raise ValueError("'stream' or 'filename' should not be specified together with 'handlers'")
    chosen: list[Handler] = []
    if handlers is not None:
        for handler in handlers:
            chosen.append(handler)
    elif filename is not None:
        chosen.append(FileHandler(filename, filemode, encoding=encoding, errors=errors))
    else:
        chosen.append(StreamHandler(stream))
    if style not in ("%", "{", "$"):
        raise ValueError("Style must be one of: %,{,$")
    if format is None:
        text = {"%": BASIC_FORMAT, "{": "{levelname}:{name}:{message}", "$": "${levelname}:${name}:${message}"}[style]
    else:
        text = format
    formatter = Formatter(text, datefmt, style)
    for handler in chosen:
        if handler.formatter is None:
            handler.setFormatter(formatter)
        root.addHandler(handler)
    if level is not None:
        root.setLevel(level)


def _prepared():
    if not root.handlers:
        basicConfig()


def debug(msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
    _prepared()
    if root.isEnabledFor(DEBUG):
        root._log(DEBUG, msg, args, exc_info, extra)


def info(msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
    _prepared()
    if root.isEnabledFor(INFO):
        root._log(INFO, msg, args, exc_info, extra)


def warning(msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
    _prepared()
    if root.isEnabledFor(WARNING):
        root._log(WARNING, msg, args, exc_info, extra)


def warn(msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
    _prepared()
    if root.isEnabledFor(WARNING):
        root._log(WARNING, msg, args, exc_info, extra)


def error(msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
    _prepared()
    if root.isEnabledFor(ERROR):
        root._log(ERROR, msg, args, exc_info, extra)


def exception(msg, *args, exc_info=True, stack_info=False, stacklevel=1, extra=None):
    _prepared()
    if root.isEnabledFor(ERROR):
        root._log(ERROR, msg, args, exc_info, extra)


def critical(msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
    _prepared()
    if root.isEnabledFor(CRITICAL):
        root._log(CRITICAL, msg, args, exc_info, extra)


def fatal(msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
    _prepared()
    if root.isEnabledFor(CRITICAL):
        root._log(CRITICAL, msg, args, exc_info, extra)


def log(level, msg, *args, exc_info=None, stack_info=False, stacklevel=1, extra=None):
    _prepared()
    if root.isEnabledFor(level):
        root._log(level, msg, args, exc_info, extra)


def disable(level=CRITICAL):
    _state.disabled = _check_level(level)


def shutdown():
    for handler in reversed(_all_handlers):
        handler.flush()
        handler.close()


def getHandlerByName(name):
    for handler in _all_handlers:
        if handler.name == name:
            return handler
    return None


def getHandlerNames():
    return frozenset([handler.name for handler in _all_handlers if handler.name])
