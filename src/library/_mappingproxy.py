# What Pattern.groupindex returns, apart from `re` because each class takes time at the start.
class mappingproxy:
    def __init__(self, data):
        self._data = data

    def __getitem__(self, key):
        return self._data[key]

    def __contains__(self, key):
        return key in self._data

    def __len__(self):
        return len(self._data)

    def __iter__(self):
        return iter(self._data)

    def keys(self):
        return self._data.keys()

    def values(self):
        return self._data.values()

    def items(self):
        return self._data.items()

    def get(self, key, default=None, /):
        return self._data.get(key, default)

    def copy(self):
        return self._data.copy()

    def __eq__(self, other):
        if isinstance(other, mappingproxy):
            return self._data == other._data
        return self._data == other

    def __str__(self):
        return str(self._data)

    def __repr__(self):
        return f"mappingproxy({self._data!r})" if self._data else "{}"
