class AreaError(ValueError):
    pass


def check(value):
    if value < 0:
        raise AreaError(f"bad value {value}")
    return [v for v in range(value)]
