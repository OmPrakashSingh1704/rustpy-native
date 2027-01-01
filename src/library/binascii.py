_LETTERS = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
_PAD = 61


class Error(ValueError):
    pass


class Incomplete(Exception):
    pass


def _places(letters):
    # The value of each byte, or -1.
    places = [-1] * 256
    for i in range(len(letters)):
        places[letters[i]] = i
    return places


_VALUES = _places(_LETTERS)


def _encode(data, letters):
    out = []
    size = len(data)
    for i in range(0, size - 2, 3):
        group = data[i] << 16 | data[i + 1] << 8 | data[i + 2]
        out.append(letters[group >> 18])
        out.append(letters[group >> 12 & 63])
        out.append(letters[group >> 6 & 63])
        out.append(letters[group & 63])
    rest = size % 3
    if rest == 1:
        last = data[size - 1]
        out.append(letters[last >> 2])
        out.append(letters[last << 4 & 63])
        out.append(_PAD)
        out.append(_PAD)
    elif rest == 2:
        last = data[size - 2] << 8 | data[size - 1]
        out.append(letters[last >> 10])
        out.append(letters[last >> 4 & 63])
        out.append(letters[last << 2 & 63])
        out.append(_PAD)
    return bytes(out)


def b2a_base64(data, /, *, newline=True):
    text = _encode(bytes(data), _LETTERS)
    return text + b"\n" if newline else text


def _ascii(data):
    if isinstance(data, str):
        if not data.isascii():
            raise ValueError("string argument should contain only ASCII characters")
        return data.encode()
    else:
        return bytes(data)


def _decode(data, strict):
    out = []
    bits = 0
    # How many letters there are, and how many pads since the last one.
    count = 0
    pads = 0
    done = False
    if strict and data[:1] == b"=":
        raise Error("Leading padding not allowed")
    for i in range(len(data)):
        code = data[i]
        if code == _PAD:
            if strict and count % 4 == 0:
                raise Error("Excess padding not allowed")
            pads += 1
            if count % 4 >= 2 and count % 4 + pads >= 4:
                if strict and i + 1 < len(data):
                    raise Error("Excess data after padding")
                done = True
                break
            continue
        value = _VALUES[code]
        if value < 0:
            if strict:
                raise Error("Only base64 data is allowed")
            continue
        if strict and pads > 0:
            raise Error("Discontinuous padding not allowed")
        pads = 0
        bits = (bits << 6 | value) & 0xFFFFFF
        place = count % 4
        if place == 1:
            out.append(bits >> 4 & 255)
        elif place == 2:
            out.append(bits >> 2 & 255)
        elif place == 3:
            out.append(bits & 255)
        count += 1
    if count % 4 != 0 and not done:
        if count % 4 == 1:
            raise Error(f"Invalid base64-encoded string: number of data characters ({count}) cannot be 1 more than a multiple of 4")
        raise Error("Incorrect padding")
    return bytes(out)


def a2b_base64(data, /, *, strict_mode=False):
    return _decode(_ascii(data), strict_mode)


def hexlify(data, sep="", bytes_per_sep=1):
    text = bytes(data).hex()
    mark = sep.decode() if isinstance(sep, bytes) else sep
    size = 2 * abs(bytes_per_sep)
    if mark == "" or size == 0:
        return text.encode()
    # Positive numbers count from the right.
    first = len(text) % size if bytes_per_sep > 0 else 0
    groups = [text[:first]] if first > 0 else []
    groups.extend([text[i:i + size] for i in range(first, len(text), size)])
    return mark.join(groups).encode()


def unhexlify(hexstr, /):
    text = _ascii(hexstr)
    if len(text) % 2 == 1:
        raise Error("Odd-length string")
    out = []
    high = 0
    for i in range(len(text)):
        code = text[i]
        if 48 <= code <= 57:
            value = code - 48
        elif 97 <= code <= 102:
            value = code - 87
        elif 65 <= code <= 70:
            value = code - 55
        else:
            raise Error("Non-hexadecimal digit found")
        if i % 2 == 0:
            high = value
        else:
            out.append(high * 16 + value)
    return bytes(out)


b2a_hex = hexlify
a2b_hex = unhexlify


def _crc_table():
    table = []
    for i in range(256):
        for _ in range(8):
            i = i >> 1 ^ 0xEDB88320 if i & 1 else i >> 1
        table.append(i)
    return table


_CRC = _crc_table()


def crc32(data, value=0, /):
    crc = value & 0xFFFFFFFF ^ 0xFFFFFFFF
    for byte in bytes(data):
        crc = _CRC[(crc ^ byte) & 255] ^ crc >> 8
    return crc ^ 0xFFFFFFFF
