# The runtime copies any value, see `src/runtime/copying.rs`.


class Error(Exception):
    pass


error = Error


def copy(x):
    # The list tells the runtime what kind of value it is.
    place = [x]
    __copy(place, False)
    return place[0]


def deepcopy(x, memo=None):
    place = [x]
    __copy(place, True)
    return place[0]
