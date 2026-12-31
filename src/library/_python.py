# Values that go to and come from CPython, for `natrix build --module`. Objects of
# Python are numbers here. See `src/python.rs`.
def wrong(x, what):
    __python_wrong(x, what)


def slot(arguments, place):
    return __python_slot(arguments, place)


def kind(x):
    return __python_kind(x)


def take_int(x, what):
    return __python_int(x, what)


def take_float(x, what):
    return __python_float(x, what)


def take_bool(x, what):
    if __python_kind(x) != 2:
        __python_wrong(x, what)
    return x == __python_true()


def take_str(x, what):
    return __python_text(x, what)


def take_bytes(x, what):
    return __python_data(x, what)


def take_none(x, what):
    if __python_kind(x) != 1:
        __python_wrong(x, what)
    return None


def items(x, wanted, what):
    return __python_items(x, wanted, what)


def length(x):
    return __python_len(x)


def item(x, place):
    return __python_item(x, place)


# The type of `value` is known when this is compiled, so only one part is left.
def give(value):
    if value is None:
        return __python_new_none()
    if isinstance(value, bool):
        return __python_new_bool(value)
    if isinstance(value, int):
        return __python_new_int(value)
    if isinstance(value, float):
        return __python_new_float(value)
    if isinstance(value, str):
        return __python_new_text(value)
    if isinstance(value, bytes):
        return __python_new_data(value)
    if isinstance(value, list):
        return _give_list(value)
    if isinstance(value, tuple):
        return _give_tuple(value)
    if isinstance(value, dict):
        result = __python_new_dict()
        for key, item in value.items():
            __python_put_pair(result, give(key), give(item))
        return result
    if isinstance(value, set):
        return __python_new_set(_give_list(list(value)), False)
    if isinstance(value, frozenset):
        return __python_new_set(_give_list(list(value)), True)
    raise TypeError(f"a compiled module cannot give Python a value such as {value!r}")


def _give_list(value):
    result = __python_new_list(len(value))
    place = 0
    for item in value:
        __python_put(result, place, give(item))
        place += 1
    return result


def _give_tuple(value):
    result = __python_new_tuple(len(value))
    place = 0
    for item in value:
        __python_put(result, place, give(item))
        place += 1
    return result
