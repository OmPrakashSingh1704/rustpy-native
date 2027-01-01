QUOTE_MINIMAL = 0
QUOTE_ALL = 1
QUOTE_NONNUMERIC = 2
QUOTE_NONE = 3
QUOTE_STRINGS = 4
QUOTE_NOTNULL = 5


class Error(Exception):
    pass


class _Format:
    # A dialect with the options that change it.
    def __init__(
        self,
        dialect="excel",
        delimiter=None,
        quotechar='"',
        escapechar=None,
        doublequote=True,
        skipinitialspace=False,
        lineterminator=None,
        quoting=None,
        strict=False,
    ):
        if dialect not in ("excel", "excel-tab", "unix"):
            raise Error("unknown dialect")
        if delimiter is None:
            delimiter = "\t" if dialect == "excel-tab" else ","
        if lineterminator is None:
            lineterminator = "\n" if dialect == "unix" else "\r\n"
        if quoting is None:
            quoting = QUOTE_ALL if dialect == "unix" else QUOTE_MINIMAL
        if len(delimiter) != 1:
            raise TypeError('"delimiter" must be a 1-character string')
        # Empty if there is none.
        self.quotechar = "" if quotechar is None else quotechar
        self.escapechar = "" if escapechar is None else escapechar
        if len(self.quotechar) > 1:
            raise TypeError('"quotechar" must be a 1-character string')
        if len(self.escapechar) > 1:
            raise TypeError('"escapechar" must be a 1-character string')
        if quoting < 0 or quoting > 5:
            raise TypeError('bad "quoting" value')
        if quoting != QUOTE_NONE and self.quotechar == "":
            raise TypeError("quotechar must be set if quoting enabled")
        self.delimiter = delimiter
        self.doublequote = doublequote
        self.skipinitialspace = skipinitialspace
        self.lineterminator = lineterminator
        self.quoting = quoting
        self.strict = strict


def list_dialects():
    return ["excel", "excel-tab", "unix"]


_limit = 131072


def field_size_limit(new_limit=-1):
    global _limit
    old = _limit
    if new_limit >= 0:
        _limit = new_limit
    return old


# What the reader has seen last.
_START = 0
_IN_FIELD = 1
_IN_QUOTES = 2
_AFTER_QUOTE = 3
_ESCAPED = 4
_ESCAPED_IN_QUOTES = 5
_LINE_END = 6
_ESCAPED_END = 7
_SKIPPED_SPACE = 8


def _each(lines):
    for line in lines:
        yield line


class _Reader:
    def __init__(self, lines, dialect):
        self._lines = _each(lines)
        self.dialect = dialect
        self.line_num = 0

    def __iter__(self):
        return self

    def __next__(self):
        dialect = self.dialect
        delimiter = dialect.delimiter
        quote = dialect.quotechar if dialect.quoting != QUOTE_NONE else ""
        escape = dialect.escapechar
        row = []
        field = []
        state = _START
        is_new = True
        while True:
            line = next(self._lines, None)
            if line is None:
                # The end is only an error in strict mode.
                if not is_new and (field or state == _IN_QUOTES):
                    if dialect.strict:
                        raise Error("unexpected end of data")
                    row.append("".join(field))
                    return row
                raise StopIteration
            self.line_num += 1
            is_new = False
            for c in line:
                if state == _LINE_END:
                    if c in "\r\n":
                        continue
                    raise Error("new-line character seen in unquoted field - do you need to open the file with newline=''?")
                if state == _ESCAPED:
                    field.append(c)
                    state = _ESCAPED_END if c == "\n" else _IN_FIELD
                elif state == _ESCAPED_IN_QUOTES:
                    field.append(c)
                    state = _IN_QUOTES
                elif state == _IN_QUOTES:
                    if c == escape:
                        state = _ESCAPED_IN_QUOTES
                    elif c == quote:
                        state = _AFTER_QUOTE if dialect.doublequote else _IN_FIELD
                    else:
                        field.append(c)
                elif state == _AFTER_QUOTE and c == quote:
                    field.append(c)
                    state = _IN_QUOTES
                elif c == "\n" or c == "\r":
                    if state != _START or row:
                        row.append("".join(field))
                        field = []
                    state = _LINE_END
                elif c == delimiter:
                    row.append("".join(field))
                    field = []
                    state = _START
                elif state in (_START, _SKIPPED_SPACE) and c == quote:
                    state = _IN_QUOTES
                elif state == _AFTER_QUOTE:
                    if dialect.strict:
                        raise Error(f"'{delimiter}' expected after '{quote}'")
                    field.append(c)
                    state = _IN_FIELD
                elif c == escape:
                    state = _ESCAPED
                elif state in (_START, _SKIPPED_SPACE) and c == " " and dialect.skipinitialspace:
                    state = _SKIPPED_SPACE
                else:
                    field.append(c)
                    if state != _ESCAPED_END:
                        state = _IN_FIELD
                if len(field) > _limit:
                    raise Error(f"field larger than field limit ({_limit})")
            if state == _ESCAPED or state == _ESCAPED_IN_QUOTES:
                # An escaped end of the line is part of the field.
                field.append("\n")
                state = _IN_FIELD if state == _ESCAPED else _IN_QUOTES
                continue
            if state == _IN_QUOTES or state == _ESCAPED_END:
                continue
            if state != _LINE_END and (state != _START or row):
                row.append("".join(field))
            return row


