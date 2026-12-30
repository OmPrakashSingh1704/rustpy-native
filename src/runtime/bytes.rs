
// ---- Bytes ----

// Bytes look like strings, except that their contents need not be UTF-8 and
// `chars` is always `len`. Most methods work on a text in which every byte is
// one character: ASCII characters stand for themselves. All others, and the few
// that only text counts as white space, become private characters, which are
// neither letters nor anything else.

/// Must match `lexer::byte_char`.
const PRIVATE: u32 = 0xF700;

unsafe fn raw<'a>(s: *const PyStr) -> &'a [u8] {
    check_alive(s);
    std::slice::from_raw_parts(bytes(s), (*s).len)
}

fn new_bytes(data: &[u8]) -> *const PyStr {
    let s = heap::allocate(data.len());
    unsafe {
        std::ptr::copy_nonoverlapping(data.as_ptr(), bytes(s), data.len());
        ((*s).len, (*s).chars) = (data.len(), data.len());
    }
    s
}

fn byte_char(byte: u8, lines: bool) -> char {
    let special = byte >= 0x80 || (0x1C..0x20).contains(&byte) || lines && matches!(byte, 0x0B | 0x0C);
    if special { char::from_u32(PRIVATE + byte as u32).unwrap() } else { byte as char }
}

/// The text that stands for bytes. With `lines`, only `\n` and `\r` are the end
/// of a line in it.
#[no_mangle]
pub unsafe extern "C" fn py_bytes_to_text(s: *const PyStr, lines: u8) -> *const PyStr {
    let data = raw(s);
    if data.iter().all(|byte| byte_char(*byte, lines != 0) as u32 == *byte as u32) {
        py_retain(s as *mut PyStr);
        return s;
    }
    new_str(&data.iter().map(|byte| byte_char(*byte, lines != 0)).collect::<String>())
}

#[no_mangle]
pub unsafe extern "C" fn py_bytes_from_text(s: *const PyStr) -> *const PyStr {
    if (*s).chars == (*s).len {
        py_retain(s as *mut PyStr);
        return s;
    }
    new_bytes(&text(s).chars().map(|c| c as u32 as u8).collect::<Vec<u8>>())
}

/// Converts the items of a list of bytes to text, or back.
#[no_mangle]
pub unsafe extern "C" fn py_bytes_list(list: *const PyList) -> *mut PyList {
    if (*list).kind == KIND_BYTES {
        return new_list(KIND_STR, items(list).iter().map(|item| py_bytes_to_text(*item as *const PyStr, 0) as u64).collect());
    }
    new_list(KIND_BYTES, items(list).iter().map(|item| py_bytes_from_text(*item as *const PyStr) as u64).collect())
}

#[no_mangle]
pub unsafe extern "C" fn py_bytes_items(s: *const PyStr) -> *mut PyList {
    new_list(KIND_INT, raw(s).iter().map(|byte| *byte as u64).collect())
}

#[no_mangle]
pub unsafe extern "C" fn py_bytes_of_list(list: *const PyList, line: i64) -> *const PyStr {
    guard(|| {
        let byte = |item: &u64| match resolve((*list).kind, *item) {
            (KIND_INT | KIND_BOOL, value @ 0..256) => value as u8,
            _ => fail(line, "ValueError: bytes must be in range(0, 256)"),
        };
        new_bytes(&items(list).iter().map(byte).collect::<Vec<u8>>())
    })
}

#[no_mangle]
pub extern "C" fn py_bytes_zeros(count: i64, line: i64) -> *const PyStr {
    guard(|| match usize::try_from(count) {
        Ok(count) if (count as u64) < 1 << 40 => new_bytes(&vec![0; count]),
        Ok(_) => fail(line, "MemoryError"),
        Err(_) => fail(line, "ValueError: negative count"),
    })
}

