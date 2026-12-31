from dataclasses import dataclass


class AreaError(ValueError):
    pass


@dataclass
class Report:
    size: int
    name: str


def check(value):
    if value < 0:
        raise AreaError(f"bad value {value}")
    return [v for v in range(value)]
