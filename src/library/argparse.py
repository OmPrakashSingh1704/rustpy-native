import os as _os
import sys as _sys
import textwrap as _textwrap

SUPPRESS = "==SUPPRESS=="
OPTIONAL = "?"
ZERO_OR_MORE = "*"
ONE_OR_MORE = "+"
PARSER = "A..."
REMAINDER = "..."

# Stands for a default that was not given.
_NOTHING = "==NOTHING=="


class ArgumentError(Exception):
    def __init__(self, argument, message):
        name = _error_name(argument)
        self.argument_name = name or None
        self.message = message
        super().__init__(f"argument {name}: {message}" if name else message)


class ArgumentTypeError(Exception):
    pass


# Its attributes only show when the program runs, so they are in a dict. The
# compiler lets assignments to them call `_set_attribute`.
class Namespace:
    def __init__(self, **values):
        self._values = {}
        for name, value in values.items():
            self._values[name] = value

    def __getattr__(self, name):
        if name in self._values:
            return self._values[name]
        raise AttributeError(f"'Namespace' object has no attribute '{name}'")

    def _set_attribute(self, name, value):
        self._values[name] = value

    def _vars(self):
        return self._values

    def __contains__(self, name):
        return name in self._values

    def __eq__(self, other):
        if isinstance(other, Namespace):
            return self._values == other._values
        return NotImplemented

    def __repr__(self):
        plain = []
        others = []
        for name, value in self._values.items():
            if name.isidentifier():
                plain.append(f"{name}={value!r}")
            else:
                others.append(f"{name!r}: {value!r}")
        if others:
            plain.append("**{" + ", ".join(others) + "}")
        return "Namespace(" + ", ".join(plain) + ")"


class Action:
    def __init__(self, option_strings, dest, nargs=None, const=None, default=None, type=None, choices=None,
                 required=False, help=None, metavar=None, deprecated=False):
        self.option_strings = option_strings
        self.dest = dest
        self.nargs = nargs
        self.const = const
        self.default = default
        self.type = type
        self.choices = choices
        self.required = required
        self.help = help
        self.metavar = metavar
        self.deprecated = deprecated

    def __call__(self, parser, namespace, values, option_string=None):
        raise NotImplementedError(".__call__() not defined")

    def format_usage(self):
        return self.option_strings[0]


class _Store(Action):
    def __call__(self, parser, namespace, values, option_string=None):
        namespace._values[self.dest] = values


class _StoreConst(Action):
    def __call__(self, parser, namespace, values, option_string=None):
        namespace._values[self.dest] = self.const


class _Append(Action):
    def __call__(self, parser, namespace, values, option_string=None):
        items = _items(namespace, self.dest)
        items.append(_single(values))
        namespace._values[self.dest] = items


class _AppendConst(Action):
    def __call__(self, parser, namespace, values, option_string=None):
        items = _items(namespace, self.dest)
        items.append(_single(self.const))
        namespace._values[self.dest] = items


class _Extend(Action):
    def __call__(self, parser, namespace, values, option_string=None):
        items = _items(namespace, self.dest)
        if isinstance(values, list):
            items.extend(values)
        namespace._values[self.dest] = items


class _Count(Action):
    def __call__(self, parser, namespace, values, option_string=None):
        count = namespace._values.get(self.dest)
        if isinstance(count, int):
            namespace._values[self.dest] = count + 1
        else:
            namespace._values[self.dest] = 1


class _Help(Action):
    def __call__(self, parser, namespace, values, option_string=None):
        parser.print_help()
        parser.exit()


class _Version(Action):
    version = ""

    def __call__(self, parser, namespace, values, option_string=None):
        formatter = parser._formatter()
        formatter.add_text(self.version)
        _sys.stdout.write(formatter.format_help())
        parser.exit()


class BooleanOptionalAction(Action):
    def __call__(self, parser, namespace, values, option_string=None):
        if option_string is not None:
            namespace._values[self.dest] = not option_string.startswith("--no-")

    def format_usage(self):
        return " | ".join(self.option_strings)


class _SubParser:
    def __init__(self, name, metavar, help):
        self.name = name
        self.metavar = metavar
        self.help = help


class _SubParsersAction(Action):
    def _prepare(self, prog):
        self._prog = prog
        self._parsers: dict[str, ArgumentParser] = {}
        self._listed: list[_SubParser] = []
        self._deprecated: list[str] = []
        self.choices = [""][:0]

    def add_parser(self, name, *, deprecated=False, help=None, aliases=(), prog=None, usage=None, description=None,
                   epilog=None, parents=(), formatter_class=None, prefix_chars="-", fromfile_prefix_chars=None,
                   argument_default=None, conflict_handler="error", add_help=True, allow_abbrev=True,
                   exit_on_error=True):
        if name in self._parsers:
            raise ValueError(f"conflicting subparser: {name}")
        for alias in aliases:
            if alias in self._parsers:
                raise ValueError(f"conflicting subparser alias: {alias}")
        parser = ArgumentParser(f"{self._prog} {name}" if prog is None else prog, usage, description, epilog, parents,
                                formatter_class or HelpFormatter, prefix_chars, fromfile_prefix_chars,
                                argument_default, conflict_handler, add_help, allow_abbrev, exit_on_error)
        if help is not None:
            shown = name
            others = [alias for alias in aliases]
            if others:
                shown += f" ({', '.join(others)})"
            self._listed.append(_SubParser(name, shown, help))
        self._parsers[name] = parser
        self.choices.append(name)
        for alias in aliases:
            self._parsers[alias] = parser
            self.choices.append(alias)
        if deprecated:
            self._deprecated.append(name)
            for alias in aliases:
                self._deprecated.append(alias)
        return parser

    def _run(self, parser, namespace, values):
        name = values[0]
        if self.dest != SUPPRESS:
            namespace._values[self.dest] = name
        if name not in self._parsers:
            shown = ", ".join(self.choices)
            raise ArgumentError(self, f"unknown parser {name!r} (choices: {shown})")
        if name in self._deprecated:
            parser._warning(f"command '{name}' is deprecated")
        # The defaults of the subparser count, also if this one has others.
        inner = Namespace()
        rest = self._parsers[name]._parse(values[1:], inner)
        for key, value in inner._values.items():
            namespace._values[key] = value
        return rest


