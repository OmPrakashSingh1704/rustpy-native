
// ---- Complex numbers ----

// These are objects like strings, whose storage holds two floats.

type Complex = (f64, f64);

fn new_complex((real, imag): Complex) -> *const PyStr {
    let object = heap::allocate(16);
    unsafe {
        *(bytes(object) as *mut [f64; 2]) = [real, imag];
        (*object).len = 16;
    }
    object
}

unsafe fn complex(object: *const PyStr) -> Complex {
    check_alive(object);
    let [real, imag] = *(bytes(object) as *const [f64; 2]);
    (real, imag)
}

/// How complex numbers show floats.
fn part_repr(n: f64) -> String {
    let mut buffer = [0; 32];
    let text = float_repr(n, &mut buffer);
    text.strip_suffix(".0").unwrap_or(text).to_string()
}

fn complex_repr((real, imag): Complex) -> String {
    let second = part_repr(imag);
    if real == 0.0 && !real.is_sign_negative() {
        return format!("{second}j");
    }
    let sign = if second.starts_with('-') { "" } else { "+" };
    format!("({}{sign}{second}j)", part_repr(real))
}

/// The same number as a hash in CPython.
fn complex_hash((real, imag): Complex) -> i64 {
    let part = |n: f64| unsafe { hash_value(KIND_FLOAT, n.to_bits()) };
    match part(real).wrapping_add(part(imag).wrapping_mul(1_000_003)) {
        -1 => -2,
        hash => hash,
    }
}

