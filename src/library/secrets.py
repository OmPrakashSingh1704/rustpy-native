from base64 import urlsafe_b64encode as _encode
from os import urandom as _urandom
from random import SystemRandom

DEFAULT_ENTROPY = 32

_system = SystemRandom()


def randbits(k, /):
    return _system.getrandbits(k)


def choice(seq):
    return _system.choice(seq)


def randbelow(exclusive_upper_bound):
    if exclusive_upper_bound <= 0:
        raise ValueError("Upper bound must be positive.")
    return _system.randrange(exclusive_upper_bound)


def token_bytes(nbytes=None):
    return _urandom(DEFAULT_ENTROPY if nbytes is None else nbytes)


def token_hex(nbytes=None):
    return token_bytes(nbytes).hex()


def token_urlsafe(nbytes=None):
    return _encode(token_bytes(nbytes)).rstrip(b"=").decode("ascii")


def _same(a, b):
    # This takes as long for data that is different.
    if len(a) != len(b):
        return False
    found = 0
    for x, y in zip(a, b):
        found |= x ^ y
    return found == 0


def compare_digest(a, b, /):
    if isinstance(a, str) and isinstance(b, str):
        if not a.isascii() or not b.isascii():
            raise TypeError("comparing strings with non-ASCII characters is not supported")
        return _same(a.encode(), b.encode())
    if isinstance(a, str):
        raise TypeError("a bytes-like object is required, not 'str'")
    if isinstance(b, str):
        raise TypeError("a bytes-like object is required, not 'str'")
    return _same(bytes(a), bytes(b))
