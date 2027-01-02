
// ---- More methods of strings ----

/// Whether a table of `unicode.rs` has the character.
fn is_in(table: &Table, c: char) -> bool {
    let ends = table.ends.get_or_init(|| {
        let mut end = 0;
        table.lengths.iter().map(|length| { end += length; end }).collect()
    });
    ends.partition_point(|end| *end <= c as u32) % 2 == 1
}

fn is_printable(c: char) -> bool {
    if c.is_ascii() { !c.is_ascii_control() } else { !is_in(&UNPRINTABLE, c) }
}

fn is_identifier(text: &str) -> bool {
    let starts = |c: char| if c.is_ascii() { c.is_ascii_alphabetic() || c == '_' } else { is_in(&IDENTIFIER_START, c) };
    let mut chars = text.chars();
    chars.next().is_some_and(starts)
        && chars.all(|c| if c.is_ascii() { c.is_ascii_alphanumeric() || c == '_' } else { starts(c) || is_in(&IDENTIFIER_PART, c) })
}

/// Appends a character as it is compared without regard to case.
fn push_folded(c: char, out: &mut String) {
    match c {
        '\0'..='\x7f' | 'а'..='я' | 'А'..='Я' | 'à'..='ö' | 'ø'..='þ' | 'À'..='Ö' | 'Ø'..='Þ' => out.extend(quick_case(c, false)),
        'ẞ' => out.push_str("ss"),
        _ if is_newer_case(c) => out.push(c),
        // Cherokee is folded to upper case.
        'ı' | 'Ꭰ'..='Ᏽ' => out.push(c),
        'ᏸ'..='ᏽ' => out.extend(char::from_u32(c as u32 - 8)),
        'ꭰ'..='ꮿ' => out.extend(char::from_u32(c as u32 - 0xab70 + 0x13a0)),
        _ => out.extend(c.to_uppercase().flat_map(char::to_lowercase)),
    }
}

/// `expandtabs`
#[no_mangle]
pub unsafe extern "C" fn py_str_expand_tabs(s: *const PyStr, size: i64) -> *const PyStr {
    let mut out = String::with_capacity((*s).len);
    let mut column = 0;
    for c in text(s).chars() {
        match c {
            '\t' if size > 0 => {
                let missing = size - column % size;
                out.extend(std::iter::repeat(' ').take(missing as usize));
                column += missing;
            }
            '\t' => {}
            c => {
                column = if matches!(c, '\n' | '\r') { 0 } else { column + 1 };
                out.push(c);
            }
        }
    }
    new_str(&out)
}

#[no_mangle]
pub unsafe extern "C" fn py_str_casefold(s: *const PyStr) -> *const PyStr {
    let mut out = String::with_capacity((*s).len);
    text(s).chars().for_each(|c| push_folded(c, &mut out));
    new_str(&out)
}

/// `startswith` and `endswith` for the characters from `start` to `end`, with a
/// tuple of strings, or of bytes if the string stands for bytes.
#[no_mangle]
pub unsafe extern "C" fn py_str_matches(s: *const PyStr, parts: *const PyTuple, start: i64, end: i64, suffix: u8) -> u8 {
    let Some((_, range)) = char_range(s, start, end) else { return 0 };
    let fits = |part: &str| if suffix != 0 { range.ends_with(part) } else { range.starts_with(part) };
    let mut parts = tuple_items(parts).iter().enumerate().map(|(i, part)| (tuple_kind(parts, i), *part as *const PyStr));
    parts.any(|(kind, part)| match kind & 255 {
        KIND_BYTES => fits(&raw(part).iter().map(|byte| byte_char(*byte, false)).collect::<String>()),
        _ => fits(text(part)),
    }) as u8
}

/// `translate`: the table has the numbers of characters as keys.
#[no_mangle]
pub unsafe extern "C" fn py_str_translate(s: *const PyStr, table: *const PyDict, line: i64) -> *const PyStr {
    guard(|| {
        let entries = dict(table);
        let find = |c: char| {
            let index = PyDict::find_kind::<false>(table, hash_key(KIND_INT, c as u64), KIND_INT, c as u64)?;
            Some(resolve(entries.value_kind(), entries.entries[index].value))
        };
        let mut known = [const { None }; 128];
        let mut out = String::with_capacity((*s).len);
        for c in text(s).chars() {
            let found = match known.get_mut(c as usize) {
                Some(place) => *place.get_or_insert_with(|| find(c)),
                None => find(c),
            };
            match found {
                None => out.push(c),
                Some((KIND_NONE, _)) => {}
                Some((KIND_STR, value)) => out.push_str(text(value as *const PyStr)),
                Some((KIND_INT | KIND_BOOL, value)) => match u32::try_from(value as i64).ok().and_then(char::from_u32) {
                    Some(c) => out.push(c),
                    None => fail(line, "ValueError: character mapping must be in range(0x110000)"),
                },
                Some((KIND_BIG, _)) => fail(line, "ValueError: character mapping must be in range(0x110000)"),
                Some(_) => fail(line, "TypeError: character mapping must return integer, None or str"),
            }
        }
        new_str(&out)
    })
}

