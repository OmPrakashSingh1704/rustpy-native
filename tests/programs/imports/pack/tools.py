from . import inner
from .inner import deep


def helper(text):
    return text + "!" + deep.where()


def double(x):
    return x * 2