fn complex_times(a: Complex, b: Complex) -> Complex {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

/// `None` if the divisor is zero.
fn complex_over(a: Complex, b: Complex) -> Option<Complex> {
    if b.0.abs() >= b.1.abs() {
        if b.0 == 0.0 {
            return None;
        }
        let ratio = b.1 / b.0;
        let size = b.0 + b.1 * ratio;
        return Some(((a.0 + a.1 * ratio) / size, (a.1 - a.0 * ratio) / size));
    }
    if b.1.abs() >= b.0.abs() {
        let ratio = b.0 / b.1;
        let size = b.0 * ratio + b.1;
        return Some(((a.0 * ratio + a.1) / size, (a.1 * ratio - a.0) / size));
    }
    Some((f64::NAN, f64::NAN))
}

fn complex_power(a: Complex, b: Complex) -> Option<Complex> {
    if b.1 == 0.0 && b.0 == b.0.floor() && b.0.abs() <= 100.0 {
        let count = b.0.abs() as u32;
        let (mut result, mut factor, mut mask) = ((1.0, 0.0), a, 1);
        while mask <= count {
            if count & mask != 0 {
                result = complex_times(result, factor);
            }
            mask <<= 1;
            factor = complex_times(factor, factor);
        }
        return if b.0 > 0.0 { Some(result) } else { complex_over((1.0, 0.0), result) };
    }
    if a == (0.0, 0.0) {
        return if b.1 != 0.0 || b.0 < 0.0 { None } else { Some((0.0, 0.0)) };
    }
    let size = a.0.hypot(a.1);
    let angle = py_math_atan2(a.1, a.0, 0);
    let (mut len, mut phase) = (pow(size, b.0), angle * b.0);
    if b.1 != 0.0 {
        len *= system_exp(-angle * b.1);
        phase += b.1 * system_ln(size);
    }
    Some((len * system_cos(phase), len * system_sin(phase)))
}

#[no_mangle]
pub extern "C" fn py_complex_new(real: f64, imag: f64) -> *const PyStr {
    new_complex((real, imag))
}

/// The real part, the imaginary part, or the size.
#[no_mangle]
pub unsafe extern "C" fn py_complex_part(object: *const PyStr, part: i64, line: i64) -> f64 {
    let (real, imag) = complex(object);
    match part {
        0 => real,
        1 => imag,
        _ => {
            let size = real.hypot(imag);
            if size.is_infinite() && real.is_finite() && imag.is_finite() {
                return raise(line, "OverflowError: absolute value too large");
            }
            size
        }
    }
}

/// `a op b`. The operator is `+`, `-`, `*`, `/`, `**`, or `complex(a, b)`, in
/// which `a` can be a number without an imaginary part.
#[no_mangle]
pub unsafe extern "C" fn py_complex_op(a: *const PyStr, b: *const PyStr, op: i64, line: i64) -> *const PyStr {
    let (a, b) = (complex(a), complex(b));
    new_complex(match op {
        0 => (a.0 + b.0, a.1 + b.1),
        1 => (a.0 - b.0, a.1 - b.1),
        2 => complex_times(a, b),
        3 => match complex_over(a, b) {
            Some(result) => result,
            None => return raise(line, "ZeroDivisionError: complex division by zero"),
        },
        5 => (a.0 - b.1, b.0 + a.1),
        6 => (a.0 - b.1, b.0),
        _ => match complex_power(a, b) {
            Some((real, imag)) if real.is_infinite() || imag.is_infinite() => {
                return raise(line, "OverflowError: complex exponentiation");
            }
            Some(result) => result,
            None => return raise(line, "ZeroDivisionError: 0.0 to a negative or complex power"),
        },
    })
}

/// `-z`, or the conjugate.
#[no_mangle]
pub unsafe extern "C" fn py_complex_neg(object: *const PyStr, conjugate: u8) -> *const PyStr {
    let (real, imag) = complex(object);
    new_complex((if conjugate != 0 { real } else { -real }, -imag))
}

#[no_mangle]
pub unsafe extern "C" fn py_complex_truthy(object: *const PyStr) -> u8 {
    (complex(object) != (0.0, 0.0)) as u8
}

/// Whether two values of any kinds are equal.
#[no_mangle]
pub unsafe extern "C" fn py_kinds_equal(first: i64, a: u64, second: i64, b: u64) -> u8 {
    kinds_equal(first, a, second, b) as u8
}

#[no_mangle]
pub unsafe extern "C" fn py_list_sum_complex(list: *const PyList, line: i64) -> *const PyStr {
    let mut sum = (0.0, 0.0);
    for item in items(list) {
        if *item == 0 {
            return raise(line, "TypeError: unsupported operand type(s) for +: 'complex' and 'NoneType'");
        }
        let (real, imag) = complex(*item as *const PyStr);
        sum = (sum.0 + real, sum.1 + imag);
    }
    new_complex(sum)
}

/// Reads `complex("1+2j")`.
#[no_mangle]
pub unsafe extern "C" fn py_str_to_complex(s: *const PyStr, line: i64) -> *const PyStr {
    guard(|| {
        let text = number_text(text(s));
        let inner = text.strip_prefix('(').and_then(|text| text.strip_suffix(')')).map_or(&text[..], str::trim);
        let number = |text: &str| -> Option<f64> {
            let digits = without_underscores(text)?;
            let bare = digits.trim_start_matches(['+', '-']).to_ascii_lowercase();
            let is_name = matches!(&bare[..], "inf" | "infinity" | "nan");
            (is_name || bare.starts_with(|c: char| c.is_ascii_digit() || c == '.')).then(|| digits.parse().ok())?
        };
        let imaginary = |text: &str| match text {
            "" | "+" => Some(1.0),
            "-" => Some(-1.0),
            text => number(text),
        };
        let parse = || match inner.strip_suffix(['j', 'J']) {
            None => Some((number(inner)?, 0.0)),
            Some(front) => {
                // The last sign that does not belong to an exponent.
                let letters = front.as_bytes();
                let is_split = |i: &usize| *i > 0 && matches!(letters[*i], b'+' | b'-') && !matches!(letters[*i - 1], b'e' | b'E');
                match (0..letters.len()).rev().find(is_split) {
                    Some(at) => Some((number(&front[..at])?, imaginary(&front[at..])?)),
                    None => Some((0.0, imaginary(front)?)),
                }
            }
        };
        match parse() {
            Some(result) => new_complex(result),
            None => fail(line, "ValueError: complex() arg is a malformed string"),
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_format_complex(object: *const PyStr, spec: *const PyStr, line: i64) -> *const PyStr {
    guard(|| {
        let (real, imag) = complex(object);
        if text(spec).is_empty() {
            return new_str(&complex_repr((real, imag)));
        }
        with_spec(spec, "complex", line, |spec| {
            if spec.align == '=' {
                fail(line, if spec.fill == '0' {
                    "ValueError: Zero padding is not allowed in complex format specifier"
                } else {
                    "ValueError: '=' alignment flag is not allowed in complex format specifier"
                });
            }
            let is_plain = spec.kind == ' ';
            let part = |n: f64, sign: char| {
                let kind = if is_plain && spec.precision.is_some() { 'g' } else { spec.kind };
                let result = format_float(n, &Spec { fill: ' ', align: '>', sign, width: 0, kind, ..*spec }, line);
                let mut out = text(result).to_string();
                py_release(result as *mut PyStr);
                if kind == ' ' && !spec.alternate {
                    out = out.strip_suffix(".0").map(str::to_string).unwrap_or(out);
                }
                out
            };
            let skip = is_plain && real == 0.0 && !real.is_sign_negative();
            let (first, second) = if skip { (String::new(), part(imag, spec.sign)) } else { (part(real, spec.sign), part(imag, '+')) };
            let (open, close) = if is_plain && !skip { ("(", "j)") } else { ("", "j") };
            spec.pad(&[], &[open, &first, &second, close])
        })
    })
}
