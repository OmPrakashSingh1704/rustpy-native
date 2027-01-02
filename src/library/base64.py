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


_LETTERS85 = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz!#$%&()*+-;<=>?@^_`{|}~"
_ASCII85 = bytes([code for code in range(33, 118)])
_Z85 = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ.-:+=^!/*?&<>()[]{}@%$#"


def _encode85(data, letters, pad, folds):
    # Four bytes become five letters. A group of zeros or, with `folds`, spaces can
    # become one letter.
    out = []
    size = len(data)
    extra = -size % 4
    data += bytes(extra)
    for start in range(0, len(data), 4):
        number = data[start] << 24 | data[start + 1] << 16 | data[start + 2] << 8 | data[start + 3]
        if folds & 1 and number == 0:
            out.append(122)
        elif folds & 2 and number == 0x20202020:
            out.append(121)
        else:
            out.append(letters[number // 52200625])
            out.append(letters[number // 614125 % 85])
            out.append(letters[number // 7225 % 85])
            out.append(letters[number // 85 % 85])
            out.append(letters[number % 85])
    if extra and not pad:
        if folds & 1 and not any(data[-4:]):
            # Only a whole group of zeros can be one letter.
            out.pop()
            out.extend([letters[0]] * 5)
        del out[len(out) - extra:]
    return bytes(out)


def b85encode(b, pad=False):
    return _encode85(bytes(b), _LETTERS85, pad, 0)


def z85encode(s):
    return _encode85(bytes(s), _Z85, False, 0)


def _decode85(data, letters, name):
    places = binascii._places(letters)
    size = len(data)
    extra = -size % 5
    data += bytes([letters[84]]) * extra
    out = []
    for start in range(0, len(data), 5):
        number = 0
        for i in range(start, start + 5):
            value = places[data[i]]
            if value < 0:
                raise ValueError(f"bad {name} character at position {i}")
            number = number * 85 + value
        if number > 0xFFFFFFFF:
            raise ValueError(f"{name} overflow in hunk starting at byte {start}")
        out.append(number >> 24)
        out.append(number >> 16 & 255)
        out.append(number >> 8 & 255)
        out.append(number & 255)
    return bytes(out[:len(out) - extra])


def b85decode(b):
    return _decode85(_ascii(b), _LETTERS85, "base85")


def z85decode(s):
    return _decode85(_ascii(s), _Z85, "z85")


def a85encode(b, *, foldspaces=False, wrapcol=0, pad=False, adobe=False):
    text = _encode85(bytes(b), _ASCII85, pad, 3 if foldspaces else 1)
    if adobe:
        text = b"<~" + text
    if wrapcol:
        width = max(2 if adobe else 1, wrapcol)
        lines = [text[i:i + width] for i in range(0, len(text), width)]
        if adobe and len(lines[-1]) + 2 > width:
            lines.append(b"")
        text = b"\n".join(lines)
    return text + b"~>" if adobe else text


def a85decode(b, *, foldspaces=False, adobe=False, ignorechars=b" \t\n\r\x0b"):
    data = _ascii(b)
    if adobe:
        if not data.endswith(b"~>"):
            raise ValueError("Ascii85 encoded byte sequences must end with b'~>'")
        data = data[2:-2] if data.startswith(b"<~") else data[:-2]
    out = []
    number = 0
    count = 0
    for code in data + b"uuuu":
        if 33 <= code <= 117:
            number = number * 85 + code - 33
            count += 1
            if count == 5:
                if number > 0xFFFFFFFF:
                    raise ValueError("Ascii85 overflow")
                out.append(number >> 24)
                out.append(number >> 16 & 255)
                out.append(number >> 8 & 255)
                out.append(number & 255)
                number = 0
                count = 0
        elif code == 122:
            if count:
                raise ValueError("z inside Ascii85 5-tuple")
            out.extend([0] * 4)
        elif foldspaces and code == 121:
            if count:
                raise ValueError("y inside Ascii85 5-tuple")
            out.extend([32] * 4)
        elif code not in ignorechars:
            raise ValueError("Non-Ascii85 digit found: %c" % code)
    extra = 4 - count
    return bytes(out[:len(out) - extra] if extra else out)


def encode(input, output):
    while True:
        data = input.read(57)
        if not data:
            break
        output.write(binascii.b2a_base64(data))


def decode(input, output):
    while True:
        line = input.readline()
        if not line:
            break
        output.write(binascii.a2b_base64(line))
