from heapq import nlargest as _nlargest
from typing import NamedTuple


class Match(NamedTuple):
    a: int
    b: int
    size: int


def _ratio(matches, length):
    return 2.0 * matches / length if length else 1.0


class SequenceMatcher:
    def __init__(self, isjunk=None, a="", b="", autojunk=True):
        self.isjunk = isjunk
        self.autojunk = autojunk
        self.a = a
        self.b = b
        self._index()

    def set_seqs(self, a, b):
        self.a = a
        self.b = b
        self._index()

    def set_seq1(self, a):
        self.a = a
        self._forget()

    def set_seq2(self, b):
        self.b = b
        self._index()

    def _forget(self):
        self.matching_blocks: list[Match] = []
        self.opcodes: list[tuple[str, int, int, int, int]] = []
        self._known = False

    def _index(self):
        # Where each item of b is, without junk and items that occur very often
        self._forget()
        self.b2j = {item: [0] for item in self.b}
        for item in self.b2j:
            self.b2j[item].clear()
        for i, item in enumerate(self.b):
            self.b2j[item].append(i)
        self.bjunk = set()
        self.bpopular = set()
        isjunk = self.isjunk
        if isjunk is not None:
            for item in self.b2j:
                if isjunk(item):
                    self.bjunk.add(item)
            for item in self.bjunk:
                del self.b2j[item]
        count = len(self.b)
        if self.autojunk and count >= 200:
            for item, places in self.b2j.items():
                if len(places) > count // 100 + 1:
                    self.bpopular.add(item)
            for item in self.bpopular:
                del self.b2j[item]

    def find_longest_match(self, alo=0, ahi=None, blo=0, bhi=None):
        end = len(self.a) if ahi is None else ahi
        other_end = len(self.b) if bhi is None else bhi
        return Match(*self._longest(alo, end, blo, other_end))

    def _longest(self, alo, ahi, blo, bhi):
        a, b = self.a, self.b
        best_i, best_j, best = alo, blo, 0
        # How long the match is that ends at each place of b
        lengths: dict[int, int] = {}
        for i in range(alo, ahi):
            new: dict[int, int] = {}
            item = a[i]
            if item in self.b2j:
                for j in self.b2j[item]:
                    if j < blo:
                        continue
                    if j >= bhi:
                        break
                    size = lengths.get(j - 1, 0) + 1
                    new[j] = size
                    if size > best:
                        best_i, best_j, best = i - size + 1, j - size + 1, size
            lengths = new
        # First with items that occur often, then with junk
        for junk in (False, True):
            while best_i > alo and best_j > blo and (b[best_j - 1] in self.bjunk) == junk and a[best_i - 1] == b[best_j - 1]:
                best_i, best_j, best = best_i - 1, best_j - 1, best + 1
            while (best_i + best < ahi and best_j + best < bhi and (b[best_j + best] in self.bjunk) == junk
                   and a[best_i + best] == b[best_j + best]):
                best += 1
        return best_i, best_j, best

    def get_matching_blocks(self):
        if self._known:
            return self.matching_blocks
        found: list[tuple[int, int, int]] = []
        waiting = [(0, len(self.a), 0, len(self.b))]
        while waiting:
            alo, ahi, blo, bhi = waiting.pop()
            i, j, size = self._longest(alo, ahi, blo, bhi)
            if size:
                found.append((i, j, size))
                if alo < i and blo < j:
                    waiting.append((alo, i, blo, j))
                if i + size < ahi and j + size < bhi:
                    waiting.append((i + size, ahi, j + size, bhi))
        found.sort()
        # Blocks without a gap between them become one.
        blocks: list[Match] = []
        i, j, size = 0, 0, 0
        for next_i, next_j, next_size in found:
            if i + size == next_i and j + size == next_j:
                size += next_size
            else:
                if size:
                    blocks.append(Match(i, j, size))
                i, j, size = next_i, next_j, next_size
        if size:
            blocks.append(Match(i, j, size))
        blocks.append(Match(len(self.a), len(self.b), 0))
        self.matching_blocks = blocks
        self._known = True
        return blocks

    def get_opcodes(self):
        if self.opcodes:
            return self.opcodes
        i = j = 0
        found: list[tuple[str, int, int, int, int]] = []
        for block in self.get_matching_blocks():
            if i < block.a or j < block.b:
                tag = "insert" if i == block.a else "delete" if j == block.b else "replace"
                found.append((tag, i, block.a, j, block.b))
            i, j = block.a + block.size, block.b + block.size
            if block.size:
                found.append(("equal", block.a, i, block.b, j))
        self.opcodes = found
        return found

    def get_grouped_opcodes(self, n=3):
        codes = list(self.get_opcodes())
        if not codes:
            codes = [("equal", 0, 1, 0, 1)]
        tag, i1, i2, j1, j2 = codes[0]
        if tag == "equal":
            codes[0] = (tag, max(i1, i2 - n), i2, max(j1, j2 - n), j2)
        tag, i1, i2, j1, j2 = codes[-1]
        if tag == "equal":
            codes[-1] = (tag, i1, min(i2, i1 + n), j1, min(j2, j1 + n))
        group: list[tuple[str, int, int, int, int]] = []
        for tag, i1, i2, j1, j2 in codes:
            if tag == "equal" and i2 - i1 > 2 * n:
                group.append((tag, i1, min(i2, i1 + n), j1, min(j2, j1 + n)))
                yield group
                group = []
                i1, j1 = max(i1, i2 - n), max(j1, j2 - n)
            group.append((tag, i1, i2, j1, j2))
        if group and not (len(group) == 1 and group[0][0] == "equal"):
            yield group

    def ratio(self):
        return _ratio(sum([block.size for block in self.get_matching_blocks()]), len(self.a) + len(self.b))

    def quick_ratio(self):
        left = {item: 0 for item in self.b}
        for item in self.b:
            left[item] += 1
        matches = 0
        for item in self.a:
            if left.get(item, 0) > 0:
                left[item] -= 1
                matches += 1
        return _ratio(matches, len(self.a) + len(self.b))

    def real_quick_ratio(self):
        return _ratio(min(len(self.a), len(self.b)), len(self.a) + len(self.b))