def _items(namespace, dest):
    # Always a new list, as it can be a default.
    found = namespace._values.get(dest)
    if isinstance(found, list):
        return list(found)
    return []


def _single(value):
    # The compiler needs a type for all values, which cannot contain itself.
    if isinstance(value, list):
        raise NotImplementedError("argparse: a list of lists, such as action='append' with nargs, is not supported yet")
    return value


def _type_name(action):
    kind = action.type
    if kind is None:
        return "None"
    return kind.__name__


def _shown(action):
    choices = action.choices
    if choices is None:
        return [""][:0]
    return [str(choice) for choice in choices]


def _error_name(action):
    if action is None:
        return ""
    if action.option_strings:
        return "/".join(action.option_strings)
    metavar = action.metavar
    if isinstance(metavar, str) and metavar != SUPPRESS:
        return metavar
    if isinstance(metavar, tuple):
        return "[" + "[, ".join([str(part) for part in metavar]) + "]" * (len(metavar) - 1) + "]"
    if action.dest != SUPPRESS:
        return action.dest
    if action.choices is not None:
        return "{" + ",".join(_shown(action)) + "}"
    return ""


def _limits(action):
    # The smallest and largest number of arguments; -1 stands for no limit.
    nargs = action.nargs
    if nargs is None:
        return 1, 1
    if isinstance(nargs, int):
        return nargs, nargs
    if nargs == OPTIONAL:
        return 0, 1
    if nargs == ZERO_OR_MORE or nargs == REMAINDER:
        return 0, -1
    if nargs == SUPPRESS:
        return 0, 0
    return 1, -1


def _replace_names(text, names):
    # `%(name)s` and similar in a help text
    out = []
    place = 0
    while True:
        at = text.find("%", place)
        if at < 0:
            out.append(text[place:])
            return "".join(out)
        out.append(text[place:at])
        if text[at + 1:at + 2] == "%":
            out.append("%")
            place = at + 2
            continue
        end = text.find(")", at)
        if text[at + 1:at + 2] != "(" or end < 0:
            raise ValueError(f"unsupported format character in the help text {text!r}")
        name = text[at + 2:end]
        kind = end + 1
        while kind < len(text) and text[kind] in "-+ #0123456789.":
            kind += 1
        if name not in names:
            raise KeyError(name)
        value = names[name]
        layout = text[end + 1:kind]
        if text[kind:kind + 1] == "r":
            value = repr(value)
        if layout or text[kind:kind + 1] not in ("s", "r"):
            out.append(_laid_out(layout, text[kind:kind + 1], value))
        else:
            out.append(str(value))
        place = kind + 1


def _laid_out(layout, kind, value):
    if kind == "s" or kind == "r":
        shown = str(value)
        if "." in layout:
            layout, most = layout.split(".")
            shown = shown[:int(most or "0")]
        width = int(layout.lstrip("-0") or "0")
        return shown.ljust(width) if layout.startswith("-") else shown.rjust(width)
    if isinstance(value, float) or isinstance(value, int):
        sign = "<" if layout.startswith("-") else ""
        if kind == "d" or kind == "i":
            return format(int(value), sign + layout.lstrip("-") + "d")
        return format(value, sign + layout.lstrip("-") + kind)
    raise TypeError(f"%{kind} format: a real number is required, not {type(value).__name__}")