// ---- str.format ----

/// What `str` gives.
unsafe fn value_text(kind: i64, value: u64, out: &mut String) {
    match resolve(kind, value) {
        (KIND_STR, value) => out.push_str(text(value as *const PyStr)),
        (KIND_OBJECT, value) => push_owned(object_to_str(value as *mut PyObject), out),
        (kind, value) => value_repr(kind, value, out),
    }
}

/// Appends a new string and frees it.
unsafe fn push_owned(s: *const PyStr, out: &mut String) {
    check_raised();
    out.push_str(text(s));
    py_release(s as *mut PyStr);
}

/// What `format` gives.
unsafe fn format_value(kind: i64, value: u64, spec: &str, line: i64, out: &mut String) {
    let (kind, value) = resolve(kind, value);
    if spec.is_empty() {
        return value_text(kind, value, out);
    }
    let name = type_name(kind, value);
    let spec = new_str(spec);
    let result = catch(|| match kind {
        KIND_INT => py_format_int(value as i64, spec, line),
        KIND_BIG => py_format_big(value, spec, line),
        KIND_BOOL => py_format_bool(value as u8, spec, line),
        KIND_FLOAT => py_format_float(f64::from_bits(value), spec, line),
        KIND_COMPLEX => py_format_complex(value as *const PyStr, spec, line),
        KIND_STR => py_format_str(value as *const PyStr, spec, line),
        _ => fail(line, &format!("TypeError: unsupported format string passed to {name}.__format__")),
    });
    py_release(spec as *mut PyStr);
    match result {
        Ok(result) => push_owned(result, out),
        Err(raised) => resume_unwind(raised),
    }
}

/// A call of `str.format`.
struct Template {
    values: *const PyTuple,
    /// What the values are, separated by commas: nothing for one without a name, or
    /// its name, `*` for a tuple or list of such values, or `**` for a dict.
    layout: *const PyStr,
    /// Whether it is a call of `format_map`.
    mapping: bool,
    /// The number of the next value for `{}`. `None` before the first field, and -1 if
    /// the fields have numbers.
    next: Option<i64>,
    /// New strings that fields refer to.
    owned: Vec<*const PyStr>,
    line: i64,
}

impl Drop for Template {
    fn drop(&mut self) {
        self.owned.iter().for_each(|s| unsafe { py_release(*s as *mut PyStr) });
    }
}

impl Template {
    fn fail(&self, message: &str) -> ! {
        fail(self.line, message)
    }

    unsafe fn passed(&self) -> impl Iterator<Item = (&str, i64, u64)> {
        let values = self.values;
        let items = tuple_items(values).iter().enumerate();
        text(self.layout).split(',').zip(items).map(move |(name, (i, value))| {
            let (kind, value) = resolve(tuple_kind(values, i), *value);
            (name, kind, value)
        })
    }

    unsafe fn positional(&mut self, index: usize) -> (i64, u64) {
        if self.mapping {
            self.fail("ValueError: Format string contains positional fields");
        }
        let mut left = index;
        let unnamed = self.passed().filter(|(name, ..)| matches!(*name, "" | "*"));
        let passed: Vec<(bool, i64, u64)> = unnamed.map(|(name, kind, value)| (name.is_empty(), kind, value)).collect();
        for (is_one, kind, value) in passed {
            let count = match kind {
                _ if is_one => 1,
                KIND_TUPLE => tuple_items(value as *const PyTuple).len(),
                _ => items(value as *const PyList).len(),
            };
            if left < count {
                return if is_one { (kind, value) } else { self.item(kind, value, &left.to_string()) };
            }
            left -= count;
        }
        self.fail(&format!("IndexError: Replacement index {index} out of range for positional args tuple"))
    }

