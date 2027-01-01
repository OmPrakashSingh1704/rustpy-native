ascii_lowercase = "abcdefghijklmnopqrstuvwxyz"
ascii_uppercase = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
ascii_letters = ascii_lowercase + ascii_uppercase
digits = "0123456789"
hexdigits = "0123456789abcdefABCDEF"
octdigits = "01234567"
punctuation = "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~"
whitespace = " \t\n\r\v\f"
printable = digits + ascii_letters + punctuation + whitespace


def capwords(s, sep=None):
    if sep is None:
        return " ".join([word.capitalize() for word in s.split()])
    return sep.join([word.capitalize() for word in s.split(sep)])


class Template:
    def __init__(self, template):
        self.template = template

    def _parts(self):
        # Pairs of a text and the name after it. The third is how the name is written,
        # or "" if there is none, and "$" for one that is not valid.
        text = self.template
        parts = []
        start = 0
        while True:
            at = text.find("$", start)
            if at < 0:
                parts.append((text[start:], "", ""))
                return parts
            before = text[start:at]
            braces = text[at + 1:at + 2] == "{"
            first = at + 2 if braces else at + 1
            end = first
            while end < len(text) and (text[end] == "_" or text[end].isascii() and text[end].isalnum()):
                end += 1
            name = text[first:end]
            if text[at + 1:at + 2] == "$":
                parts.append((before + "$", "", ""))
                start = at + 2
            elif name == "" or name[0].isdigit() or braces and text[end:end + 1] != "}":
                parts.append((before, str(at), "$"))
                start = at + 1
            else:
                start = end + 1 if braces else end
                parts.append((before, name, text[at:start]))

    def _invalid(self, at):
        before = self.template[:at]
        line = before.count("\n") + 1
        column = at - before.rfind("\n")
        raise ValueError(f"Invalid placeholder in string: line {line}, col {column}")

    def is_valid(self):
        return all([written != "$" for _, _, written in self._parts()])

    def get_identifiers(self):
        names = []
        for _, name, written in self._parts():
            if len(written) > 1 and name not in names:
                names.append(name)
        return names

    def substitute(self, /, *mapping, **values):
        out = []
        for before, name, written in self._parts():
            out.append(before)
            if written == "$":
                self._invalid(int(name))
            elif written:
                if name in values:
                    out.append(str(values[name]))
                elif mapping:
                    out.append(str(mapping[0][name]))
                else:
                    raise KeyError(name)
        return "".join(out)

    def safe_substitute(self, /, *mapping, **values):
        out = []
        for before, name, written in self._parts():
            out.append(before)
            if written:
                if written != "$" and name in values:
                    out.append(str(values[name]))
                elif mapping and written != "$" and name in mapping[0]:
                    out.append(str(mapping[0][name]))
                else:
                    out.append(written)
        return "".join(out)
