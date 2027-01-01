class _Suppress:
    def __init__(self, matches):
        self._matches = matches

    def __enter__(self):
        return None

    def __exit__(self, kind, error, trace):
        return error is not None and self._matches(error)


def suppress(*exceptions):
    # A function, so that it is compiled for the classes of each call.
    return _Suppress(lambda error: isinstance(error, exceptions))


class nullcontext:
    def __init__(self, enter_result=None):
        self.enter_result = enter_result

    def __enter__(self):
        return self.enter_result

    def __exit__(self, kind, error, trace):
        return None


class closing:
    def __init__(self, thing):
        self.thing = thing

    def __enter__(self):
        return self.thing

    def __exit__(self, kind, error, trace):
        self.thing.close()


class _Manager:
    def __init__(self, steps):
        self._steps = steps

    def __enter__(self):
        for value in self._steps:
            return value
        raise RuntimeError("generator didn't yield")

    def __exit__(self, kind, error, trace):
        if error is None:
            for _ in self._steps:
                raise RuntimeError("generator didn't stop")
            return False
        try:
            self._steps.throw(error)
        except StopIteration:
            return True
        except RuntimeError as changed:
            # A generator turns a StopIteration into this error.
            if isinstance(error, StopIteration) and str(changed) == "generator raised StopIteration":
                return False
            raise
        raise RuntimeError("generator didn't stop after throw()")


def contextmanager(func):
    def helper(*args, **kwds):
        return _Manager(func(*args, **kwds))

    return helper