class HelpFormatter:
    _raw_description = False
    _raw_text = False
    _shows_defaults = False
    _shows_types = False

    def __init__(self, prog, indent_increment=2, max_help_position=24, width=None):
        if width is None:
            width = _columns() - 2
        self._prog = prog
        self._width = width
        self._step = indent_increment
        self._most = min(max_help_position, max(width - 20, indent_increment * 2))
        self._indent = 0
        self._parts = []
        self._longest = 0
        # Each section has a title, parts and entries.
        self._entries = []

    # ---- What the parser adds ----

    def add_usage(self, usage, actions, groups, prefix=None):
        if usage != SUPPRESS:
            self._parts.append(self._usage(usage, actions, groups, "usage: " if prefix is None else prefix))

    def add_text(self, text):
        if text is not None and text != SUPPRESS:
            self._parts.append(self._text(text, "", self._width))

    def measure(self, actions):
        for action in actions:
            if action.help != SUPPRESS:
                self._longest = max(self._longest, len(self._invocation(action)) + self._step)
                if isinstance(action, _SubParsersAction):
                    for entry in action._listed:
                        if entry.help != SUPPRESS:
                            self._longest = max(self._longest, len(entry.metavar) + self._step * 2)

    def add_section(self, title, description, actions):
        pad = " " * self._step
        inside = ""
        if description is not None and description != SUPPRESS:
            inside += self._text(description, pad, self._width - self._step)
        for action in actions:
            if action.help == SUPPRESS:
                continue
            inside += self._entry(self._invocation(action), self._expanded(action), self._step)
            if isinstance(action, _SubParsersAction):
                for entry in action._listed:
                    if entry.help != SUPPRESS:
                        names = {"prog": self._prog}
                        text = _replace_names(entry.help, names) if entry.help.strip() else ""
                        inside += self._entry(entry.metavar, text, self._step * 2)
        if inside:
            heading = f"{title}:\n" if title is not None and title != SUPPRESS else ""
            self._parts.append(f"\n{heading}{inside}\n")

    def format_help(self):
        text = "".join(self._parts)
        while "\n\n\n" in text:
            text = text.replace("\n\n\n", "\n\n")
        text = text.strip("\n")
        return text + "\n" if text else ""

    # ---- Texts ----

    def _text(self, text, pad, width):
        if "%(prog)" in text:
            names = {"prog": self._prog}
            text = _replace_names(text, names)
        width = max(width, 11)
        if self._raw_description:
            return "".join([pad + line for line in text.splitlines(True)]) + "\n\n"
        words = " ".join(text.split())
        lines = _textwrap.wrap(words, width)
        return "\n".join([pad + line for line in lines]) + "\n\n"

    def _lines(self, text, width):
        if self._raw_text:
            return text.splitlines()
        return _textwrap.wrap(" ".join(text.split()), width)

    def _entry(self, header, help, indent):
        position = min(self._longest + 2, self._most)
        help_width = max(self._width - position, 11)
        room = position - indent - 2
        pad = " " * indent
        if not help.strip():
            return f"{pad}{header}\n"
        lines = self._lines(help, help_width)
        if len(header) <= room:
            out = f"{pad}{header.ljust(room)}  {lines[0]}\n"
        else:
            out = f"{pad}{header}\n{' ' * position}{lines[0]}\n"
        for line in lines[1:]:
            out += f"{' ' * position}{line}\n"
        return out

    def _expanded(self, action):
        text = action.help
        if text is None or not text.strip():
            return ""
        if self._shows_defaults and "%(default)" not in text and not action.required and action.default != SUPPRESS:
            if action.option_strings or action.nargs == OPTIONAL or action.nargs == ZERO_OR_MORE:
                text += " (default: %(default)s)"
        if "%" not in text:
            return text
        names = {"prog": self._prog, "dest": action.dest, "default": action.default, "const": action.const,
                 "nargs": action.nargs, "required": action.required, "metavar": str(action.metavar)}
        if "%(type)" in text:
            names["type"] = _type_name(action)
        if action.choices is not None:
            names["choices"] = ", ".join(_shown(action))
        else:
            names["choices"] = None
        for name in ("prog", "dest", "default", "const", "nargs", "required", "metavar", "choices"):
            if names[name] == SUPPRESS:
                del names[name]
        return _replace_names(text, names)

    def _invocation(self, action):
        if not action.option_strings:
            return self._names(action, self._default_name(action))[0]
        if action.nargs == 0:
            return ", ".join(action.option_strings)
        return ", ".join(action.option_strings) + " " + self._arguments(action)

    def _default_name(self, action):
        if self._shows_types and action.type is not None:
            return _type_name(action)
        return action.dest.upper() if action.option_strings else action.dest

    def _names(self, action, default):
        metavar = action.metavar
        if isinstance(metavar, tuple):
            return [str(part) for part in metavar]
        if isinstance(metavar, str):
            return [metavar]
        if action.choices is not None:
            return ["{" + ",".join(_shown(action)) + "}"]
        return [default]

    def _arguments(self, action):
        names = self._names(action, self._default_name(action))
        name = names[0] if names else ""
        nargs = action.nargs
        if nargs is None:
            return name
        if isinstance(nargs, int):
            if len(names) == 1:
                return " ".join(names * nargs)
            return " ".join(names)
        if nargs == OPTIONAL:
            return f"[{name}]"
        if nargs == ZERO_OR_MORE:
            return f"[{name} [{names[1]} ...]]" if len(names) == 2 else f"[{name} ...]"
        if nargs == ONE_OR_MORE:
            return f"{name} [{names[1] if len(names) == 2 else name} ...]"
        if nargs == REMAINDER:
            return "..."
        if nargs == PARSER:
            return f"{name} ..."
        return ""

    # ---- Usage ----

    def _usage(self, usage, actions, groups, prefix):
        if usage is not None:
            names = {"prog": self._prog}
            return prefix + _replace_names(usage, names) + "\n\n"
        options = [action for action in actions if action.option_strings]
        others = [action for action in actions if not action.option_strings]
        option_parts = self._usage_parts(options, groups)
        other_parts = self._usage_parts(others, groups)
        parts = option_parts + other_parts
        line = " ".join([self._prog] + parts)
        if len(prefix) + len(line) <= self._width:
            return prefix + line + "\n\n"
        if len(prefix) + len(self._prog) <= 0.75 * self._width:
            pad = " " * (len(prefix) + len(self._prog) + 1)
            if option_parts:
                lines = self._wrap([self._prog] + option_parts, len(prefix), pad)
                lines += [pad + line for line in self._wrap(other_parts, len(pad), pad)]
            elif other_parts:
                lines = self._wrap([self._prog] + other_parts, len(prefix), pad)
            else:
                lines = [self._prog]
        else:
            pad = " " * len(prefix)
            lines = self._wrap(parts, len(pad), pad)
            if len(lines) > 1:
                lines = self._wrap(option_parts, len(pad), pad)
                lines += [pad + line for line in self._wrap(other_parts, len(pad), pad)]
            if lines:
                lines[0] = pad + lines[0]
            lines = [self._prog] + lines
        return prefix + "\n".join(lines) + "\n\n"

    def _wrap(self, parts, start, pad):
        # The first line starts at `start`, and comes without space in front.
        lines = []
        line = ""
        size = start - 1
        for part in parts:
            if size + 1 + len(part) > self._width and line:
                lines.append((pad if lines else "") + line)
                line = ""
                size = len(pad) - 1
            line = f"{line} {part}" if line else part
            size += len(part) + 1
        if line:
            lines.append((pad if lines else "") + line)
        return lines

    def _usage_parts(self, actions, groups):
        parts = []
        index = 0
        while index < len(actions):
            action = actions[index]
            together = None
            for group in groups:
                members = group._members
                if members and members[0] is action and len(members) <= len(actions) - index:
                    if all([actions[index + i] is members[i] for i in range(len(members))]):
                        together = group
            if together is not None:
                shown = [self._usage_part(member, True) for member in together._members if member.help != SUPPRESS]
                text = " | ".join(shown)
                if shown:
                    if together.required:
                        parts.append(f"({text})" if len(shown) > 1 else text)
                    else:
                        parts.append(f"[{text}]")
                index += len(together._members)
                continue
            if action.help != SUPPRESS:
                parts.append(self._usage_part(action, False))
            index += 1
        return parts

    def _usage_part(self, action, in_group):
        if not action.option_strings:
            part = self._arguments(action)
            if in_group and part.startswith("[") and part.endswith("]"):
                part = part[1:-1]
            return part
        part = action.format_usage()
        if action.nargs != 0:
            part = action.option_strings[0] + " " + self._arguments(action)
        return part if action.required or in_group else f"[{part}]"


