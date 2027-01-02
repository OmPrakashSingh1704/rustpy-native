import os
from enum import Enum as _Enum
from hashlib import md5 as _md5, sha1 as _sha1
from time import time_ns as _time_ns

RESERVED_NCS, RFC_4122, RESERVED_MICROSOFT, RESERVED_FUTURE = (
    "reserved for NCS compatibility", "specified in RFC 4122", "reserved for Microsoft compatibility",
    "reserved for future definition")


class SafeUUID(_Enum):
    safe = 0
    unsafe = -1
    unknown = None


def _from_hex(text):
    digits = text.replace("urn:", "").replace("uuid:", "").strip("{}").replace("-", "")
    if len(digits) != 32:
        raise ValueError("badly formed hexadecimal UUID string")
    return int(digits, 16)


def _from_fields(fields):
    parts = list(fields)
    if len(parts) != 6:
        raise ValueError("fields is not a 6-tuple")
    number = 0
    for i, (part, bits) in enumerate(zip(parts, (32, 16, 16, 8, 8, 48))):
        if not 0 <= part < 1 << bits:
            raise ValueError(f"field {i + 1} out of range (need a {bits}-bit value)")
        number = number << bits | part
    return number


# Where `int` is not an argument
def _number(data):
    return int.from_bytes(data, "big")


class UUID:
    def __init__(self, hex=None, bytes=None, bytes_le=None, fields=None, int=None, version=None, *, is_safe=SafeUUID.unknown):
        if [hex is None, bytes is None, bytes_le is None, fields is None, int is None].count(False) != 1:
            raise TypeError("one of the hex, bytes, bytes_le, fields, or int arguments must be given")
        number = 1 << 64
        if hex is not None:
            number = _from_hex(hex)
        elif bytes is not None:
            if len(bytes) != 16:
                raise ValueError("bytes is not a 16-char string")
            number = _number(bytes)
        elif bytes_le is not None:
            if len(bytes_le) != 16:
                raise ValueError("bytes_le is not a 16-char string")
            number = _number(_swapped(bytes_le))
        elif fields is not None:
            number = _from_fields(fields)
        elif int is not None:
            number = int
        if not 0 <= number < 1 << 128:
            raise ValueError("int is out of range (need a 128-bit value)")
        if version is not None:
            if not 1 <= version <= 5:
                raise ValueError("illegal version number")
            number = _with_version(number, version)
        self.int = number
        self.is_safe = is_safe

    @property
    def bytes(self):
        return self.int.to_bytes(16, "big")

    @property
    def bytes_le(self):
        return _swapped(self.bytes)

    @property
    def hex(self):
        return f"{self.int:032x}"

    @property
    def urn(self):
        return "urn:uuid:" + str(self)

    @property
    def fields(self):
        return (self.time_low, self.time_mid, self.time_hi_version, self.clock_seq_hi_variant, self.clock_seq_low, self.node)

    @property
    def time_low(self):
        return self.int >> 96

    @property
    def time_mid(self):
        return self.int >> 80 & 0xffff

    @property
    def time_hi_version(self):
        return self.int >> 64 & 0xffff

    @property
    def clock_seq_hi_variant(self):
        return self.int >> 56 & 0xff

    @property
    def clock_seq_low(self):
        return self.int >> 48 & 0xff

    @property
    def time(self):
        return (self.time_hi_version & 0x0fff) << 48 | self.time_mid << 32 | self.time_low

    @property
    def clock_seq(self):
        return (self.clock_seq_hi_variant & 0x3f) << 8 | self.clock_seq_low

    @property
    def node(self):
        return self.int & 0xffffffffffff

    @property
    def variant(self):
        bits = self.clock_seq_hi_variant >> 5
        if bits < 4:
            return RESERVED_NCS
        if bits < 6:
            return RFC_4122
        return RESERVED_MICROSOFT if bits == 6 else RESERVED_FUTURE

    @property
    def version(self):
        if self.variant == RFC_4122:
            return self.time_hi_version >> 12
        return None

    def __int__(self):
        return self.int

    def __str__(self):
        text = self.hex
        return f"{text[:8]}-{text[8:12]}-{text[12:16]}-{text[16:20]}-{text[20:]}"

    def __repr__(self):
        return f"UUID('{self}')"

    def __hash__(self):
        return hash(self.int)

    def __eq__(self, other):
        if isinstance(other, UUID):
            return self.int == other.int
        return NotImplemented

    def __lt__(self, other):
        if isinstance(other, UUID):
            return self.int < other.int
        return NotImplemented

    def __le__(self, other):
        if isinstance(other, UUID):
            return self.int <= other.int
        return NotImplemented

    def __gt__(self, other):
        if isinstance(other, UUID):
            return self.int > other.int
        return NotImplemented

    def __ge__(self, other):
        if isinstance(other, UUID):
            return self.int >= other.int
        return NotImplemented


def _swapped(data):
    return data[3::-1] + data[5:3:-1] + data[7:5:-1] + data[8:]


def _with_version(number, version):
    # The variant of RFC 4122, and the version
    number = number & ~(0xc000 << 48) | 0x8000 << 48
    return number & ~(0xf000 << 64) | version << 76


NAMESPACE_DNS = UUID("6ba7b810-9dad-11d1-80b4-00c04fd430c8")
NAMESPACE_URL = UUID("6ba7b811-9dad-11d1-80b4-00c04fd430c8")
NAMESPACE_OID = UUID("6ba7b812-9dad-11d1-80b4-00c04fd430c8")
NAMESPACE_X500 = UUID("6ba7b814-9dad-11d1-80b4-00c04fd430c8")


class _Clock:
    def __init__(self):
        self.node = 0
        self.last = 0


_clock = _Clock()


def getnode():
    # A random number, as RFC 4122 wants it if the address of the network is not known
    if not _clock.node:
        _clock.node = int.from_bytes(os.urandom(6), "big") | 1 << 40
    return _clock.node


def uuid1(node=None, clock_seq=None):
    # Since 15 October 1582, in steps of 100 nanoseconds
    now = _time_ns() // 100 + 0x01b21dd213814000
    if now <= _clock.last:
        now = _clock.last + 1
    _clock.last = now
    sequence = int.from_bytes(os.urandom(2), "big") & 0x3fff if clock_seq is None else clock_seq
    place = getnode() if node is None else node
    number = (now & 0xffffffff) << 96 | (now >> 32 & 0xffff) << 80 | (now >> 48 & 0x0fff) << 64
    return UUID(int=number | (sequence & 0x3fff) << 48 | place, version=1)


def _name(name):
    return name.encode() if isinstance(name, str) else name


def uuid3(namespace, name):
    return UUID(bytes=_md5(namespace.bytes + _name(name)).digest(), version=3)


def uuid4():
    return UUID(bytes=os.urandom(16), version=4)


def uuid5(namespace, name):
    return UUID(bytes=_sha1(namespace.bytes + _name(name)).digest()[:16], version=5)
