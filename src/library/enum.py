# The compiler writes the methods of enums, see `src/made_classes`.


class Enum:
    pass


class IntEnum(Enum):
    pass


class StrEnum(Enum):
    pass


class Flag(Enum):
    pass


class IntFlag(Flag):
    pass


def auto():
    pass


def unique():
    pass


def _different(values):
    for i in range(len(values)):
        for j in range(i):
            if values[i] == values[j]:
                raise NotImplementedError("members of an enum with the same value must have constants as values")
    return 0