class RawDescriptionHelpFormatter(HelpFormatter):
    _raw_description = True


class RawTextHelpFormatter(RawDescriptionHelpFormatter):
    _raw_text = True


class ArgumentDefaultsHelpFormatter(HelpFormatter):
    _shows_defaults = True


class MetavarTypeHelpFormatter(HelpFormatter):
    _shows_types = True


def _columns():
    columns = _os.getenv("COLUMNS", "")
    if columns.isdecimal() and int(columns) > 0:
        return int(columns)
    found = __os_terminal()
    return found >> 16 if found >> 16 else 80


class _Group:
    def __init__(self, parser, title, description):
        self._parser = parser
        self.title = title
        self.description = description
        self._actions: list[Action] = []

    def add_argument(self, *names, action="store", nargs=None, const=None, default=_NOTHING, type=None, choices=None,
                     required=None, help=None, metavar=None, dest=None, version=None, deprecated=False):
        made = self._parser._make(names, action, nargs, const, default, type, choices, required, help, metavar, dest,
                                  version, deprecated)
        self._parser._add(made, self)
        return made

    def add_mutually_exclusive_group(self, *, required=False):
        group = _ExclusiveGroup(self._parser, self, required)
        self._parser._exclusive.append(group)
        return group

    def set_defaults(self, **values):
        for name, value in values.items():
            self._parser._set_default(name, value)


class _ExclusiveGroup:
    def __init__(self, parser, group, required):
        self._parser = parser
        self._group = group
        self.required = required
        self._members: list[Action] = []

    def add_argument(self, *names, action="store", nargs=None, const=None, default=_NOTHING, type=None, choices=None,
                     required=None, help=None, metavar=None, dest=None, version=None, deprecated=False):
        made = self._parser._make(names, action, nargs, const, default, type, choices, required, help, metavar, dest,
                                  version, deprecated)
        if made.required:
            raise ValueError("mutually exclusive arguments must be optional")
        self._parser._add(made, self._group)
        self._members.append(made)
        return made


