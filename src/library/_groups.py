# Groups of exceptions, and what `except*` needs, see `src/parser/star.rs`.


class BaseExceptionGroup(BaseException):
    def __init__(self, message, exceptions, /):
        if not isinstance(message, str):
            raise TypeError(f"argument 1 must be str, not {type(message).__name__}")
        if not isinstance(exceptions, (list, tuple)):
            raise TypeError("second argument (exceptions) must be a sequence")
        found: list[BaseException] = []
        for error in exceptions:
            if not isinstance(error, BaseException):
                raise ValueError(f"Item {len(found)} of second argument (exceptions) is not an exception")
            found.append(error)
        if not found:
            raise ValueError("second argument (exceptions) must be a non-empty sequence")
        if isinstance(self, Exception):
            for error in found:
                if not isinstance(error, Exception):
                    raise TypeError("Cannot nest BaseExceptions in an ExceptionGroup")
        super().__init__(message, exceptions)
        self.message = message
        self.__group_list__ = found
        self._shown = repr(exceptions)

    @property
    def exceptions(self):
        return tuple(_members(self))

    def derive(self, excs, /):
        return _make_group(self.message, excs)

    def _take(self, kept):
        # A group like this one. None if nothing is left.
        if not kept:
            return None
        new = self.derive(kept)
        new.__traceback__ = self.__traceback__
        new.__cause__ = self.__cause__
        new.__context__ = self.__context__
        new.__suppress_context__ = self.__suppress_context__
        notes = self.__note_list__
        if notes is not None:
            for note in notes:
                new.add_note(note)
        return new

    def _divided(self, test):
        if test(self):
            return self, None
        kept: list[BaseException] = []
        rest: list[BaseException] = []
        for error in _members(self):
            if isinstance(error, BaseExceptionGroup):
                first, second = error._divided(test)
                if first is not None:
                    kept.append(first)
                if second is not None:
                    rest.append(second)
            elif test(error):
                kept.append(error)
            else:
                rest.append(error)
        if not rest:
            return self, None
        if not kept:
            return None, self
        return self._take(kept), self._take(rest)

    def split(self, condition, /):
        return self._divided(_test_of(condition))

    def subgroup(self, condition, /):
        return self._divided(_test_of(condition))[0]

    def __str__(self):
        count = len(_members(self))
        return f"{self.message} ({count} sub-exception{'s' if count != 1 else ''})"

    def __repr__(self):
        return f"{type(self).__name__}({self.message!r}, {self._shown})"


class ExceptionGroup(BaseExceptionGroup, Exception):
    pass


def _members(group):
    found = group.__group_list__
    if found is None:
        raise AttributeError("exceptions")
    return found


def _make_group(message, exceptions, /):
    for error in exceptions:
        if not isinstance(error, Exception):
            return BaseExceptionGroup(message, exceptions)
    return ExceptionGroup(message, exceptions)


def _test_of(condition):
    if isinstance(condition, tuple) or __is_class(condition):
        return lambda error: isinstance(error, condition)
    else:
        return condition


class _Star:
    def __init__(self, error):
        self._error = error
        self._rest: BaseException | None = error
        self.match: BaseException = error
        self._raised: list[BaseException] = []
        self._kept: list[BaseException] = []
        self._trace = error.__traceback__

    def take(self, test):
        rest = self._rest
        if rest is None:
            return False
        if isinstance(rest, BaseExceptionGroup):
            found, left = rest._divided(lambda error: not isinstance(error, BaseExceptionGroup) and test(error))
            self._rest = left
            if found is None:
                return False
            self.match = found
        else:
            if not test(rest):
                return False
            self._rest = None
            self.match = _make_group("", (rest,))
        self._trace = self.match.__traceback__
        return True

    def start(self, error):
        # Raising it has changed these.
        error.__traceback__ = self._trace
        error.__context__ = self._error.__context__

    def add(self, error):
        if error is self.match:
            self._kept.append(error)
        else:
            self._raised.append(error)

    def finish(self):
        # What is raised in the end, or None
        rest = self._rest
        error = self._error
        if not isinstance(error, BaseExceptionGroup):
            for raised in self._raised + self._kept:
                return raised
            return rest
        if rest is not None:
            self._kept.append(rest)
        wanted: list[BaseException] = []
        for group in self._kept:
            _add_leaves(group, wanted)
        left = error._divided(lambda error: _is_one_of(error, wanted))[0] if wanted else None
        if not self._raised:
            return left
        if left is not None:
            self._raised.append(left)
        if len(self._raised) == 1:
            return self._raised[0]
        return _make_group("", self._raised)


def _add_leaves(error, found):
    if isinstance(error, BaseExceptionGroup):
        for member in _members(error):
            _add_leaves(member, found)
    else:
        found.append(error)


def _is_one_of(error, wanted):
    for other in wanted:
        if error is other:
            return True
    return False