def get_close_matches(word, possibilities, n=3, cutoff=0.6):
    if not n > 0:
        raise ValueError(f"n must be > 0: {n!r}")
    if not 0.0 <= cutoff <= 1.0:
        raise ValueError(f"cutoff must be in [0.0, 1.0]: {cutoff!r}")
    found = []
    for x in possibilities:
        matcher = SequenceMatcher(None, x, word)
        if matcher.real_quick_ratio() >= cutoff and matcher.quick_ratio() >= cutoff:
            ratio = matcher.ratio()
            if ratio >= cutoff:
                found.append((ratio, x))
    return [x for _, x in _nlargest(n, found)]


def IS_LINE_JUNK(line, pat=None):
    text = line.strip()
    return text == "" or text == "#"


def IS_CHARACTER_JUNK(ch, ws=" \t"):
    return ch in ws


# The lines that lead from one text to another
class Differ:
    def __init__(self, linejunk=None, charjunk=None):
        self.linejunk = linejunk
        self.charjunk = charjunk

    def compare(self, a, b):
        out: list[str] = []
        for tag, alo, ahi, blo, bhi in SequenceMatcher(self.linejunk, a, b).get_opcodes():
            if tag == "replace":
                self._replace(a, alo, ahi, b, blo, bhi, out)
            elif tag == "delete":
                _dump("-", a, alo, ahi, out)
            elif tag == "insert":
                _dump("+", b, blo, bhi, out)
            else:
                _dump(" ", a, alo, ahi, out)
        return iter(out)

    def _replace(self, a, alo, ahi, b, blo, bhi, out):
        # Looks for the two lines that are most like each other.
        best = 0.74
        best_i, best_j = -1, -1
        for j in range(blo, bhi):
            matcher = SequenceMatcher(self.charjunk, "", b[j])
            for i in range(alo, ahi):
                if a[i] == b[j]:
                    continue
                matcher.set_seq1(a[i])
                if matcher.real_quick_ratio() > best and matcher.quick_ratio() > best and matcher.ratio() > best:
                    best, best_i, best_j = matcher.ratio(), i, j
        if best < 0.75:
            if bhi - blo < ahi - alo:
                _dump("+", b, blo, bhi, out)
                _dump("-", a, alo, ahi, out)
            else:
                _dump("-", a, alo, ahi, out)
                _dump("+", b, blo, bhi, out)
            return
        self._around(a, alo, best_i, b, blo, best_j, out)
        line, other = a[best_i], b[best_j]
        marks, other_marks = "", ""
        for tag, i1, i2, j1, j2 in SequenceMatcher(self.charjunk, line, other).get_opcodes():
            if tag == "replace":
                marks += "^" * (i2 - i1)
                other_marks += "^" * (j2 - j1)
            elif tag == "delete":
                marks += "-" * (i2 - i1)
            elif tag == "insert":
                other_marks += "+" * (j2 - j1)
            else:
                marks += " " * (i2 - i1)
                other_marks += " " * (j2 - j1)
        _marked("-", line, marks, out)
        _marked("+", other, other_marks, out)
        self._around(a, best_i + 1, ahi, b, best_j + 1, bhi, out)

    def _around(self, a, alo, ahi, b, blo, bhi, out):
        if alo < ahi:
            if blo < bhi:
                self._replace(a, alo, ahi, b, blo, bhi, out)
            else:
                _dump("-", a, alo, ahi, out)
        elif blo < bhi:
            _dump("+", b, blo, bhi, out)