class ArgumentParser:
    def __init__(self, prog=None, usage=None, description=None, epilog=None, parents=(), formatter_class=HelpFormatter,
                 prefix_chars="-", fromfile_prefix_chars=None, argument_default=None, conflict_handler="error",
                 add_help=True, allow_abbrev=True, exit_on_error=True):
        self.prog = _os.path.basename(_sys.argv[0]) if prog is None else prog
        self.usage = usage
        self.description = description
        self.epilog = epilog
        self.formatter_class = formatter_class
        self.prefix_chars = prefix_chars
        self.fromfile_prefix_chars = fromfile_prefix_chars
        self.argument_default = argument_default
        self.conflict_handler = conflict_handler
        self.add_help = add_help
        self.allow_abbrev = allow_abbrev
        self.exit_on_error = exit_on_error
        self._actions: list[Action] = []
        self._by_option: dict[str, Action] = {}
        # So that its type is known, also if nothing is added.
        self._defaults = {"": None}
        del self._defaults[""]
        self._positionals = _Group(self, "positional arguments", None)
        self._optionals = _Group(self, "options", None)
        self._groups = [self._positionals, self._optionals]
        self._exclusive: list[_ExclusiveGroup] = []
        self._subparsers = None
        # Whether an option looks like a negative number
        self._has_numbers = False
        if add_help:
            sign = "-" if "-" in prefix_chars else prefix_chars[0]
            self._add(_Help([sign + "h", sign * 2 + "help"], SUPPRESS, 0, None, SUPPRESS, None, None, False,
                            "show this help message and exit"), self._optionals)
        if not prefix_chars:
            # Never true, but these classes need a type also if the program has none.
            self._exclusive.append(_ExclusiveGroup(self, self._optionals, False))
            self._subparsers = self.add_subparsers()
            self._subparsers._listed.append(_SubParser("", "", ""))
        for parent in parents:
            self._take(parent)

    def __repr__(self):
        return (f"ArgumentParser(prog={self.prog!r}, usage={self.usage!r}, description={self.description!r}, "
                f"formatter_class={self.formatter_class!r}, conflict_handler={self.conflict_handler!r}, "
                f"add_help={self.add_help!r})")

    # ---- Adding arguments ----

    def _take(self, parent):
        groups = {}
        for group in parent._groups:
            own = None
            for known in self._groups:
                if known.title == group.title:
                    own = known
            if own is None:
                own = self.add_argument_group(group.title, group.description)
            for action in group._actions:
                self._add(action, own)
        for group in parent._exclusive:
            new = _ExclusiveGroup(self, self._optionals, group.required)
            for member in group._members:
                new._members.append(member)
            self._exclusive.append(new)
        for name, value in parent._defaults.items():
            self._defaults[name] = value

    def add_argument(self, *names, action="store", nargs=None, const=None, default=_NOTHING, type=None, choices=None,
                     required=None, help=None, metavar=None, dest=None, version=None, deprecated=False):
        made = self._make(names, action, nargs, const, default, type, choices, required, help, metavar, dest, version,
                          deprecated)
        self._add(made, None)
        return made

    def _make(self, names, action, nargs, const, default, type, choices, required, help, metavar, dest, version,
              deprecated):
        options = [name for name in names]
        is_option = len(options) > 0 and options[0][:1] != "" and options[0][:1] in self.prefix_chars
        if not is_option:
            if len(options) > 1 or (options and dest is not None):
                if dest is not None:
                    raise ValueError("dest supplied twice for positional argument, did you mean metavar?")
                raise ValueError(f"invalid option string {options[0]!r}: must start with a character {self.prefix_chars!r}")
            if not options and dest is None:
                raise TypeError("add_argument() missing 1 required positional argument: 'dest'")
            if required is not None:
                raise TypeError("'required' is an invalid argument for positionals")
            if nargs == 0:
                raise ValueError("nargs for positionals must be != 0")
            target = options[0] if options else str(dest)
            options = []
            # These two can be left out.
            needed = not (nargs == OPTIONAL or nargs == ZERO_OR_MORE or nargs == REMAINDER or nargs == SUPPRESS)
        else:
            needed = bool(required)
            long = ""
            for option in options:
                if option[:1] not in self.prefix_chars or not option:
                    raise ValueError(f"invalid option string {option!r}: must start with a character {self.prefix_chars!r}")
                if not long and len(option) > 1 and option[1] in self.prefix_chars:
                    long = option
            if dest is None:
                target = (long or options[0]).lstrip(self.prefix_chars)
                if not target:
                    raise ValueError(f"dest= is required for options like {options[0]!r}")
                target = target.replace("-", "_")
            else:
                target = dest
        # What the action gets if nothing was given.
        fallback = self.argument_default
        if target in self._defaults:
            fallback = self._defaults[target]
        listed = None if choices is None else list(choices)
        if isinstance(default, str):
            value = fallback if default == _NOTHING else default
            is_given = default != _NOTHING
        else:
            value = default
            is_given = True
        if isinstance(action, str):
            if action in ("store_true", "store_false", "count", "help", "version", "store_const", "append_const"):
                wrong = "type" if type is not None else "nargs" if nargs is not None else "choices" if choices is not None else ""
                if action not in ("store_const", "append_const"):
                    wrong = "metavar" if metavar is not None else "const" if const is not None else wrong
                if wrong:
                    raise TypeError(f"{action} action got an unexpected keyword argument '{wrong}'")
            if action == "store" or action == "append" or action == "extend":
                if nargs == 0:
                    what = "append" if action != "store" else "store"
                    if action == "store":
                        raise ValueError("nargs for store actions must be != 0; if you have nothing to store, "
                                         "actions such as store true or store const may be more appropriate")
                    raise ValueError(f"nargs for {what} actions must be != 0; if arg strings are not supplying the "
                                     "value to append, the append const action may be more appropriate")
                if const is not None and nargs != OPTIONAL:
                    raise ValueError(f"nargs must be {OPTIONAL!r} to supply const")
                if action == "store":
                    return _Store(options, target, nargs, const, value, type, listed, needed, help, metavar, deprecated)
                if action == "append":
                    return _Append(options, target, nargs, const, value, type, listed, needed, help, metavar, deprecated)
                return _Extend(options, target, ONE_OR_MORE if nargs is None else nargs, const, value, type, listed,
                               needed, help, metavar, deprecated)
            if action == "store_const":
                return _StoreConst(options, target, 0, const, value, None, None, needed, help, metavar, deprecated)
            if action == "store_true":
                return _StoreConst(options, target, 0, True, value if is_given else False, None, None, needed, help, None,
                                   deprecated)
            if action == "store_false":
                return _StoreConst(options, target, 0, False, value if is_given else True, None, None, needed, help, None,
                                   deprecated)
            if action == "append_const":
                return _AppendConst(options, target, 0, const, value, None, None, needed, help, metavar, deprecated)
            if action == "count":
                return _Count(options, target, 0, None, value, None, None, needed, help, None, deprecated)
            if action == "help":
                return _Help(options, target if dest is not None else SUPPRESS, 0, None, SUPPRESS, None, None, False,
                             help, None, deprecated)
            if action == "version":
                made = _Version(options, target if dest is not None else SUPPRESS, 0, None, SUPPRESS, None, None, False,
                                "show program's version number and exit" if help is None else help, None, deprecated)
                if version is None:
                    raise AttributeError("'ArgumentParser' object has no attribute 'version'")
                made.version = version
                return made
            raise ValueError(f"unknown action {action!r}")
        else:
            made = action(option_strings=options, dest=target, default=value, help=help)
            if nargs is not None:
                made.nargs = nargs
            if const is not None:
                made.const = const
            if type is not None:
                made.type = type
            if listed is not None:
                made.choices = listed
            if metavar is not None:
                made.metavar = metavar
            made.required = needed
            made.deprecated = deprecated
            if isinstance(made, BooleanOptionalAction):
                made.nargs = 0
                made.option_strings = []
                for option in options:
                    made.option_strings.append(option)
                    if option.startswith("--"):
                        if option.startswith("--no-"):
                            raise ValueError(f"invalid option name {option!r} for BooleanOptionalAction")
                        made.option_strings.append("--no-" + option[2:])
            return made

    def _add(self, action, group):
        clashes = [option for option in action.option_strings if option in self._by_option]
        if clashes:
            if self.conflict_handler == "error":
                raise ArgumentError(action, f"conflicting option string{'s' if len(clashes) > 1 else ''}: {', '.join(clashes)}")
            for option in clashes:
                old = self._by_option[option]
                old.option_strings.remove(option)
                del self._by_option[option]
                if not old.option_strings:
                    self._actions.remove(old)
                    for known in self._groups:
                        if old in known._actions:
                            known._actions.remove(old)
        self._actions.append(action)
        for option in action.option_strings:
            self._by_option[option] = action
            if _is_number(option):
                self._has_numbers = True
        if group is None or group is self._positionals or group is self._optionals:
            group = self._optionals if action.option_strings else self._positionals
        group._actions.append(action)

    def add_argument_group(self, title=None, description=None):
        group = _Group(self, title, description)
        self._groups.append(group)
        return group

    def add_mutually_exclusive_group(self, *, required=False):
        group = _ExclusiveGroup(self, None, required)
        self._exclusive.append(group)
        return group

    def add_subparsers(self, *, title=None, description=None, prog=None, dest=SUPPRESS, required=False, help=None,
                       metavar=None):
        if self._subparsers is not None:
            raise ValueError("cannot have multiple subparser arguments")
        group = self._positionals
        if title is not None or description is not None:
            group = self.add_argument_group("subcommands" if title is None else title, description)
        if prog is None:
            formatter = self._formatter()
            before = [action for action in self._actions if not action.option_strings]
            formatter.add_usage(self.usage, before, self._exclusive, "")
            prog = formatter.format_help().strip()
        action = _SubParsersAction([], dest, PARSER, None, None, None, None, required, help, metavar)
        action._prepare(prog)
        self._subparsers = action
        self._actions.append(action)
        group._actions.append(action)
        return action

    def _set_default(self, name, value):
        self._defaults[name] = value
        for action in self._actions:
            if action.dest == name:
                action.default = value

    def set_defaults(self, **values):
        for name, value in values.items():
            self._set_default(name, value)

    def get_default(self, dest):
        for action in self._actions:
            if action.dest == dest and action.default is not None:
                return action.default
        return self._defaults.get(dest)

    # ---- Texts ----

    def _formatter(self):
        return self.formatter_class(self.prog)

    def format_usage(self):
        formatter = self._formatter()
        formatter.add_usage(self.usage, self._actions, self._exclusive)
        return formatter.format_help()

    def format_help(self):
        formatter = self._formatter()
        formatter.add_usage(self.usage, self._actions, self._exclusive)
        formatter.add_text(self.description)
        for group in self._groups:
            formatter.measure(group._actions)
        for group in self._groups:
            formatter.add_section(group.title, group.description, group._actions)
        formatter.add_text(self.epilog)
        return formatter.format_help()

    def print_usage(self, file=None):
        self._print(self.format_usage(), file)

    def print_help(self, file=None):
        self._print(self.format_help(), file)

    def _print(self, text, file):
        if file is None:
            _sys.stdout.write(text)
        else:
            file.write(text)

    def exit(self, status=0, message=None):
        if message:
            _sys.stderr.write(message)
        _sys.exit(status)

    def error(self, message):
        self.print_usage(_sys.stderr)
        self.exit(2, f"{self.prog}: error: {message}\n")

    def _warning(self, message):
        _sys.stderr.write(f"{self.prog}: warning: {message}\n")

    # ---- Reading arguments ----

    def parse_args(self, args=None, namespace=None):
        found, rest = self.parse_known_args(args, namespace)
        if rest:
            message = f"unrecognized arguments: {' '.join(rest)}"
            if not self.exit_on_error:
                raise ArgumentError(None, message)
            self.error(message)
        return found

    def parse_known_args(self, args=None, namespace=None):
        strings = _sys.argv[1:] if args is None else list(args)
        found = Namespace() if namespace is None else namespace
        rest = self._parse(strings, found)
        return found, rest

    def parse_intermixed_args(self, args=None, namespace=None):
        found, rest = self.parse_known_intermixed_args(args, namespace)
        if rest:
            self.error(f"unrecognized arguments: {' '.join(rest)}")
        return found

    def parse_known_intermixed_args(self, args=None, namespace=None):
        strings = _sys.argv[1:] if args is None else list(args)
        found = Namespace() if namespace is None else namespace
        for action in self._actions:
            if not action.option_strings and action.nargs in (PARSER, REMAINDER):
                raise TypeError(f"parse_intermixed_args: positional arg with nargs={action.nargs}")
        rest = self._parse(strings, found, True)
        return found, rest

    def convert_arg_line_to_args(self, arg_line):
        return [arg_line]

    def _read_files(self, strings, prefixes):
        out = []
        for string in strings:
            if not string or string[0] not in prefixes:
                out.append(string)
                continue
            try:
                with open(string[1:]) as file:
                    lines = file.read().splitlines()
            except OSError as problem:
                raise ArgumentError(None, str(problem))
            inner = []
            for line in lines:
                for part in self.convert_arg_line_to_args(line):
                    inner.append(part)
            out.extend(self._read_files(inner, prefixes))
        return out

    def _parse(self, strings, namespace, intermixed=False):
        for action in self._actions:
            if action.dest != SUPPRESS and action.default != SUPPRESS and action.dest not in namespace._values:
                namespace._values[action.dest] = action.default
        for name, value in self._defaults.items():
            if name not in namespace._values:
                namespace._values[name] = value
        if not self.exit_on_error:
            return self._read(strings, namespace, intermixed)
        try:
            return self._read(strings, namespace, intermixed)
        except ArgumentError as problem:
            text = str(problem)
        self.error(text)
        return strings

    def _read(self, strings, namespace, intermixed):
        prefixes = self.fromfile_prefix_chars
        if prefixes is not None:
            strings = self._read_files(strings, prefixes)
        return _Reading(self, strings, namespace, intermixed).run()


