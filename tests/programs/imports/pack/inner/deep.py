from ..  import tools


def where():
    return "deep"


def use():
    return tools.double(1)


print("deep runs", use.__name__)