/// One byte, as text.
#[no_mangle]
pub extern "C" fn py_bytes_of_int(value: i64, line: i64) -> *const PyStr {
    guard(|| match u8::try_from(value) {
        Ok(byte) => new_str(byte_char(byte, false).encode_utf8(&mut [0; 4])),
        Err(_) => fail(line, "ValueError: byte must be in range(0, 256)"),
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_bytes_index(s: *const PyStr, index: i64, line: i64) -> i64 {
    let data = raw(s);
    let index = if index < 0 { index + data.len() as i64 } else { index };
    match usize::try_from(index).ok().and_then(|index| data.get(index)) {
        Some(byte) => *byte as i64,
        None => raise(line, "IndexError: index out of range"),
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_bytes_is_ascii(s: *const PyStr) -> u8 {
    raw(s).is_ascii() as u8
}

fn bytes_repr(data: &[u8], out: &mut String) {
    let quote = if data.contains(&b'\'') && !data.contains(&b'"') { '"' } else { '\'' };
    out.push('b');
    out.push(quote);
    for byte in data {
        match *byte {
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            b'\\' => out.push_str("\\\\"),
            byte if byte as char == quote => out.extend(['\\', quote]),
            b' '..=b'~' => out.push(*byte as char),
            _ => out.push_str(&format!("\\x{byte:02x}")),
        }
    }
    out.push(quote);
}

#[no_mangle]
pub unsafe extern "C" fn py_bytes_repr(s: *const PyStr) -> *const PyStr {
    let mut out = String::new();
    bytes_repr(raw(s), &mut out);
    new_str(&out)
}

#[derive(Clone, Copy, PartialEq)]
enum Encoding {
    Utf8,
    Ascii,
    Latin1,
}

fn encoding(name: &str, line: i64) -> Encoding {
    match name.to_lowercase().replace(['_', ' '], "-").as_str() {
        "utf-8" | "utf8" | "u8" | "utf" | "cp65001" => Encoding::Utf8,
        "ascii" | "us-ascii" | "646" => Encoding::Ascii,
        "latin-1" | "latin1" | "iso-8859-1" | "iso8859-1" | "l1" | "latin" | "8859" | "cp819" => Encoding::Latin1,
        _ => fail(line, &format!("LookupError: unknown encoding: {name}")),
    }
}

/// Why the bytes at the start of an invalid part are not UTF-8.
fn utf8_problem(error: &std::str::Utf8Error, data: &[u8]) -> &'static str {
    match error.error_len() {
        None => "unexpected end of data",
        Some(_) if !(0xC2..0xF5).contains(&data[error.valid_up_to()]) => "invalid start byte",
        Some(_) => "invalid continuation byte",
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_bytes_decode(
    s: *const PyStr, name: *const PyStr, errors: *const PyStr, line: i64,
) -> *const PyStr {
    guard(|| {
        let (data, errors) = (raw(s), text(errors));
        let encoding = encoding(text(name), line);
        if encoding == Encoding::Latin1 {
            return new_str(&data.iter().map(|byte| *byte as char).collect::<String>());
        }
        let limit = if encoding == Encoding::Ascii { data.iter().position(|b| *b >= 0x80) } else { None };
        let valid = if limit.is_some() { None } else { Some(std::str::from_utf8(data)) };
        match (valid, errors) {
            (Some(Ok(text)), _) => new_str(text),
            (Some(_), "ignore") => new_str(&data.utf8_chunks().map(|chunk| chunk.valid()).collect::<String>()),
            (Some(_), "replace") => new_str(&String::from_utf8_lossy(data)),
            (None, "ignore") => new_str(&data.iter().filter(|b| b.is_ascii()).map(|b| *b as char).collect::<String>()),
            (None, "replace") => {
                new_str(&data.iter().map(|b| if b.is_ascii() { *b as char } else { '\u{fffd}' }).collect::<String>())
            }
            (Some(Err(error)), "strict") => {
                let at = error.valid_up_to();
                let reason = utf8_problem(&error, data);
                let what = match error.error_len().unwrap_or(data.len() - at) {
                    1 => format!("byte 0x{:02x} in position {at}", data[at]),
                    count => format!("bytes in position {at}-{}", at + count - 1),
                };
                fail(line, &format!("UnicodeDecodeError: 'utf-8' codec can't decode {what}: {reason}"))
            }
            (None, "strict") => {
                let at = limit.unwrap_or(0);
                let byte = data[at];
                fail(line, &format!(
                    "UnicodeDecodeError: 'ascii' codec can't decode byte 0x{byte:02x} in position {at}: ordinal not in range(128)"
                ))
            }
            (_, other) => fail(line, &format!("LookupError: unknown error handler name '{other}'")),
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_str_encode(
    s: *const PyStr, name: *const PyStr, errors: *const PyStr, line: i64,
) -> *const PyStr {
    guard(|| {
        let encoding = encoding(text(name), line);
        let (limit, name) = match encoding {
            Encoding::Utf8 => return new_bytes(text(s).as_bytes()),
            Encoding::Ascii => (0x80, "ascii"),
            Encoding::Latin1 => (0x100, "latin-1"),
        };
        let mut out = Vec::new();
        for (at, c) in text(s).chars().enumerate() {
            match text(errors) {
                _ if (c as u32) < limit => out.push(c as u32 as u8),
                "ignore" => {}
                "replace" => out.push(b'?'),
                "strict" => {
                    let count = text(s).chars().skip(at).take_while(|c| *c as u32 >= limit).count();
                    let what = if count > 1 {
                        format!("characters in position {at}-{}", at + count - 1)
                    } else {
                        let code = match c as u32 {
                            code @ ..=0xFF => format!("\\x{code:02x}"),
                            code @ ..=0xFFFF => format!("\\u{code:04x}"),
                            code => format!("\\U{code:08x}"),
                        };
                        format!("character '{code}' in position {at}")
                    };
                    fail(line, &format!("UnicodeEncodeError: '{name}' codec can't encode {what}: ordinal not in range({limit})"))
                }
                other => fail(line, &format!("LookupError: unknown error handler name '{other}'")),
            }
        }
        new_bytes(&out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_bytes_hex(s: *const PyStr) -> *const PyStr {
    new_str(&raw(s).iter().map(|byte| format!("{byte:02x}")).collect::<String>())
}

#[no_mangle]
pub unsafe extern "C" fn py_bytes_from_hex(s: *const PyStr, line: i64) -> *const PyStr {
    guard(|| {
        let chars: Vec<char> = text(s).chars().collect();
        let mut out = Vec::new();
        let mut at = 0;
        while at < chars.len() {
            if matches!(chars[at], ' ' | '\t'..='\r') {
                at += 1;
                continue;
            }
            let digit = |at: usize| match chars.get(at).and_then(|c| c.to_digit(16)) {
                Some(digit) => digit as u8,
                None => fail(line, &format!("ValueError: non-hexadecimal number found in fromhex() arg at position {at}")),
            };
            out.push(digit(at) << 4 | digit(at + 1));
            at += 2;
        }
        new_bytes(&out)
    })
}

unsafe fn is_little(order: *const PyStr, line: i64) -> bool {
    match text(order) {
        "little" => true,
        "big" => false,
        _ => fail(line, "ValueError: byteorder must be either 'little' or 'big'"),
    }
}

/// The parts of `partition`.
#[no_mangle]
pub unsafe extern "C" fn py_bytes_tuple(tuple: *const PyTuple) -> *mut PyTuple {
    let result = new_tuple([KIND_BYTES as u8; 3].as_ptr(), 3);
    for (i, item) in tuple_items(tuple).iter().enumerate() {
        *(result.add(1) as *mut u64).add(i) = py_bytes_from_text(*item as *const PyStr) as u64;
    }
    result
}
