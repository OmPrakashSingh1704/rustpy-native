"""Finds the names that are closest to a text, also with typing errors.

    rustpy build --module matching.py
"""


def distance(a: str, b: str) -> int:
    """How many letters must be changed, added or removed to turn a into b."""
    before = list(range(len(b) + 1))
    for i in range(len(a)):
        row = [i + 1]
        for j in range(len(b)):
            changed = before[j] + (a[i] != b[j])
            row.append(min(before[j + 1] + 1, row[j] + 1, changed))
        before = row
    return before[-1]


def closest(text: str, names: list[str], count: int = 3) -> list[tuple[str, int]]:
    """The names with the smallest distance, and that distance."""
    if count < 1:
        raise ValueError("count must be at least 1")
    found = [(distance(text.lower(), name.lower()), name) for name in names]
    return [(name, score) for score, name in sorted(found)[:count]]