def _dump(tag, lines, low, high, out):
    for i in range(low, high):
        out.append(tag + " " + lines[i])


def _marked(tag, line, marks, out):
    out.append(tag + " " + line)
    # Tabs stay, so that the marks are below their letters.
    text = "".join([letter if mark == " " and letter.isspace() else mark for letter, mark in zip(line, marks)]).rstrip()
    if text:
        out.append("? " + text + "\n")


def ndiff(a, b, linejunk=None, charjunk=IS_CHARACTER_JUNK):
    return Differ(linejunk, charjunk).compare(a, b)


def restore(delta, which):
    if which not in (1, 2):
        raise ValueError(f"unknown delta choice (must be 1 or 2): {which!r}")
    wanted = "- " if which == 1 else "+ "
    for line in delta:
        if line[:2] in ("  ", wanted):
            yield line[2:]


def _lines(start, stop):
    # As `diff` writes places
    length = stop - start
    if length == 1:
        return str(start + 1)
    return f"{start if not length else start + 1},{length}"


def unified_diff(a, b, fromfile="", tofile="", fromfiledate="", tofiledate="", n=3, lineterm="\n"):
    started = False
    for group in SequenceMatcher(None, a, b).get_grouped_opcodes(n):
        if not started:
            started = True
            yield "--- " + fromfile + ("\t" + fromfiledate if fromfiledate else "") + lineterm
            yield "+++ " + tofile + ("\t" + tofiledate if tofiledate else "") + lineterm
        first, last = group[0], group[-1]
        yield f"@@ -{_lines(first[1], last[2])} +{_lines(first[3], last[4])} @@{lineterm}"
        for tag, i1, i2, j1, j2 in group:
            if tag == "equal":
                for line in a[i1:i2]:
                    yield " " + line
                continue
            if tag in ("replace", "delete"):
                for line in a[i1:i2]:
                    yield "-" + line
            if tag in ("replace", "insert"):
                for line in b[j1:j2]:
                    yield "+" + line


def _first_last(start, stop):
    if stop - start <= 1:
        return str(start + 1 if stop > start else start)
    return f"{start + 1},{stop}"


def context_diff(a, b, fromfile="", tofile="", fromfiledate="", tofiledate="", n=3, lineterm="\n"):
    marks = {"insert": "+ ", "delete": "- ", "replace": "! ", "equal": "  "}
    started = False
    for group in SequenceMatcher(None, a, b).get_grouped_opcodes(n):
        if not started:
            started = True
            yield "*** " + fromfile + ("\t" + fromfiledate if fromfiledate else "") + lineterm
            yield "--- " + tofile + ("\t" + tofiledate if tofiledate else "") + lineterm
        first, last = group[0], group[-1]
        yield "***************" + lineterm
        yield f"*** {_first_last(first[1], last[2])} ****{lineterm}"
        tags = [code[0] for code in group]
        if "replace" in tags or "delete" in tags:
            for tag, i1, i2, _, _ in group:
                if tag != "insert":
                    for line in a[i1:i2]:
                        yield marks[tag] + line
        yield f"--- {_first_last(first[3], last[4])} ----{lineterm}"
        if "replace" in tags or "insert" in tags:
            for tag, _, _, j1, j2 in group:
                if tag != "delete":
                    for line in b[j1:j2]:
                        yield marks[tag] + line