    unsafe fn named(&self, wanted: &str) -> (i64, u64) {
        for (name, kind, value) in self.passed() {
            if name == wanted {
                return (kind, value);
            }
            if name == "**" {
                if let Some(found) = self.key(value as *const PyDict, KIND_STR, wanted) {
                    return found;
                }
            }
        }
        self.missing(wanted)
    }

    fn missing(&self, key: &str) -> ! {
        missing_key(key, self.line)
    }

    /// Looks for a text, or for a number that is given as text.
    unsafe fn key(&self, container: *const PyDict, kind: i64, key: &str) -> Option<(i64, u64)> {
        let word = if kind == KIND_STR { new_str(key) as u64 } else { key.parse().ok()? };
        let found = catch(|| PyDict::find_kind::<false>(container, hash_key(kind, word), kind, word));
        if kind == KIND_STR {
            py_release(word as *mut PyStr);
        }
        let index = found.unwrap_or_else(|raised| resume_unwind(raised))?;
        let entries = dict(container);
        Some(resolve(entries.value_kind(), entries.entries[index].value))
    }

    /// `value[key]`, where a key of digits is a number.
    unsafe fn item(&mut self, kind: i64, value: u64, key: &str) -> (i64, u64) {
        let is_number = !key.is_empty() && key.bytes().all(|c| c.is_ascii_digit());
        let index: Option<usize> = if is_number { key.parse().ok() } else { None };
        let name = match kind {
            KIND_DICT => {
                let kind = if is_number { KIND_INT } else { KIND_STR };
                let found = self.key(value as *const PyDict, kind, key);
                return found.unwrap_or_else(|| if is_number { self.fail(&format!("KeyError: {key}")) } else { self.missing(key) });
            }
            KIND_LIST => "list",
            KIND_TUPLE => "tuple",
            KIND_STR => "string",
            _ => self.fail(&format!("TypeError: '{}' object is not subscriptable", type_name(kind, value))),
        };
        if !is_number {
            let problem = if kind == KIND_STR { ", not 'str'" } else { " or slices, not str" };
            self.fail(&format!("TypeError: {name} indices must be integers{problem}"));
        }
        let found = index.and_then(|index| match kind {
            KIND_LIST => Some(resolve((*(value as *const PyList)).kind, *items(value as *const PyList).get(index)?)),
            KIND_TUPLE => {
                let tuple = value as *const PyTuple;
                Some(resolve(tuple_kind(tuple, index), *tuple_items(tuple).get(index)?))
            }
            _ => {
                let c = char_str(text(value as *const PyStr).chars().nth(index)?);
                self.owned.push(c);
                Some((KIND_STR, c as u64))
            }
        });
        found.unwrap_or_else(|| self.fail(&format!("IndexError: {name} index out of range")))
    }

    /// The value of a field such as `0`, `name` or `0[key]`.
    unsafe fn field(&mut self, field: &str) -> (i64, u64) {
        let end = field.find(['.', '[']).unwrap_or(field.len());
        let (first, mut rest) = field.split_at(end);
        let is_number = first.bytes().all(|c| c.is_ascii_digit());
        let (mut kind, mut value) = if is_number {
            let index = match (first, self.next) {
                ("", Some(-1)) => {
                    self.fail("ValueError: cannot switch from manual field specification to automatic field numbering")
                }
                ("", next) => {
                    self.next = Some(next.unwrap_or(0) + 1);
                    next.unwrap_or(0) as usize
                }
                (_, Some(0..)) => {
                    self.fail("ValueError: cannot switch from automatic field numbering to manual field specification")
                }
                _ => {
                    self.next = Some(-1);
                    first.parse().unwrap_or_else(|_| self.fail("ValueError: Too many decimal digits in format string"))
                }
            };
            self.positional(index)
        } else {
            self.named(first)
        };
        while !rest.is_empty() {
            let Some(inside) = rest.strip_prefix('[') else {
                if !rest.starts_with('.') {
                    self.fail("ValueError: Only '.' or '[' may follow ']' in format field specifier");
                }
                let name = &rest[1..rest[1..].find(['.', '[']).map_or(rest.len(), |end| end + 1)];
                if name.is_empty() {
                    self.fail("ValueError: Empty attribute in format string");
                }
                if kind == KIND_OBJECT {
                    self.fail("NotImplementedError: an attribute in a format needs a format that is a constant");
                }
                self.fail(&format!("AttributeError: '{}' object has no attribute '{name}'", type_name(kind, value)));
            };
            let Some((key, after)) = inside.split_once(']') else { self.fail("ValueError: Missing ']' in format string") };
            if key.is_empty() {
                self.fail("ValueError: Empty attribute in format string");
            }
            (kind, value) = self.item(kind, value, key);
            rest = after;
        }
        (kind, value)
    }