def reader(
    csvfile,
    /,
    dialect="excel",
    *,
    delimiter=None,
    quotechar='"',
    escapechar=None,
    doublequote=True,
    skipinitialspace=False,
    lineterminator=None,
    quoting=None,
    strict=False,
):
    return _Reader(csvfile, _Format(dialect, delimiter, quotechar, escapechar, doublequote, skipinitialspace, lineterminator, quoting, strict))


class _Writer:
    def __init__(self, file, dialect):
        self._file = file
        self.dialect = dialect

    def _field(self, text, is_quoted, is_only):
        dialect = self.dialect
        quote = dialect.quotechar
        escape = dialect.escapechar
        out = []
        for c in text:
            if c == dialect.delimiter or c == escape or c == quote or c in "\r\n" or c in dialect.lineterminator:
                needs_escape = False
                if dialect.quoting == QUOTE_NONE:
                    needs_escape = True
                elif c == quote:
                    if dialect.doublequote:
                        out.append(quote)
                        is_quoted = True
                    else:
                        needs_escape = True
                elif c == escape:
                    needs_escape = True
                else:
                    is_quoted = True
                if needs_escape:
                    if escape == "":
                        raise Error("need to escape, but no escapechar set")
                    out.append(escape)
            out.append(c)
        if text == "" and is_only and not is_quoted:
            if dialect.quoting == QUOTE_NONE:
                raise Error("single empty field record must be quoted")
            is_quoted = True
        if is_quoted:
            return quote + "".join(out) + quote
        return "".join(out)

    def writerow(self, row, /):
        quoting = self.dialect.quoting
        texts = []
        quoted = []
        for value in row:
            if value is None:
                texts.append("")
                quoted.append(quoting in (QUOTE_ALL, QUOTE_NONNUMERIC))
            elif isinstance(value, str):
                texts.append(value)
                quoted.append(quoting not in (QUOTE_MINIMAL, QUOTE_NONE))
            else:
                texts.append(str(value))
                is_number = isinstance(value, (int, float))
                quoted.append(quoting in (QUOTE_ALL, QUOTE_NOTNULL) or quoting == QUOTE_NONNUMERIC and not is_number)
        is_only = len(texts) == 1
        if is_only and quoting in (QUOTE_STRINGS, QUOTE_NOTNULL) and texts[0] == "" and not quoted[0]:
            raise Error("single empty field record must be quoted")
        fields = [self._field(texts[i], quoted[i], is_only) for i in range(len(texts))]
        return self._file.write(self.dialect.delimiter.join(fields) + self.dialect.lineterminator)

    def writerows(self, rows, /):
        for row in rows:
            self.writerow(row)


def writer(
    csvfile,
    /,
    dialect="excel",
    *,
    delimiter=None,
    quotechar='"',
    escapechar=None,
    doublequote=True,
    skipinitialspace=False,
    lineterminator=None,
    quoting=None,
    strict=False,
):
    return _Writer(csvfile, _Format(dialect, delimiter, quotechar, escapechar, doublequote, skipinitialspace, lineterminator, quoting, strict))


class DictReader:
    def __init__(
        self,
        f,
        fieldnames=None,
        restkey=None,
        restval=None,
        dialect="excel",
        *,
        delimiter=None,
        quotechar='"',
        escapechar=None,
        doublequote=True,
        skipinitialspace=False,
        lineterminator=None,
        quoting=None,
        strict=False,
    ):
        self.reader = _Reader(f, _Format(dialect, delimiter, quotechar, escapechar, doublequote, skipinitialspace, lineterminator, quoting, strict))
        self._names = None if fieldnames is None else list(fieldnames)
        self.restkey = restkey
        self.restval = restval
        self.line_num = 0

    @property
    def fieldnames(self):
        if self._names is None:
            self._names = next(self.reader, None)
            self.line_num = self.reader.line_num
        return self._names

    def __iter__(self):
        return self

    def __next__(self):
        names = self.fieldnames
        row = next(self.reader)
        while not row:
            row = next(self.reader)
        self.line_num = self.reader.line_num
        if names is None:
            names = []
        found = dict(zip(names, row))
        for name in names[len(row):]:
            found[name] = self.restval
        if len(row) > len(names):
            found[self.restkey] = row[len(names):]
        return found


class DictWriter:
    def __init__(
        self,
        f,
        fieldnames,
        restval="",
        extrasaction="raise",
        dialect="excel",
        *,
        delimiter=None,
        quotechar='"',
        escapechar=None,
        doublequote=True,
        skipinitialspace=False,
        lineterminator=None,
        quoting=None,
        strict=False,
    ):
        self.fieldnames = fieldnames
        self.restval = restval
        if extrasaction.lower() not in ("raise", "ignore"):
            raise ValueError(f"extrasaction ({extrasaction}) must be 'raise' or 'ignore'")
        self.extrasaction = extrasaction.lower()
        self.writer = _Writer(f, _Format(dialect, delimiter, quotechar, escapechar, doublequote, skipinitialspace, lineterminator, quoting, strict))

    def writeheader(self):
        return self.writer.writerow(self.fieldnames)

    def writerow(self, rowdict):
        if self.extrasaction == "raise":
            wrong = [repr(name) for name in rowdict if name not in self.fieldnames]
            if wrong:
                raise ValueError("dict contains fields not in fieldnames: " + ", ".join(wrong))
        return self.writer.writerow([rowdict.get(name, self.restval) for name in self.fieldnames])

    def writerows(self, rowdicts):
        for row in rowdicts:
            self.writerow(row)
