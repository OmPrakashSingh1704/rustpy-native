# The runtime does the work, see `src/runtime/hashes.rs`.

# The place in this list is the number of the algorithm.
_NAMES = ["md5", "sha1", "sha224", "sha256", "sha384", "sha512", "sha3_224", "sha3_256", "sha3_384", "sha3_512"]
_SIZES = [16, 20, 28, 32, 48, 64, 28, 32, 48, 64]
_BLOCKS = [64, 64, 64, 64, 128, 128, 144, 136, 104, 72]

algorithms_guaranteed = set(_NAMES)
algorithms_available = set(_NAMES)


class _Hash:
    def __init__(self, number, data):
        self._number = number
        self.name = _NAMES[number]
        self.digest_size = _SIZES[number]
        self.block_size = _BLOCKS[number]
        # What the whole blocks so far have led to, the data after them, and the
        # number of all bytes.
        self._state = b""
        self._rest = b""
        self._size = 0
        self.update(data)

    def update(self, data, /):
        if isinstance(data, str):
            raise TypeError("Strings must be encoded before hashing")
        else:
            self._add(bytes(data))

    def _add(self, data):
        self._size += len(data)
        if self._rest:
            data = self._rest + data
        whole = len(data) - len(data) % self.block_size
        if whole > 0:
            self._state = __hash_add(self._number, self._state, data[:whole])
            data = data[whole:]
        self._rest = data

    def digest(self):
        return __hash_end(self._number, self._state, self._rest, self._size)

    def hexdigest(self):
        return self.digest().hex()

    def copy(self):
        new = _Hash(self._number, b"")
        new._state = self._state
        new._rest = self._rest
        new._size = self._size
        return new


def new(name, data=b"", *, usedforsecurity=True):
    known = name.lower().replace("-", "")
    if known not in _NAMES:
        raise ValueError(f"unsupported hash type {name}")
    return _Hash(_NAMES.index(known), data)


def md5(string=b"", *, usedforsecurity=True):
    return _Hash(0, string)


def sha1(string=b"", *, usedforsecurity=True):
    return _Hash(1, string)


def sha224(string=b"", *, usedforsecurity=True):
    return _Hash(2, string)


def sha256(string=b"", *, usedforsecurity=True):
    return _Hash(3, string)


def sha384(string=b"", *, usedforsecurity=True):
    return _Hash(4, string)


def sha512(string=b"", *, usedforsecurity=True):
    return _Hash(5, string)


def sha3_224(data=b"", *, usedforsecurity=True):
    return _Hash(6, data)


def sha3_256(data=b"", *, usedforsecurity=True):
    return _Hash(7, data)


def sha3_384(data=b"", *, usedforsecurity=True):
    return _Hash(8, data)


def sha3_512(data=b"", *, usedforsecurity=True):
    return _Hash(9, data)


def file_digest(fileobj, digest, /):
    found = new(digest) if isinstance(digest, str) else digest()
    while True:
        part = fileobj.read(262144)
        if not part:
            return found
        found.update(part)


def pbkdf2_hmac(hash_name, password, salt, iterations, dklen=None):
    if iterations < 1:
        raise ValueError("iteration value must be great than 0.")
    start = new(hash_name)
    size = start.digest_size if dklen is None else dklen
    if size < 1:
        raise ValueError("key length must be greater than 0.")
    key = bytes(password)
    if len(key) > start.block_size:
        key = new(hash_name, key).digest()
    key += bytes(start.block_size - len(key))
    inner = new(hash_name, bytes([c ^ 0x36 for c in key]))
    outer = new(hash_name, bytes([c ^ 0x5C for c in key]))
    out = b""
    block = 0
    while len(out) < size:
        block += 1
        last = bytes(salt) + block.to_bytes(4, "big")
        total = 0
        for _ in range(iterations):
            first = inner.copy()
            first._add(last)
            second = outer.copy()
            second._add(first.digest())
            last = second.digest()
            total ^= int.from_bytes(last, "big")
        out += total.to_bytes(start.digest_size, "big")
    return out[:size]