    /// Fills in a format, which is inside of `depth` others.
    unsafe fn fill(&mut self, format: &str, depth: usize) -> String {
        if depth > 1 {
            self.fail("ValueError: Max string recursion exceeded");
        }
        let mut out = String::with_capacity(format.len());
        let mut rest = format;
        while let Some(at) = rest.find(['{', '}']) {
            out.push_str(&rest[..at]);
            let brace = &rest[at..at + 1];
            rest = &rest[at + 1..];
            if let Some(after) = rest.strip_prefix(brace) {
                out.push_str(brace);
                rest = after;
                continue;
            }
            if brace == "}" || rest.is_empty() {
                self.fail(&format!("ValueError: Single '{brace}' encountered in format string"));
            }
            // The name ends at the first of these that is not in brackets.
            let mut in_brackets = false;
            let end = rest.find(|c| {
                in_brackets = if in_brackets { c != ']' } else { c == '[' };
                !in_brackets && matches!(c, '{' | '}' | ':' | '!')
            });
            let Some(end) = end else { self.fail("ValueError: expected '}' before end of string") };
            let (name, mut kind_of_end) = (&rest[..end], rest.as_bytes()[end]);
            rest = &rest[end + 1..];
            if kind_of_end == b'{' {
                self.fail("ValueError: unexpected '{' in field name");
            }
            let mut conversion = None;
            if kind_of_end == b'!' {
                let mut chars = rest.chars();
                conversion = chars.next();
                if conversion.is_none() {
                    self.fail("ValueError: end of string while looking for conversion specifier");
                }
                match chars.next() {
                    Some(c @ ('}' | ':')) => kind_of_end = c as u8,
                    Some(_) => self.fail("ValueError: expected ':' after conversion specifier"),
                    None => self.fail("ValueError: unmatched '{' in format spec"),
                }
                rest = chars.as_str();
            }
            let mut spec = "";
            if kind_of_end == b':' {
                let mut open = 1;
                let end = rest.find(|c| {
                    open += (c == '{') as i32 - (c == '}') as i32;
                    open == 0
                });
                let Some(end) = end else { self.fail("ValueError: unmatched '{' in format spec") };
                spec = &rest[..end];
                rest = &rest[end + 1..];
            }
            let (kind, value) = self.field(name);
            let converted = conversion.map(|conversion| {
                let mut converted = String::new();
                match conversion {
                    's' => value_text(kind, value, &mut converted),
                    'r' | 'a' => value_repr(kind, value, &mut converted),
                    '!'..='~' => self.fail(&format!("ValueError: Unknown conversion specifier {conversion}")),
                    _ => self.fail(&format!("ValueError: Unknown conversion specifier \\x{:x}", conversion as u32)),
                }
                if conversion == 'a' { ascii(&converted) } else { converted }
            });
            let filled;
            if spec.contains(['{', '}']) {
                filled = self.fill(spec, depth + 1);
                spec = &filled;
            }
            match converted {
                Some(converted) if spec.is_empty() => out.push_str(&converted),
                Some(converted) => {
                    let converted = new_str(&converted);
                    let result = catch(|| format_value(KIND_STR, converted as u64, spec, self.line, &mut out));
                    py_release(converted as *mut PyStr);
                    result.unwrap_or_else(|raised| resume_unwind(raised));
                }
                None => format_value(kind, value, spec, self.line, &mut out),
            }
        }
        out.push_str(rest);
        out
    }
}

/// Replaces all characters that are not ASCII, for `!a` and `%a`.
fn ascii(text: &str) -> String {
    let escape = |c: char| match c as u32 {
        0..=0x7f => c.to_string(),
        n @ 0x80..=0xff => format!("\\x{n:02x}"),
        n @ 0x100..=0xffff => format!("\\u{n:04x}"),
        n => format!("\\U{n:08x}"),
    };
    text.chars().map(escape).collect()
}

/// `str.format`, and with `mapping` `str.format_map`.
#[no_mangle]
pub unsafe extern "C" fn py_str_format(
    format: *const PyStr, values: *const PyTuple, layout: *const PyStr, mapping: u8, line: i64,
) -> *const PyStr {
    guard(|| {
        let mut template = Template { values, layout, mapping: mapping != 0, next: None, owned: Vec::new(), line };
        new_str(&template.fill(text(format), 0))
    })
}
