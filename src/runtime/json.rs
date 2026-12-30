// ---- The module `json` ----

// The runtime is one file, so this continues `rt.rs`.

/// Reads JSON. Every value in the result is a mixed one, as the type `Json` of the
/// compiler says; null is None.
struct JsonReader<'t> {
    text: &'t str,
    at: usize,
    depth: usize,
}

/// What is wrong, and the position in bytes.
type JsonError = (&'static str, usize);

/// CPython needs too much stack for more lists in lists.
const JSON_MAX_DEPTH: usize = 2998;
const JSON_TOO_DEEP: &str = "RecursionError: maximum recursion depth exceeded while decoding a JSON ";
const JSON_SURROGATE: &str = "ValueError: JSON with half of a surrogate pair is not supported";

struct JsonProblem(std::cell::UnsafeCell<(&'static str, i64)>);
// The program has one thread.
unsafe impl Sync for JsonProblem {}
static JSON_PROBLEM: JsonProblem = JsonProblem(std::cell::UnsafeCell::new(("", -1)));

impl JsonReader<'_> {
    fn peek(&self) -> u8 {
        self.text.as_bytes().get(self.at).copied().unwrap_or(0)
    }

    fn skip_space(&mut self) {
        while matches!(self.peek(), b' ' | b'\t' | b'\n' | b'\r') {
            self.at += 1;
        }
    }

    fn word(&mut self, word: &str) -> bool {
        let found = self.text.as_bytes()[self.at..].starts_with(word.as_bytes());
        self.at += if found { word.len() } else { 0 };
        found
    }

    /// The value here as a mixed one that the caller owns.
    unsafe fn value(&mut self, line: i64) -> Result<u64, JsonError> {
        let start = self.at;
        let (kind, value) = match self.peek() {
            b'"' => {
                self.at += 1;
                (KIND_STR, self.string()? as u64)
            }
            b'{' | b'[' if self.depth == JSON_MAX_DEPTH => {
                return Err((JSON_TOO_DEEP, start));
            }
            b'{' => (KIND_DICT, self.nested(Self::dict, line)?),
            b'[' => (KIND_LIST, self.nested(Self::list, line)?),
            b'n' if self.word("null") => return Ok(0),
            b't' if self.word("true") => (KIND_BOOL, 1),
            b'f' if self.word("false") => (KIND_BOOL, 0),
            b'N' if self.word("NaN") => (KIND_FLOAT, f64::NAN.to_bits()),
            b'I' if self.word("Infinity") => (KIND_FLOAT, f64::INFINITY.to_bits()),
            b'-' if self.word("-Infinity") => (KIND_FLOAT, f64::NEG_INFINITY.to_bits()),
            b'-' | b'0'..=b'9' => self.number(line)?,
            _ => return Err(("Expecting value", start)),
        };
        Ok(py_mixed_new(kind, value) as u64)
    }

    unsafe fn nested(&mut self, read: unsafe fn(&mut Self, i64) -> Result<u64, JsonError>, line: i64) -> Result<u64, JsonError> {
        self.depth += 1;
        self.at += 1;
        self.skip_space();
        let result = read(self, line);
        self.depth -= 1;
        result
    }

    unsafe fn list(&mut self, line: i64) -> Result<u64, JsonError> {
        let list = new_list(KIND_MIXED, Vec::new());
        let done = self.list_items(list, line);
        done.map(|()| list as u64).inspect_err(|_| py_list_release(list))
    }

    unsafe fn list_items(&mut self, list: *mut PyList, line: i64) -> Result<(), JsonError> {
        if self.peek() == b']' {
            self.at += 1;
            return Ok(());
        }
        loop {
            let item = self.value(line)?;
            py_list_append(list, item);
            self.skip_space();
            match self.peek() {
                b']' => {
                    self.at += 1;
                    return Ok(());
                }
                b',' => {}
                _ => return Err(("Expecting ',' delimiter", self.at)),
            }
            let comma = self.at;
            self.at += 1;
            self.skip_space();
            if self.peek() == b']' {
                return Err(("Illegal trailing comma before end of array", comma));
            }
        }
    }

    unsafe fn dict(&mut self, line: i64) -> Result<u64, JsonError> {
        let dict = py_dict_new(KIND_STR | KIND_MIXED << 8, 0);
        let done = self.dict_items(dict, line);
        done.map(|()| dict as u64).inspect_err(|_| py_dict_release(dict))
    }

    unsafe fn dict_items(&mut self, dict: *mut PyDict, line: i64) -> Result<(), JsonError> {
        if self.peek() == b'}' {
            self.at += 1;
            return Ok(());
        }
        loop {
            if self.peek() != b'"' {
                return Err(("Expecting property name enclosed in double quotes", self.at));
            }
            self.at += 1;
            let key = self.string()? as u64;
            let value = self.member(line).inspect_err(|_| py_release(key as *mut PyStr))?;
            let hash = hash_key(KIND_STR, key);
            match PyDict::find(dict, hash, key) {
                // The last one counts.
                Some(index) => {
                    let old = std::mem::replace(&mut (&mut (*dict).entries)[index].value, value);
                    py_mixed_release(old as *mut PyMixed);
                    py_release(key as *mut PyStr);
                }
                None => {
                    (*dict).insert(hash, key, value);
                }
            }
            self.skip_space();
            match self.peek() {
                b'}' => {
                    self.at += 1;
                    return Ok(());
                }
                b',' => {}
                _ => return Err(("Expecting ',' delimiter", self.at)),
            }
            let comma = self.at;
            self.at += 1;
            self.skip_space();
            if self.peek() == b'}' {
                return Err(("Illegal trailing comma before end of object", comma));
            }
        }
    }

    /// What follows a key.
    unsafe fn member(&mut self, line: i64) -> Result<u64, JsonError> {
        self.skip_space();
        if self.peek() != b':' {
            return Err(("Expecting ':' delimiter", self.at));
        }
        self.at += 1;
        self.skip_space();
        self.value(line)
    }

    unsafe fn number(&mut self, line: i64) -> Result<(i64, u64), JsonError> {
        let bytes = self.text.as_bytes();
        let start = self.at;
        let digits = |mut at: usize| {
            while bytes.get(at).is_some_and(u8::is_ascii_digit) {
                at += 1;
            }
            at
        };
        let first = start + (bytes[start] == b'-') as usize;
        let mut end = if bytes.get(first) == Some(&b'0') { first + 1 } else { digits(first) };
        if end == first {
            return Err(("Expecting value", start));
        }
        let whole = end;
        if bytes.get(end) == Some(&b'.') && digits(end + 1) > end + 1 {
            end = digits(end + 1);
        }
        if matches!(bytes.get(end), Some(b'e' | b'E')) {
            let exponent = end + 1 + matches!(bytes.get(end + 1), Some(b'+' | b'-')) as usize;
            if digits(exponent) > exponent {
                end = digits(exponent);
            }
        }
        self.at = end;
        let text = &self.text[start..end];
        if end > whole {
            return Ok((KIND_FLOAT, text.parse::<f64>().expect("checked").to_bits()));
        }
        if let Ok(value) = text.parse::<i64>() {
            return Ok((KIND_INT, value as u64));
        }
        if whole - first > most_digits() {
            return Err(("too many digits", whole - first));
        }
        let text = new_str(text) as *mut PyStr;
        let value = py_str_to_big(text, 10, line);
        py_release(text);
        Ok((KIND_BIG, value))
    }

    /// The text after a quote, which the caller owns.
    fn string(&mut self) -> Result<*const PyStr, JsonError> {
        let bytes = self.text.as_bytes();
        let start = self.at;
        let unterminated = Err(("Unterminated string starting at", start - 1));
        let mut out = String::new();
        loop {
            let from = self.at;
            while bytes.get(self.at).is_some_and(|byte| !matches!(byte, b'"' | b'\\' | 0..=0x1f)) {
                self.at += 1;
            }
            let plain = &self.text[from..self.at];
            match bytes.get(self.at) {
                None => return unterminated,
                Some(b'"') => {
                    self.at += 1;
                    if out.is_empty() {
                        return Ok(new_str(plain));
                    }
                    out.push_str(plain);
                    return Ok(new_str(&out));
                }
                Some(b'\\') => out.push_str(plain),
                Some(_) => return Err(("Invalid control character at", self.at)),
            }
            let Some(escape) = bytes.get(self.at + 1) else { return unterminated };
            self.at += 2;
            out.push(match escape {
                b'"' => '"',
                b'\\' => '\\',
                b'/' => '/',
                b'b' => '\u{8}',
                b'f' => '\u{c}',
                b'n' => '\n',
                b'r' => '\r',
                b't' => '\t',
                b'u' => {
                    let mut code = self.code()?;
                    if (0xD800..0xDC00).contains(&code) && bytes[self.at..].starts_with(b"\\u") {
                        self.at += 2;
                        let second = self.code()?;
                        if !(0xDC00..0xE000).contains(&second) {
                            return Err((JSON_SURROGATE, 0));
                        }
                        code = 0x10000 + ((code - 0xD800) << 10) + (second - 0xDC00);
                    }
                    match char::from_u32(code) {
                        Some(c) => c,
                        None => return Err((JSON_SURROGATE, 0)),
                    }
                }
                _ => return Err(("Invalid \\escape", self.at - 2)),
            });
        }
    }

    /// Four hexadecimal digits.
    fn code(&mut self) -> Result<u32, JsonError> {
        let digits = self.text.as_bytes().get(self.at..self.at + 4).filter(|digits| digits.iter().all(u8::is_ascii_hexdigit));
        let Some(digits) = digits else { return Err(("Invalid \\uXXXX escape", self.at - 1)) };
        self.at += 4;
        Ok(digits.iter().fold(0, |code, digit| code << 4 | (*digit as char).to_digit(16).expect("checked")))
    }
}

/// The value in a text. If there is none, the result is None, and the functions
/// below say what is wrong.
#[no_mangle]
pub unsafe extern "C" fn py_json_read(source: *const PyStr, line: i64) -> *mut PyMixed {
    let mut reader = JsonReader { text: text(source), at: 0, depth: 0 };
    *JSON_PROBLEM.0.get() = ("", -1);
    reader.skip_space();
    let result = reader.value(line).and_then(|value| {
        reader.skip_space();
        if reader.at == reader.text.len() {
            return Ok(value);
        }
        py_mixed_release(value as *mut PyMixed);
        Err(("Extra data", reader.at))
    });
    match result {
        Ok(value) => value as *mut PyMixed,
        Err((JSON_TOO_DEEP, at)) => {
            let what = if reader.text.as_bytes()[at] == b'{' { "object" } else { "array" };
            raise(line, &format!("{JSON_TOO_DEEP}{what} from a unicode string"))
        }
        Err((JSON_SURROGATE, _)) => raise(line, JSON_SURROGATE),
        Err(("too many digits", count)) => {
            let most = most_digits();
            raise(line, &format!("ValueError: Exceeds the limit ({most} digits) for integer string conversion: value has {count} digits; {LIMIT_ADVICE}"))
        }
        Err((message, at)) => {
            *JSON_PROBLEM.0.get() = (message, reader.text[..at].chars().count() as i64);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_json_problem(_line: i64) -> *const PyStr {
    new_str((*JSON_PROBLEM.0.get()).0)
}

/// The position of the problem, or -1.
#[no_mangle]
pub unsafe extern "C" fn py_json_problem_place(_line: i64) -> i64 {
    (*JSON_PROBLEM.0.get()).1
}

/// What each call of `dumps` has written so far. The function for `default` can call
/// it as well.
static JSON_OUT: Single<Vec<String>> = Single(std::cell::UnsafeCell::new(Vec::new()));

unsafe fn json_out() -> &'static mut String {
    (*JSON_OUT.0.get()).last_mut().expect("`dumps` begins")
}

#[no_mangle]
pub unsafe extern "C" fn py_json_begin(_line: i64) {
    (*JSON_OUT.0.get()).push(String::new());
}

#[no_mangle]
pub unsafe extern "C" fn py_json_result(_line: i64) -> *const PyStr {
    new_str(json_out())
}

#[no_mangle]
pub unsafe extern "C" fn py_json_end(_line: i64) {
    (*JSON_OUT.0.get()).pop();
}

#[no_mangle]
pub unsafe extern "C" fn py_json_put(value: *const PyStr, _line: i64) {
    json_out().push_str(text(value));
}

#[no_mangle]
pub unsafe extern "C" fn py_json_put_int(value: i64, _line: i64) {
    json_out().push_str(int_repr(value, &mut [0; 20]));
}

#[no_mangle]
pub unsafe extern "C" fn py_json_put_int_big(value: u64, _line: i64) {
    guard(|| big_repr(value, json_out()))
}

/// Only for finite ones.
#[no_mangle]
pub unsafe extern "C" fn py_json_put_float(value: f64, _line: i64) {
    json_out().push_str(&float_repr(value));
}

/// Writes a text as JSON has it.
#[no_mangle]
pub unsafe extern "C" fn py_json_put_quoted(value: *const PyStr, ascii: u8, _line: i64) {
    let out = json_out();
    out.push('"');
    let mut rest = text(value);
    // Most characters stay as they are.
    while let Some(at) = rest.bytes().position(|byte| !matches!(byte, b' '..=b'~') || matches!(byte, b'"' | b'\\')) {
        out.push_str(&rest[..at]);
        let c = rest[at..].chars().next().expect("found one");
        rest = &rest[at + c.len_utf8()..];
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            _ if ascii != 0 && c > '~' || c < ' ' => {
                for unit in c.encode_utf16(&mut [0; 2]) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
            }
            _ => out.push(c),
        }
    }
    out.push_str(rest);
    out.push('"');
}

/// A list or dict whose items are being shown or compared. Loaded data can contain
/// itself, or be too deep for the stack.
struct Inside {
    /// Others need no protection.
    counts: bool,
}

static INSIDE: Single<Vec<usize>> = Single(std::cell::UnsafeCell::new(Vec::new()));

impl Inside {
    const PLAIN: Inside = Inside { counts: false };

    /// Nothing if it is being shown already.
    fn show(container: usize) -> Option<Inside> {
        let inside = unsafe { &mut *INSIDE.0.get() };
        if inside.contains(&container) {
            return None;
        }
        Some(Self::enter(container, "while getting the repr of an object"))
    }

    fn compare() -> Inside {
        Self::enter(0, "in comparison")
    }

    fn enter(container: usize, what: &str) -> Inside {
        let inside = unsafe { &mut *INSIDE.0.get() };
        if inside.len() == JSON_MAX_DEPTH {
            fail(0, &format!("RecursionError: maximum recursion depth exceeded {what}"));
        }
        inside.push(container);
        Inside { counts: true }
    }
}

impl Drop for Inside {
    fn drop(&mut self) {
        if self.counts {
            unsafe { (*INSIDE.0.get()).pop() };
        }
    }
}
