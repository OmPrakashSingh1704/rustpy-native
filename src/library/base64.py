import binascii

_LETTERS = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"
_BASE32 = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"
_BASE32_HEX = b"0123456789ABCDEFGHIJKLMNOPQRSTUV"


def _ascii(data):
    if isinstance(data, str):
        if not data.isascii():
            raise ValueError("string argument should contain only ASCII characters")
        return data.encode()
    else:
        return bytes(data)


def b64encode(s, altchars=None):
    if altchars is None:
        return binascii.b2a_base64(s, newline=False)
    else:
        return binascii._encode(bytes(s), _LETTERS + bytes(altchars))


def b64decode(s, altchars=None, validate=False):
    data = _ascii(s)
    if altchars is not None:
        others = _ascii(altchars)
        data = data.replace(others[:1], b"+").replace(others[1:2], b"/")
    return binascii._decode(data, validate)


def standard_b64encode(s):
    return b64encode(s)


def standard_b64decode(s):
    return b64decode(s)


def urlsafe_b64encode(s):
    return binascii._encode(bytes(s), _LETTERS + b"-_")


def urlsafe_b64decode(s):
    return b64decode(_ascii(s).replace(b"-", b"+").replace(b"_", b"/"))


def encodebytes(s):
    data = bytes(s)
    return b"".join([binascii.b2a_base64(data[i:i + 57]) for i in range(0, len(data), 57)])


def decodebytes(s):
    return binascii.a2b_base64(bytes(s))


def _encode32(data, letters):
    out = []
    bits = 0
    count = 0
    for byte in data:
        bits = (bits << 8 | byte) & 0xFFFFF
        count += 8
        while count >= 5:
            count -= 5
            out.append(letters[bits >> count & 31])
    if count > 0:
        out.append(letters[bits << 5 - count & 31])
    while len(out) % 8 != 0:
        out.append(61)
    return bytes(out)


def _decode32(text, letters, casefold):
    data = _ascii(text)
    if len(data) % 8 != 0:
        raise binascii.Error("Incorrect padding")
    if casefold:
        data = data.upper()
    values = binascii._places(letters)
    size = len(data)
    data = data.rstrip(b"=")
    pads = size - len(data)
    out = []
    bits = 0
    count = 0
    for code in data:
        value = values[code]
        if value < 0:
            raise binascii.Error("Non-base32 digit found")
        bits = (bits << 5 | value) & 0xFFFFF
        count += 5
        if count >= 8:
            count -= 8
            out.append(bits >> count & 255)
    if pads not in (0, 1, 3, 4, 6):
        raise binascii.Error("Incorrect padding")
    return bytes(out)


def b32encode(s):
    return _encode32(bytes(s), _BASE32)


def b32decode(s, casefold=False, map01=None):
    data = _ascii(s)
    if map01 is not None:
        data = data.replace(b"0", b"O").replace(b"1", _ascii(map01))
    return _decode32(data, _BASE32, casefold)


def b32hexencode(s):
    return _encode32(bytes(s), _BASE32_HEX)


def b32hexdecode(s, casefold=False):
    return _decode32(s, _BASE32_HEX, casefold)


def b16encode(s):
    return bytes(s).hex().upper().encode()


def b16decode(s, casefold=False):
    data = _ascii(s)
    for code in data:
        if not (48 <= code <= 57 or 65 <= code <= 70 or casefold and 97 <= code <= 102):
            raise binascii.Error("Non-base16 digit found")
    return binascii.unhexlify(data)