def _is_number(text):
    # -5, -5.25 or -.5
    if not text.startswith("-"):
        return False
    whole, dot, rest = text[1:].partition(".")
    if dot:
        return (whole == "" or whole.isdecimal()) and rest.isdecimal()
    return whole.isdecimal()


class _Match:
    # An option that a text stands for: nothing if it only looks like one
    def __init__(self, action, option, separator, value):
        self.action = action
        self.option = option
        self.separator = separator
        self.value = value


class _Reading:
    def __init__(self, parser, strings, namespace, intermixed):
        self._parser = parser
        self._strings = strings
        self._namespace = namespace
        self._intermixed = intermixed
        self._left = [action for action in parser._actions if not action.option_strings]
        self._seen = []
        self._seen_with_value = []
        self._rest = []
        # For each text: O for an option, A for an argument, - for the first "--"
        self._kinds = ""
        self._matches = {}

    def run(self):
        strings = self._strings
        kinds = []
        for i, string in enumerate(strings):
            if string == "--":
                kinds.append("-")
                kinds.append("A" * (len(strings) - i - 1))
                break
            found = self._option(string)
            if found is None:
                kinds.append("A")
            else:
                kinds.append("O")
                self._matches[i] = found
        self._kinds = "".join(kinds)
        last = self._kinds.rfind("O")
        plain: list[str] = []
        at = 0
        while at <= last:
            option = self._kinds.find("O", at)
            if not self._intermixed and at != option:
                end = self._take_positionals(at)
                # It can go beyond options, with REMAINDER.
                if end > at:
                    at = end
                    continue
            if at not in self._matches:
                if self._intermixed:
                    plain.extend(strings[at:option])
                else:
                    self._rest.extend(strings[at:option])
                at = option
            at = self._take_option(at)
        if self._intermixed:
            # The positional ones are read as if they came without the options.
            kinds = "A" * len(plain) + self._kinds[at:]
            strings = plain + strings[at:]
            self._strings = strings
            self._kinds = kinds
            at = 0
        end = self._take_positionals(at)
        self._rest.extend(strings[end:])
        self._check_end()
        return self._rest

    def _check_end(self):
        parser = self._parser
        missing = []
        for action in parser._actions:
            if action in self._seen:
                continue
            if action.required:
                missing.append(_error_name(action))
            elif isinstance(action.default, str) and action.type is not None and action.dest in self._namespace._values:
                # A default that is a text is converted only if it is used.
                current = self._namespace._values[action.dest]
                if isinstance(current, str) and current == action.default:
                    self._namespace._values[action.dest] = self._convert(action, current)
        if missing:
            raise ArgumentError(None, f"the following arguments are required: {', '.join(missing)}")
        for group in parser._exclusive:
            if group.required:
                if not any([member in self._seen_with_value for member in group._members]):
                    names = [_error_name(member) for member in group._members if member.help != SUPPRESS]
                    raise ArgumentError(None, f"one of the arguments {' '.join(names)} is required")

    def _option(self, string):
        parser = self._parser
        if not string or string[0] not in parser.prefix_chars:
            return None
        if string in parser._by_option:
            return _Match(parser._by_option[string], string, None, None)
        if len(string) == 1:
            return None
        name, separator, value = string.partition("=")
        if separator and name in parser._by_option:
            return _Match(parser._by_option[name], name, separator, value)
        found = self._abbreviated(string)
        if len(found) > 1:
            # An error, but only once it is its turn.
            names = ", ".join([match.option for match in found])
            return _Match(None, f"ambiguous option: {string} could match {names}", "", None)
        if len(found) == 1:
            return found[0]
        if _is_number(string) and not parser._has_numbers:
            return None
        if " " in string:
            return None
        return _Match(None, string, None, None)

    def _abbreviated(self, string):
        parser = self._parser
        found = []
        if string[1] in parser.prefix_chars:
            if parser.allow_abbrev:
                name, separator, value = string.partition("=")
                for option in parser._by_option:
                    if option.startswith(name):
                        if separator:
                            found.append(_Match(parser._by_option[option], option, separator, value))
                        else:
                            found.append(_Match(parser._by_option[option], option, None, None))
            return found
        name, separator, value = string.partition("=")
        for option in parser._by_option:
            if option == string[:2]:
                found.append(_Match(parser._by_option[option], option, "", string[2:]))
            elif parser.allow_abbrev and option.startswith(name):
                if separator:
                    found.append(_Match(parser._by_option[option], option, separator, value))
                else:
                    found.append(_Match(parser._by_option[option], option, None, None))
        return found

    def _take_option(self, at):
        parser = self._parser
        match = self._matches[at]
        action, option, separator, value = match.action, match.option, match.separator, match.value
        if action is None:
            if separator is not None:
                raise ArgumentError(None, option)
            self._rest.append(self._strings[at])
            return at + 1
        todo = []
        todo_options = []
        while True:
            least, most = _limits(action)
            if value is not None:
                if most == 0 and option[1:2] not in parser.prefix_chars and option[1:2] != "" and (separator or value):
                    # Several short options in one text
                    if separator or value[0] in parser.prefix_chars:
                        raise ArgumentError(action, f"ignored explicit argument {value!r}")
                    todo.append(action)
                    todo_options.append(option)
                    next_option = option[0] + value[0]
                    if next_option not in parser._by_option:
                        self._rest.append(option[0] + value)
                        end = at + 1
                        break
                    action = parser._by_option[next_option]
                    option = next_option
                    value = value[1:]
                    separator = ""
                    if not value:
                        separator = None
                        value = None
                    elif value[0] == "=":
                        separator = "="
                        value = value[1:]
                    continue
                if least > 1:
                    raise self._expected(action)
                if most != 0:
                    for i in range(len(todo)):
                        self._act(todo[i], [], todo_options[i])
                    self._act(action, [value], option)
                    return at + 1
                raise ArgumentError(action, f"ignored explicit argument {value!r}")
            start = at + 1
            count = self._count(action, start)
            todo.append(action)
            todo_options.append(option)
            end = start + count
            for i in range(len(todo) - 1):
                self._act(todo[i], [], todo_options[i])
            self._act(action, self._strings[start:end], option)
            return end
        for i in range(len(todo)):
            self._act(todo[i], [], todo_options[i])
        return end

    def _available(self, start, whole):
        # How many arguments follow
        if whole:
            return len(self._kinds) - start
        end = start
        while end < len(self._kinds) and self._kinds[end] != "O":
            end += 1
        return end - start

    def _count(self, action, start):
        # How many arguments an option takes
        if action.nargs in (PARSER, REMAINDER):
            stop = self._kinds.find("-", start)
            return (len(self._kinds) if stop < 0 else stop) - start
        least, most = _limits(action)
        count = 0
        # With a fixed number, options count as arguments too, as in CPython.
        allowed = "AO" if isinstance(action.nargs, int) else "A"
        while start + count < len(self._kinds) and self._kinds[start + count] in allowed and count != most:
            count += 1
        if count < least:
            raise self._expected(action)
        return count

    def _expected(self, action):
        if action.nargs is None:
            return ArgumentError(action, "expected one argument")
        if action.nargs == ONE_OR_MORE:
            return ArgumentError(action, "expected at least one argument")
        least = _limits(action)[0]
        return ArgumentError(action, f"expected {least} argument{'s' if least != 1 else ''}")

    def _take_positionals(self, start):
        counts = []
        # As many of them as possible, and each takes as much as it can.
        for size in range(len(self._left), 0, -1):
            counts = self._split(self._left[:size], start)
            if counts:
                break
        # One that can be left out waits for what comes after the next option.
        while counts and counts[-1] == 0 and "O" in self._kinds[start:]:
            counts.pop()
        for count in counts:
            action = self._left.pop(0)
            args = self._strings[start:start + count]
            kinds = self._kinds[start:start + count]
            if action.nargs == PARSER:
                if kinds[:1] == "-":
                    args.remove("--")
            elif action.nargs != REMAINDER:
                if "-" in kinds:
                    args.remove("--")
            start += count
            self._act(action, args, None)
        return start

    def _split(self, actions, start):
        # How many arguments each of them takes, or nothing if there are too few
        counts = []
        for index, action in enumerate(actions):
            needed = sum([_limits(other)[0] for other in actions[index + 1:]])
            least, most = _limits(action)
            size = self._available(start, action.nargs in (PARSER, REMAINDER))
            kinds = self._kinds[start:start + size]
            room = size - kinds.count("-") - needed
            if room < least:
                return []
            wanted = min(room, most) if most >= 0 else room
            # "--" comes in addition.
            end = 0
            while end < size and (wanted > 0 or kinds[end] == "-"):
                if kinds[end] != "-":
                    wanted -= 1
                end += 1
            counts.append(end)
            start += end
        return counts

    def _act(self, action, strings, option):
        self._seen.append(action)
        if action.nargs in (PARSER, REMAINDER) and not isinstance(action, _SubParsersAction):
            strings = list(strings)
        if isinstance(action, _SubParsersAction):
            self._check(action, strings[0])
            self._seen_with_value.append(action)
            rest = action._run(self._parser, self._namespace, strings)
            self._rest.extend(rest)
            return
        nargs = action.nargs
        is_default = False
        if not strings and nargs == OPTIONAL:
            is_default = option is None
            if is_default:
                value = action.default
            else:
                value = action.const
            if isinstance(value, str):
                if value == SUPPRESS:
                    return
                value = self._convert(action, value)
        elif not strings and nargs == ZERO_OR_MORE and option is None:
            is_default = True
            value = action.default
            if value is None:
                value = [""][:0]
            elif isinstance(value, str):
                if value == SUPPRESS:
                    return
                value = self._convert(action, value)
        elif nargs is None or nargs == OPTIONAL:
            value = self._convert(action, strings[0])
            self._check(action, value)
        else:
            value = [_single(self._convert(action, string)) for string in strings]
            if nargs != REMAINDER:
                for item in value:
                    self._check(action, item)
        self._clash(action, is_default)
        if action.deprecated and not is_default:
            self._deprecated(action, option)
        # There is one call, so that a method of the program gets one type for all.
        action(self._parser, self._namespace, value, option)

    def _deprecated(self, action, option):
        if option is not None:
            self._parser._warning(f"option '{option}' is deprecated")
        else:
            self._parser._warning(f"argument '{_error_name(action)}' is deprecated")

    def _clash(self, action, is_default):
        if is_default:
            return
        self._seen_with_value.append(action)
        for group in self._parser._exclusive:
            if action in group._members:
                for other in group._members:
                    if other is not action and other in self._seen_with_value:
                        raise ArgumentError(action, f"not allowed with argument {_error_name(other)}")

    def _convert(self, action, string):
        if action.type is None:
            return string
        try:
            return action.type(string)
        except ArgumentTypeError as problem:
            message = str(problem)
        except (TypeError, ValueError):
            message = f"invalid {_type_name(action)} value: {string!r}"
        raise ArgumentError(action, message)

    def _check(self, action, value):
        choices = action.choices
        if choices is not None:
            if value not in choices:
                names = ", ".join(_shown(action))
                raise ArgumentError(action, f"invalid choice: {value!r} (choose from {names})")


class FileType:
    def __init__(self, mode="r", bufsize=-1, encoding=None, errors=None):
        self._mode = mode
        self._encoding = encoding
        self.__name__ = f"FileType({mode!r})"

    def __call__(self, string):
        if string == "-":
            if "r" in self._mode:
                return _sys.stdin
            return _sys.stdout
        try:
            return open(string, self._mode, encoding=self._encoding)
        except OSError as problem:
            message = str(problem)
        raise ArgumentTypeError(f"can't open '{string}': {message}")
