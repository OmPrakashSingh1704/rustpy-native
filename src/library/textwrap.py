_SPACES = "\t\n\v\f\r "


def _is_word(c):
    return c == "_" or c.isalnum()


def _is_letter(c):
    return _is_word(c) and not c.isdecimal()


def _two_letters(text):
    # Such as "ab", and also "a-b".
    return len(text) > 1 and _is_letter(text[0]) and (_is_letter(text[1]) or text[1] == "-" and len(text) > 2 and _is_letter(text[2]))


def _pieces(word):
    # Parts of a word between which a line can end: after the hyphen in "well-known",
    # and around a dash such as "--".
    parts = []
    start = 0
    at = 0
    size = len(word)
    while at < size:
        if word[at] != "-":
            at += 1
            continue
        end = at
        while end < size and word[end] == "-":
            end += 1
        if end - at > 1:
            # A dash only counts between words, not in front of an option.
            if at > start and end < size and (_is_word(word[at - 1]) or word[at - 1] in "!\"'&.,?") and _is_word(word[end]):
                parts.append(word[start:at])
                parts.append(word[at:end])
                start = end
        elif _two_letters(word[max(at - 3, 0):at][::-1]) and _two_letters(word[end:end + 3]):
            parts.append(word[start:end])
            start = end
        at = end
    if start < size:
        parts.append(word[start:])
    return parts


class TextWrapper:
    def __init__(
        self,
        width=70,
        initial_indent="",
        subsequent_indent="",
        expand_tabs=True,
        replace_whitespace=True,
        fix_sentence_endings=False,
        break_long_words=True,
        drop_whitespace=True,
        break_on_hyphens=True,
        tabsize=8,
        *,
        max_lines=None,
        placeholder=" [...]",
    ):
        self.width = width
        self.initial_indent = initial_indent
        self.subsequent_indent = subsequent_indent
        self.expand_tabs = expand_tabs
        self.replace_whitespace = replace_whitespace
        self.fix_sentence_endings = fix_sentence_endings
        self.break_long_words = break_long_words
        self.drop_whitespace = drop_whitespace
        self.break_on_hyphens = break_on_hyphens
        self.tabsize = tabsize
        self.max_lines = max_lines
        self.placeholder = placeholder

    def _chunks(self, text):
        # Words and the space between them, which alternate.
        if self.expand_tabs:
            text = text.expandtabs(self.tabsize)
        if self.replace_whitespace:
            text = "".join([" " if c in _SPACES else c for c in text])
        chunks = []
        start = 0
        while start < len(text):
            is_space = text[start] in _SPACES
            end = start
            while end < len(text) and (text[end] in _SPACES) == is_space:
                end += 1
            if is_space:
                chunks.append(text[start:end])
            elif self.break_on_hyphens:
                chunks.extend(_pieces(text[start:end]))
            else:
                chunks.append(text[start:end])
            start = end
        if self.fix_sentence_endings:
            for i in range(len(chunks) - 1):
                if chunks[i + 1] == " " and self._ends_sentence(chunks[i]):
                    chunks[i + 1] = "  "
        return chunks

    def _ends_sentence(self, word):
        if word[-1:] in ("'", '"'):
            word = word[:-1]
        return len(word) > 1 and word[-1] in ".!?" and "a" <= word[-2] <= "z"

    def wrap(self, text):
        if self.width <= 0:
            raise ValueError(f"invalid width {self.width!r} (must be > 0)")
        limit = self.max_lines
        if limit is not None:
            indent = self.subsequent_indent if limit > 1 else self.initial_indent
            if len(indent) + len(self.placeholder.lstrip()) > self.width:
                raise ValueError("placeholder too large for max width")
        chunks = self._chunks(text)
        lines = []
        at = 0
        while at < len(chunks):
            indent = self.subsequent_indent if lines else self.initial_indent
            room = self.width - len(indent)
            if self.drop_whitespace and lines and chunks[at].strip() == "":
                at += 1
            line = []
            used = 0
            while at < len(chunks) and used + len(chunks[at]) <= room:
                line.append(chunks[at])
                used += len(chunks[at])
                at += 1
            if at < len(chunks) and len(chunks[at]) > room:
                # It does not fit into any line.
                if self.break_long_words:
                    free = 1 if room < 1 else room - used
                    end = free
                    word = chunks[at]
                    if self.break_on_hyphens and len(word) > free:
                        hyphen = word.rfind("-", 0, free)
                        if hyphen > 0 and word[:hyphen].strip("-") != "":
                            end = hyphen + 1
                    line.append(word[:end])
                    used += len(word[:end])
                    chunks[at] = word[end:]
                elif not line:
                    line.append(chunks[at])
                    used += len(chunks[at])
                    at += 1
            if self.drop_whitespace and line and line[-1].strip() == "":
                used -= len(line.pop())
            if not line:
                continue
            rest = len(chunks) - at
            is_end = rest == 0 or self.drop_whitespace and rest == 1 and chunks[at].strip() == ""
            if limit is None or len(lines) + 1 < limit or is_end and used <= room:
                lines.append(indent + "".join(line))
                continue
            while line:
                if line[-1].strip() != "" and used + len(self.placeholder) <= room:
                    line.append(self.placeholder)
                    lines.append(indent + "".join(line))
                    return lines
                used -= len(line.pop())
            if lines:
                before = lines[-1].rstrip()
                if len(before) + len(self.placeholder) <= self.width:
                    lines[-1] = before + self.placeholder
                    return lines
            lines.append(indent + self.placeholder.lstrip())
            return lines
        return lines

    def fill(self, text):
        return "\n".join(self.wrap(text))


def wrap(text, width=70, **options):
    return TextWrapper(width, **options).wrap(text)


def fill(text, width=70, **options):
    return TextWrapper(width, **options).fill(text)


def shorten(text, width, **options):
    return TextWrapper(width, max_lines=1, **options).fill(" ".join(text.strip().split()))


def dedent(text):
    lines = text.split("\n")
    margin = ""
    found = False
    for line in lines:
        words = line.lstrip(" \t")
        if words == "":
            continue
        indent = line[:len(line) - len(words)]
        if not found:
            margin = indent
            found = True
        else:
            same = 0
            while same < min(len(margin), len(indent)) and margin[same] == indent[same]:
                same += 1
            margin = margin[:same]
    return "\n".join(["" if line.strip(" \t") == "" else line[len(margin):] for line in lines])


def indent(text, prefix, predicate=None):
    out = []
    for line in text.splitlines(True):
        if line.strip() != "" if predicate is None else predicate(line):
            out.append(prefix)
        out.append(line)
    return "".join(out)
