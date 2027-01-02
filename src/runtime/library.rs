
// Functions for library modules, see `src/library`. This is the second part of
// the runtime library; the driver puts it after `rt.rs`. The functions must
// match the table `NATIVES` in `mod.rs`.

// ---- math ----

/// Rust can bring its own versions of mathematical functions, which are off in
/// the last digits at times. So take those of the system, as CPython does.
#[cfg(all(windows, target_env = "gnu"))]
unsafe fn system_function(name: &std::ffi::CStr) -> *mut std::ffi::c_void {
    use std::ffi::{c_char, c_void};
    extern "system" {
        fn LoadLibraryA(name: *const c_char) -> *mut c_void;
        fn GetProcAddress(library: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    let library = LoadLibraryA(c"ucrtbase.dll".as_ptr());
    if library.is_null() { library } else { GetProcAddress(library, name.as_ptr()) }
}

#[cfg(any(all(target_os = "linux", target_env = "gnu"), target_os = "macos"))]
unsafe fn system_function(name: &std::ffi::CStr) -> *mut std::ffi::c_void {
    use std::ffi::{c_char, c_int, c_void};
    extern "C" {
        fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    const RTLD_LAZY: c_int = 1;
    let library = if cfg!(target_os = "macos") { c"/usr/lib/libSystem.B.dylib" } else { c"libm.so.6" };
    let library = dlopen(library.as_ptr(), RTLD_LAZY);
    if library.is_null() { library } else { dlsym(library, name.as_ptr()) }
}

#[cfg(not(any(
    all(windows, target_env = "gnu"),
    all(target_os = "linux", target_env = "gnu"),
    target_os = "macos"
)))]
unsafe fn system_function(_name: &std::ffi::CStr) -> *mut std::ffi::c_void {
    std::ptr::null_mut()
}

/// Checks the result as CPython does.
fn math_result(result: f64, finite: bool, any_nan: bool, can_overflow: bool, line: i64) -> f64 {
    if result.is_nan() && !any_nan || result.is_infinite() && finite && !can_overflow {
        return raise(line, "ValueError: math domain error");
    }
    if result.is_infinite() && finite {
        return raise(line, "OverflowError: math range error");
    }
    result
}

macro_rules! math_functions {
    ($($name:ident $plain:ident $system:literal $function:expr, $can_overflow:literal;)*) => {$(
        #[allow(dead_code)]
        fn $plain(x: f64) -> f64 {
            type Function = extern "C" fn(f64) -> f64;
            static FOUND: std::sync::OnceLock<Option<Function>> = std::sync::OnceLock::new();
            // A null address becomes `None`.
            let found = FOUND.get_or_init(|| unsafe {
                std::mem::transmute::<*mut std::ffi::c_void, Option<Function>>(system_function($system))
            });
            let function: fn(f64) -> f64 = $function;
            found.map_or_else(|| function(x), |found| found(x))
        }

        #[no_mangle]
        pub extern "C" fn $name(x: f64, line: i64) -> f64 {
            math_result($plain(x), x.is_finite(), x.is_nan(), $can_overflow, line)
        }
    )*};
}

math_functions! {
    py_math_acos system_acos c"acos" f64::acos, false;
    py_math_acosh system_acosh c"acosh" f64::acosh, false;
    py_math_asin system_asin c"asin" f64::asin, false;
    py_math_asinh system_asinh c"asinh" f64::asinh, false;
    py_math_atan system_atan c"atan" f64::atan, false;
    py_math_atanh system_atanh c"atanh" f64::atanh, false;
    py_math_cbrt system_cbrt c"cbrt" f64::cbrt, false;
    py_math_cos system_cos c"cos" f64::cos, false;
    py_math_cosh system_cosh c"cosh" f64::cosh, true;
    py_math_exp system_exp c"exp" f64::exp, true;
    py_math_exp2 system_exp2 c"exp2" f64::exp2, true;
    py_math_expm1 system_exp_m1 c"expm1" f64::exp_m1, true;
    py_math_log system_ln c"log" f64::ln, false;
    py_math_log10 system_log10 c"log10" f64::log10, false;
    py_math_log1p system_ln_1p c"log1p" f64::ln_1p, false;
    py_math_log2 system_log2 c"log2" f64::log2, false;
    py_math_sin system_sin c"sin" f64::sin, false;
    py_math_sinh system_sinh c"sinh" f64::sinh, true;
    py_math_tan system_tan c"tan" f64::tan, false;
    py_math_tanh system_tanh c"tanh" f64::tanh, false;
}

#[no_mangle]
pub extern "C" fn py_math_sqrt(x: f64, line: i64) -> f64 {
    math_result(x.sqrt(), x.is_finite(), x.is_nan(), false, line)
}

#[no_mangle]
pub extern "C" fn py_math_fabs(x: f64, _line: i64) -> f64 {
    x.abs()
}

#[no_mangle]
pub extern "C" fn py_math_atan2(y: f64, x: f64, _line: i64) -> f64 {
    type Function = extern "C" fn(f64, f64) -> f64;
    static FOUND: std::sync::OnceLock<Option<Function>> = std::sync::OnceLock::new();
    let found = FOUND.get_or_init(|| unsafe {
        std::mem::transmute::<*mut std::ffi::c_void, Option<Function>>(system_function(c"atan2"))
    });
    found.map_or_else(|| y.atan2(x), |found| found(y, x))
}

#[no_mangle]
pub extern "C" fn py_math_copysign(x: f64, y: f64, _line: i64) -> f64 {
    x.copysign(y)
}

#[no_mangle]
pub extern "C" fn py_math_fmod(x: f64, y: f64, line: i64) -> f64 {
    math_result(x % y, x.is_finite(), x.is_nan() || y.is_nan(), false, line)
}

#[no_mangle]
pub extern "C" fn py_math_pow(x: f64, y: f64, line: i64) -> f64 {
    let finite = x.is_finite() && y.is_finite();
    math_result(pow(x, y), finite, x.is_nan() || y.is_nan(), x != 0.0, line)
}

unsafe fn floats(list: *const PyList) -> Vec<f64> {
    std::slice::from_raw_parts((*list).items, (*list).len).iter().map(|item| f64::from_bits(*item)).collect()
}

/// The exact sum of two numbers, as a rounded sum and an error.
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let sum = a + b;
    let other = sum - a;
    (sum, (a - (sum - other)) + (b - other))
}

/// Adds numbers exactly, and rounds only once.
fn exact_sum(values: impl Iterator<Item = f64>) -> f64 {
    // Parts that do not overlap, from small to large; their sum is exact.
    let mut parts: Vec<f64> = Vec::new();
    for mut x in values {
        let mut kept = 0;
        for i in 0..parts.len() {
            let (sum, error) = two_sum(x, parts[i]);
            if error != 0.0 {
                parts[kept] = error;
                kept += 1;
            }
            x = sum;
        }
        parts.truncate(kept);
        parts.push(x);
    }
    let Some(mut high) = parts.pop() else { return 0.0 };
    let mut low = 0.0;
    while let Some(part) = parts.pop() {
        (high, low) = two_sum(high, part);
        if low != 0.0 {
            break;
        }
    }
    // Half a unit in the last place rounds to even only if nothing follows.
    if let Some(next) = parts.last() {
        if (low < 0.0 && *next < 0.0) || (low > 0.0 && *next > 0.0) {
            let twice = low * 2.0;
            let rounded = high + twice;
            if twice == rounded - high {
                high = rounded;
            }
        }
    }
    high
}

#[no_mangle]
pub unsafe extern "C" fn py_math_fsum(list: *const PyList, line: i64) -> f64 {
    let values = floats(list);
    if values.iter().any(|x| !x.is_finite()) {
        let sum: f64 = values.iter().filter(|x| !x.is_finite()).sum();
        if sum.is_nan() && !values.iter().any(|x| x.is_nan()) {
            return raise(line, "ValueError: -inf + inf in fsum");
        }
        return sum;
    }
    let sum = exact_sum(values.into_iter());
    if sum.is_finite() { sum } else { raise(line, "OverflowError: intermediate overflow in fsum") }
}

/// The length of a vector.
#[no_mangle]
pub unsafe extern "C" fn py_math_norm(list: *const PyList, _line: i64) -> f64 {
    // Read in place: copies would cost more than the rest for few numbers.
    let items = std::slice::from_raw_parts((*list).items, (*list).len);
    let values = || items.iter().map(|item| f64::from_bits(*item));
    if values().any(|x| x.is_infinite()) {
        return f64::INFINITY;
    }
    let max = values().fold(0.0, |max: f64, x| if x.is_nan() || x == 0.0 { max } else { max.max(x.abs()) });
    if values().any(|x| x.is_nan()) || max == 0.0 {
        return if max == 0.0 && !values().any(|x| x.is_nan()) { 0.0 } else { f64::NAN };
    }
    // Scaling by a power of two is exact, and avoids overflow. Two steps, as
    // the inverse of a tiny number would be infinite.
    let exponent = max.log2().floor().clamp(-1000.0, 1000.0) as i32;
    let (scale, back) = (2f64.powi(-exponent), 2f64.powi(exponent));
    let square = |x: f64| {
        // `mul_add` gives the error of the product exactly.
        let product = x * x;
        [product, x.mul_add(x, -product)]
    };
    let scaled = || values().map(|x| x * scale);
    let root = exact_sum(scaled().flat_map(square)).sqrt();
    // One step of Newton's method with the exact remainder.
    let [product, error] = square(root);
    let rest = exact_sum(scaled().flat_map(square).chain([-product, -error]));
    (root + rest / (2.0 * root)) * back
}

math_functions! {
    py_math_erf system_erf c"erf" erf, true;
    py_math_erfc system_erfc c"erfc" erfc, true;
}

/// The error function, for systems that do not bring one.
fn erf(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    let size = x.abs();
    if size < 1.5 {
        // Its power series, from the smallest part on.
        let sum = (1..=25).rev().fold(0.0, |sum, i| 2.0 + x * x * sum / (i as f64 + 0.5));
        return sum * x * (-x * x).exp() / std::f64::consts::PI.sqrt();
    }
    (1.0 - erfc(size)).copysign(x)
}

/// `1 - erf(x)`, but exact also where that is almost 0.
fn erfc(x: f64) -> f64 {
    if x.is_nan() || x.abs() < 1.5 {
        return 1.0 - erf(x);
    }
    let (size, square) = (x.abs(), x * x);
    let mut result = 0.0;
    if size < 30.0 {
        // A continued fraction.
        let (mut a, mut step) = (0.0, 0.5);
        let (mut p, mut last_p, mut q, mut last_q) = (1.0, 0.0, step + square, 1.0);
        for _ in 0..50 {
            a += step;
            step += 2.0;
            let b = step + square;
            (p, last_p) = (b * p - a * last_p, p);
            (q, last_q) = (b * q - a * last_q, q);
        }
        result = p / q * size * (-square).exp() / std::f64::consts::PI.sqrt();
    }
    if x > 0.0 { result } else { 2.0 - result }
}

/// `sin(pi * x)`, exact also near integers.
fn sin_pi(x: f64) -> f64 {
    use std::f64::consts::PI;
    let y = x.abs() % 2.0;
    let result = match (2.0 * y).round() as i64 {
        0 => system_sin(PI * y),
        1 => system_cos(PI * (y - 0.5)),
        2 => system_sin(PI * (1.0 - y)),
        3 => -system_cos(PI * (y - 1.5)),
        _ => system_sin(PI * (y - 2.0)),
    };
    1f64.copysign(x) * result
}

// The gamma function as in CPython, with the approximation of Lanczos.
const LANCZOS_G: f64 = 6.024680040776729583740234375;
const LANCZOS_ABOVE: [f64; 13] = [
    23531376880.410759688572007674451636754734846804940,
    42919803642.649098768957899047001988850926355848959,
    35711959237.355668049440185451547166705960488635843,
    17921034426.037209699919755754458931112671403265390,
    6039542586.3520280050642916443072979210699388420708,
    1439720407.3117216736632230727949123939715485786772,
    248874557.86205415651146038641322942321632125127801,
    31426415.585400194380614231628318205362874684987640,
    2876370.6289353724412254090516208496135991145378768,
    186056.26539522349504029498971604569928220784236328,
    8071.6720023658162106380029022722506138218516325024,
    210.82427775157934587250973392071336271166969580291,
    2.5066282746310002701649081771338373386264310793408,
];
const LANCZOS_BELOW: [f64; 13] = [
    0.0, 39916800.0, 120543840.0, 150917976.0, 105258076.0, 45995730.0, 13339535.0, 2637558.0, 357423.0, 32670.0,
    1925.0, 66.0, 1.0,
];

fn lanczos_sum(x: f64) -> f64 {
    let (mut above, mut below) = (0.0, 0.0);
    if x < 5.0 {
        for i in (0..13).rev() {
            above = above * x + LANCZOS_ABOVE[i];
            below = below * x + LANCZOS_BELOW[i];
        }
    } else {
        // The other way round, large numbers do not overflow.
        for i in 0..13 {
            above = above / x + LANCZOS_ABOVE[i];
            below = below / x + LANCZOS_BELOW[i];
        }
    }
    above / below
}

/// NaN or infinite where there is no result.
fn gamma(x: f64) -> f64 {
    if !x.is_finite() {
        return if x == f64::NEG_INFINITY { f64::NAN } else { x };
    }
    if x == x.floor() && x != 0.0 {
        if x < 0.0 {
            return f64::NAN;
        }
        if x <= 23.0 {
            // These products are exact.
            return (2..x as i64).map(|i| i as f64).product();
        }
    }
    let size = x.abs();
    if size < 1e-20 {
        return 1.0 / x;
    }
    if size > 200.0 {
        return if x < 0.0 { 0.0 / sin_pi(x) } else { f64::INFINITY };
    }
    let half = LANCZOS_G - 0.5;
    let y = size + half;
    // The error of this sum.
    let error = if size > half { y - size - half } else { y - half - size };
    let correction = error * LANCZOS_G / y;
    // In two steps where one could overflow.
    let (power, twice) = if size < 140.0 { (pow(y, size - 0.5), false) } else { (pow(y, size / 2.0 - 0.25), true) };
    if x < 0.0 {
        let mut result = -std::f64::consts::PI / sin_pi(size) / size * system_exp(y) / lanczos_sum(size);
        result -= correction * result;
        result /= power;
        if twice { result / power } else { result }
    } else {
        let mut result = lanczos_sum(size) / system_exp(y);
        result += correction * result;
        result *= power;
        if twice { result * power } else { result }
    }
}

/// The logarithm of the size of `gamma(x)`.
fn log_gamma(x: f64) -> f64 {
    if !x.is_finite() {
        return if x.is_nan() { x } else { f64::INFINITY };
    }
    if x == x.floor() && x <= 2.0 {
        return if x <= 0.0 { f64::INFINITY } else { 0.0 };
    }
    let size = x.abs();
    if size < 1e-20 {
        return -system_ln(size);
    }
    let mut result = system_ln(lanczos_sum(size)) - LANCZOS_G;
    result += (size - 0.5) * (system_ln(size + LANCZOS_G - 0.5) - 1.0);
    if x < 0.0 {
        const LOG_PI: f64 = 1.144729885849400174143427351353058711647;
        result = LOG_PI - system_ln(sin_pi(size).abs()) - system_ln(size) - result;
    }
    result
}

#[no_mangle]
pub extern "C" fn py_math_gamma(x: f64, line: i64) -> f64 {
    math_result(gamma(x), x.is_finite(), x.is_nan(), x != 0.0, line)
}

#[no_mangle]
pub extern "C" fn py_math_lgamma(x: f64, line: i64) -> f64 {
    math_result(log_gamma(x), x.is_finite(), x.is_nan(), x > 0.0, line)
}

/// `x * y + z`, rounded only once.
#[no_mangle]
pub extern "C" fn py_math_fma(x: f64, y: f64, z: f64, line: i64) -> f64 {
    type Function = extern "C" fn(f64, f64, f64) -> f64;
    static FOUND: std::sync::OnceLock<Option<Function>> = std::sync::OnceLock::new();
    let found = FOUND.get_or_init(|| unsafe {
        std::mem::transmute::<*mut std::ffi::c_void, Option<Function>>(system_function(c"fma"))
    });
    let result = found.map_or_else(|| x.mul_add(y, z), |found| found(x, y, z));
    if result.is_nan() && !x.is_nan() && !y.is_nan() && !z.is_nan() {
        return raise(line, "ValueError: invalid operation in fma");
    }
    if result.is_infinite() && x.is_finite() && y.is_finite() && z.is_finite() {
        return raise(line, "OverflowError: overflow in fma");
    }
    result
}

/// The distance to the nearest multiple of `y`, or to the even one of two.
#[no_mangle]
pub extern "C" fn py_math_remainder(x: f64, y: f64, line: i64) -> f64 {
    let any_nan = x.is_nan() || y.is_nan();
    if any_nan || x.is_infinite() || y == 0.0 {
        return math_result(f64::NAN, x.is_finite(), any_nan, false, line);
    }
    if y.is_infinite() {
        return x;
    }
    // All of this is exact.
    let (size, step) = (x.abs(), y.abs());
    let rest = size % step;
    let other = step - rest;
    let result = match rest.partial_cmp(&other) {
        Some(Ordering::Less) => rest,
        Some(Ordering::Greater) => -other,
        _ => rest - 2.0 * (0.5 * (size - rest) % step),
    };
    1f64.copysign(x) * result
}

/// `2 ** exponent`, for exponents from -1022 to 1023.
fn power_of_two(exponent: i64) -> f64 {
    f64::from_bits(((exponent + 1023) as u64) << 52)
}

/// Splits a number into one from 0.5 to 1 and an exponent of 2.
fn split_float(x: f64) -> (f64, i64) {
    if x == 0.0 || !x.is_finite() {
        return (x, 0);
    }
    // The smallest numbers have no exponent of their own.
    let (x, moved) = if x.is_subnormal() { (x * power_of_two(54), 54) } else { (x, 0) };
    let exponent = (x.to_bits() >> 52 & 0x7FF) as i64 - 1022;
    (x * power_of_two(-exponent / 2) * power_of_two(-exponent - -exponent / 2), exponent - moved)
}

#[no_mangle]
pub extern "C" fn py_math_mantissa(x: f64, _line: i64) -> f64 {
    split_float(x).0
}

#[no_mangle]
pub extern "C" fn py_math_exponent(x: f64, _line: i64) -> i64 {
    split_float(x).1
}

/// `x * 2 ** exponent`, rounded only once.
#[no_mangle]
pub unsafe extern "C" fn py_math_ldexp(x: f64, exponent: u64, line: i64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let limit = if big(exponent).negative { -10_000 } else { 10_000 };
    let exponent = big_as_int(exponent).unwrap_or(limit).clamp(-10_000, 10_000);
    let (part, own) = split_float(x);
    match own + exponent {
        1025.. => raise(line, "OverflowError: math range error"),
        // Only the last step can round.
        total @ -1021..=1024 => part * 2.0 * power_of_two(total - 1),
        total @ -1080..=-1022 => part * power_of_two(-1021) * power_of_two(total + 1021),
        _ => 0f64.copysign(x),
    }
}

/// The number that is `steps` floats after `x` on the way to `y`.
fn next_after(x: f64, y: f64, steps: u64) -> f64 {
    if steps == 0 || x.is_nan() {
        return x;
    }
    if y.is_nan() {
        return y;
    }
    const SIGN: u64 = 1 << 63;
    // Without the sign, the bits of floats have the same order as the floats.
    let (from, to) = (x.to_bits(), y.to_bits());
    let (size, wanted) = (from & !SIGN, to & !SIGN);
    if (from ^ to) & SIGN != 0 {
        return match steps {
            _ if size + wanted <= steps => y,
            _ if size < steps => f64::from_bits(to & SIGN | (steps - size)),
            _ => f64::from_bits(from - steps),
        };
    }
    match size.abs_diff(wanted) {
        distance if distance < steps => y,
        _ if size > wanted => f64::from_bits(from - steps),
        0 => x,
        _ => f64::from_bits(from + steps),
    }
}

#[no_mangle]
pub extern "C" fn py_math_next(x: f64, y: f64, _line: i64) -> f64 {
    let next = next_after(x, y, 1);
    // Unlike with `steps=1`, a zero keeps the sign of `x`.
    if next == 0.0 && x != 0.0 { next.copysign(x) } else { next }
}

#[no_mangle]
pub unsafe extern "C" fn py_math_next_steps(x: f64, y: f64, steps: u64, line: i64) -> f64 {
    let steps = big(steps);
    if steps.negative {
        return raise(line, "ValueError: steps must be a non-negative integer");
    }
    let steps = if steps.digits.len() > 1 { u64::MAX } else { steps.digits.first().map_or(0, |digit| *digit) };
    next_after(x, y, steps)
}

/// The value of the last digit of a float.
#[no_mangle]
pub extern "C" fn py_math_ulp(x: f64, _line: i64) -> f64 {
    let x = x.abs();
    if x == f64::MAX {
        return x - next_after(x, 0.0, 1);
    }
    if x.is_finite() { next_after(x, f64::INFINITY, 1) - x } else { x }
}

/// Adds the products of two lists to `start`, with three times the usual precision.
#[no_mangle]
pub unsafe extern "C" fn py_math_sumprod(start: f64, a: *const PyList, b: *const PyList, _line: i64) -> f64 {
    let mut pairs = items(a).iter().zip(items(b)).map(|(x, y)| (f64::from_bits(*x), f64::from_bits(*y)));
    let (mut high, mut low, mut tiny) = (0.0, 0.0, 0.0);
    let mut last = 0.0;
    for (x, y) in pairs.by_ref() {
        let product = x * y;
        let (sum, error) = two_sum(high, product);
        if !sum.is_finite() {
            last = product;
            break;
        }
        // `mul_add` gives the error of the product exactly.
        let (rest, first) = two_sum(low, x.mul_add(y, -product));
        let (rest, second) = two_sum(rest, error);
        (high, low, tiny) = (sum, rest, tiny + first + second);
    }
    let (sum, error) = two_sum(low, high);
    // From the first result that is not finite on, CPython adds as usual.
    pairs.fold(start + (tiny + error + sum) + last, |sum, (x, y)| sum + x * y)
}

#[no_mangle]
pub extern "C" fn py_math_floor(x: f64, line: i64) -> u64 {
    py_float_to_big(x.floor(), line)
}

#[no_mangle]
pub extern "C" fn py_math_ceil(x: f64, line: i64) -> u64 {
    py_float_to_big(x.ceil(), line)
}

#[no_mangle]
pub extern "C" fn py_math_trunc(x: f64, line: i64) -> u64 {
    py_float_to_big(x, line)
}

#[no_mangle]
pub extern "C" fn py_math_isqrt(n: i64, line: i64) -> i64 {
    if n < 0 {
        return raise(line, "ValueError: isqrt() argument must be nonnegative");
    }
    let mut root = (n as f64).sqrt() as i64;
    while root as i128 * root as i128 > n as i128 {
        root -= 1;
    }
    while (root as i128 + 1) * (root as i128 + 1) <= n as i128 {
        root += 1;
    }
    root
}

// ---- random ----

/// The Mersenne Twister, so that a seed gives the same numbers as in CPython.
struct Twister {
    state: [u32; 624],
    /// The next number to use; 624 if new ones are needed. 625 before the first
    /// seed.
    next: u32,
}

static TWISTER: Single<Twister> = Single(std::cell::UnsafeCell::new(Twister { state: [0; 624], next: 625 }));

/// Where random numbers come from. Empty data stands for the generator of the module,
/// one byte for the system, and other data is a generator of its own, which an object
/// of the class `Random` keeps.
enum Source {
    Twister(&'static mut Twister),
    System,
}

fn source(data: *const PyStr) -> Source {
    unsafe {
        match (*data).len {
            0 => Source::Twister(&mut *TWISTER.0.get()),
            1 => Source::System,
            _ => Source::Twister(twister(data)),
        }
    }
}

unsafe fn twister(data: *const PyStr) -> &'static mut Twister {
    if (*data).len == 0 {
        return &mut *TWISTER.0.get();
    }
    // There is some more data than needed, for an address that fits.
    let start = bytes(data) as *mut u8;
    &mut *(start.add(start.align_offset(align_of::<Twister>())) as *mut Twister)
}

impl Source {
    fn number(&mut self) -> u32 {
        match self {
            Source::Twister(twister) => twister.number(),
            Source::System => {
                let mut data = [0; 4];
                if !system::random(&mut data) && unsafe { py_raised.is_null() } {
                    raise(0, "NotImplementedError: the system has no source of random numbers")
                }
                u32::from_ne_bytes(data)
            }
        }
    }

    /// Up to 64 random bits.
    fn bits(&mut self, mut count: u32) -> u64 {
        let (mut result, mut place) = (0, 0);
        while count > 0 {
            let used = count.min(32);
            result |= (self.number() as u64 >> (32 - used)) << place;
            place += 32;
            count -= used;
        }
        result
    }
}

impl Twister {
    fn start(&mut self, seed: u32) {
        self.state[0] = seed;
        for i in 1..624 {
            let last = self.state[i - 1];
            self.state[i] = 1812433253u32.wrapping_mul(last ^ last >> 30).wrapping_add(i as u32);
        }
        self.next = 624;
    }

    fn seed(&mut self, key: &[u32]) {
        self.start(19650218);
        let (mut i, mut j) = (1, 0);
        let mix = |state: &[u32; 624], i: usize, by: u32| state[i] ^ (state[i - 1] ^ state[i - 1] >> 30).wrapping_mul(by);
        for _ in 0..key.len().max(624) {
            self.state[i] = mix(&self.state, i, 1664525).wrapping_add(key[j]).wrapping_add(j as u32);
            i += 1;
            j = (j + 1) % key.len();
            if i == 624 {
                self.state[0] = self.state[623];
                i = 1;
            }
        }
        for _ in 0..623 {
            self.state[i] = mix(&self.state, i, 1566083941).wrapping_sub(i as u32);
            i += 1;
            if i == 624 {
                self.state[0] = self.state[623];
                i = 1;
            }
        }
        self.state[0] = 1 << 31;
    }

    fn entropy(&mut self) {
        use std::hash::{BuildHasher, Hasher};
        // The standard library seeds its hashers from the system.
        let mut key = Vec::new();
        for i in 0..4 {
            let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
            hasher.write_u128(system::since_1970().as_nanos() + i);
            let bits = hasher.finish();
            key.extend([bits as u32, (bits >> 32) as u32]);
        }
        self.seed(&key);
    }

    fn number(&mut self) -> u32 {
        if self.next > 624 {
            self.entropy();
        }
        if self.next == 624 {
            for i in 0..624 {
                let bits = self.state[i] & 1 << 31 | self.state[(i + 1) % 624] & !(1 << 31);
                self.state[i] = self.state[(i + 397) % 624] ^ bits >> 1 ^ if bits & 1 != 0 { 0x9908b0df } else { 0 };
            }
            self.next = 0;
        }
        let mut y = self.state[self.next as usize];
        self.next += 1;
        y ^= y >> 11;
        y ^= y << 7 & 0x9d2c5680;
        y ^= y << 15 & 0xefc60000;
        y ^ y >> 18
    }
}

/// A new generator as data. It gets a seed before it is used.
#[no_mangle]
pub extern "C" fn py_random_new(_line: i64) -> *const PyStr {
    new_bytes(&vec![0; size_of::<Twister>() + align_of::<Twister>()])
}

/// The state of a generator: 624 numbers, and the place of the next one.
#[no_mangle]
pub unsafe extern "C" fn py_random_state(source: *const PyStr, _line: i64) -> *mut PyList {
    let twister = twister(source);
    if twister.next > 624 {
        twister.entropy();
    }
    int_list(twister.state.iter().chain([&twister.next]).map(|number| *number as i64).collect())
}

#[no_mangle]
pub unsafe extern "C" fn py_random_set_state(source: *const PyStr, state: *const PyList, _line: i64) {
    let twister = twister(source);
    for (place, number) in twister.state.iter_mut().zip(items(state)) {
        *place = *number as u32;
    }
    twister.next = items(state)[624] as u32;
}

#[no_mangle]
pub unsafe extern "C" fn py_random_seed(source: *const PyStr, seed: i64, _line: i64) {
    let seed = seed.unsigned_abs();
    let key = [seed as u32, (seed >> 32) as u32];
    twister(source).seed(if key[1] == 0 { &key[..1] } else { &key });
}

#[no_mangle]
pub unsafe extern "C" fn py_random_entropy(source: *const PyStr, _line: i64) {
    twister(source).entropy();
}

#[no_mangle]
pub extern "C" fn py_random_random(from: *const PyStr, _line: i64) -> f64 {
    let mut source = source(from);
    let (a, b) = (source.number() >> 5, source.number() >> 6);
    (a as f64 * 67108864.0 + b as f64) * (1.0 / 9007199254740992.0)
}

#[no_mangle]
pub unsafe extern "C" fn py_random_seed_big(source: *const PyStr, seed: u64, _line: i64) {
    let mut key: Vec<u32> = big(seed).digits.iter().flat_map(|digit| [*digit as u32, (digit >> 32) as u32]).collect();
    while key.len() > 1 && key.last() == Some(&0) {
        key.pop();
    }
    twister(source).seed(if key.is_empty() { &[0] } else { &key });
}

#[no_mangle]
pub extern "C" fn py_random_bits(from: *const PyStr, count: i64, line: i64) -> u64 {
    if count < 0 {
        return raise(line, "ValueError: number of bits must be non-negative");
    }
    random_digits(from, count as usize)
}

fn random_digits(from: *const PyStr, count: usize) -> u64 {
    let mut source = source(from);
    let parts = (0..count.div_ceil(64)).map(|i| source.bits((count - i * 64).min(64) as u32));
    new_big(false, parts.collect())
}

/// A number from 0 up to but not including `limit`, which must be positive.
#[no_mangle]
pub extern "C" fn py_random_below(from: *const PyStr, limit: i64, _line: i64) -> i64 {
    let mut source = source(from);
    let count = 64 - limit.leading_zeros();
    loop {
        let number = source.bits(count) as i64;
        if number < limit {
            return number;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_random_below_big(from: *const PyStr, limit: u64, line: i64) -> u64 {
    if let Some(limit) = big_as_int(limit) {
        return py_big_from_int(py_random_below(from, limit, line));
    }
    let count = bit_length(&big(limit).digits);
    loop {
        let number = random_digits(from, count);
        if order_bigs(number, limit) == Ordering::Less {
            return number;
        }
        py_big_release(number);
    }
}

// ---- time and sys ----

#[no_mangle]
pub extern "C" fn py_time_time_ns(_line: i64) -> i64 {
    system::since_1970().as_nanos() as i64
}

#[no_mangle]
pub extern "C" fn py_time_time(line: i64) -> f64 {
    py_time_time_ns(line) as f64 / 1e9
}

#[no_mangle]
pub extern "C" fn py_time_counter_ns(_line: i64) -> i64 {
    static START: std::sync::OnceLock<system::Instant> = std::sync::OnceLock::new();
    START.get_or_init(system::Instant::now).elapsed().as_nanos() as i64
}

#[no_mangle]
pub extern "C" fn py_time_counter(line: i64) -> f64 {
    py_time_counter_ns(line) as f64 / 1e9
}

/// By how many seconds local time is ahead of UTC, at a time in seconds since 1970.
#[no_mangle]
pub extern "C" fn py_time_zone_offset(seconds: i64, line: i64) -> i64 {
    system::zone_offset(seconds).unwrap_or_else(|| {
        INVALID_ARGUMENT.raise(line);
        0
    })
}

#[no_mangle]
pub extern "C" fn py_time_sleep(seconds: f64, line: i64) {
    if seconds.is_nan() {
        return raise(line, "ValueError: Invalid value NaN (not a number)");
    }
    if seconds < 0.0 {
        return raise(line, "ValueError: sleep length must be non-negative");
    }
    match std::time::Duration::try_from_secs_f64(seconds) {
        Ok(time) => system::sleep(time),
        Err(_) => raise(line, "OverflowError: timestamp out of range for platform time_t"),
    }
}

#[no_mangle]
pub extern "C" fn py_sys_argv(_line: i64) -> *mut PyList {
    let all: Vec<String> = system::arguments();
    str_list(all.iter().map(String::as_str))
}

#[no_mangle]
pub extern "C" fn py_sys_platform(_line: i64) -> *const PyStr {
    new_str(match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        // In the playground.
        "" | "unknown" => "browser",
        other => other,
    })
}

// ---- Files ----

enum Raw {
    File(std::fs::File),
    /// The data of an `io.StringIO` or `io.BytesIO`.
    Memory(std::io::Cursor<Vec<u8>>),
    Input,
    Output,
    Errors,
    Closed,
}

/// What has a position, and can be read and written.
trait Stream: std::io::Read + std::io::Write + std::io::Seek {
    fn set_size(&mut self, size: u64) -> std::io::Result<()>;
}

impl Stream for std::fs::File {
    fn set_size(&mut self, size: u64) -> std::io::Result<()> {
        self.set_len(size)
    }
}

impl Stream for std::io::Cursor<Vec<u8>> {
    /// As in Python, this never adds anything.
    fn set_size(&mut self, size: u64) -> std::io::Result<()> {
        self.get_mut().truncate(size as usize);
        Ok(())
    }
}

impl Raw {
    fn stream(&mut self) -> Option<&mut dyn Stream> {
        match self {
            Raw::File(file) => Some(file),
            Raw::Memory(data) => Some(data),
            _ => None,
        }
    }
}

/// What ends a line.
#[derive(Clone, Copy, PartialEq)]
enum Ends {
    /// "\n", "\r" and "\r\n"
    Any,
    Newline,
    /// "\r\n"
    Both,
}

struct OpenFile {
    raw: Raw,
    readable: bool,
    writable: bool,
    /// The bytes read but not used yet start at `used`.
    buffer: Vec<u8>,
    used: usize,
    at_end: bool,
    /// Bytes that must still be written.
    waiting: Vec<u8>,
    /// Whether every kind of line end becomes "\n".
    translate: bool,
    ends: Ends,
    /// What "\n" is written as.
    line_end: &'static str,
    codec: Codec,
    /// What to do with text that is not valid.
    errors: String,
    /// Whether reading or writing text begins at the start, where a mark can be.
    fresh: bool,
    unmarked: bool,
    /// What the file is read with, after the mark was seen.
    found: Codec,
    /// The length of a mark that belongs to the next text that is read.
    skipped: usize,
    /// Whether everything is written at the end.
    append: bool,
    /// How many objects use the file: `f` and `f.buffer`.
    owners: usize,
}

static OPEN_FILES: Single<Vec<Option<OpenFile>>> = Single(std::cell::UnsafeCell::new(Vec::new()));
/// The classes of file objects, and the attribute that holds the number. The
/// first one is for text.
static FILE_CLASSES: Single<Vec<(usize, usize)>> = Single(std::cell::UnsafeCell::new(Vec::new()));

fn open_files() -> &'static mut Vec<Option<OpenFile>> {
    let files = unsafe { &mut *OPEN_FILES.0.get() };
    if files.is_empty() {
        for (raw, readable) in [(Raw::Input, true), (Raw::Output, false), (Raw::Errors, false)] {
            files.push(Some(OpenFile {
                raw,
                readable,
                writable: !readable,
                buffer: Vec::new(),
                used: 0,
                at_end: false,
                waiting: Vec::new(),
                translate: true,
                ends: Ends::Any,
                line_end: "\n",
                codec: Codec::Utf8,
                errors: "replace".into(),
                fresh: false,
                unmarked: false,
                found: Codec::Utf8,
                skipped: 0,
                append: false,
                owners: 1,
            }));
        }
    }
    files
}

/// The file with a number, which can be closed.
fn known_file(number: i64, line: i64) -> &'static mut OpenFile {
    if redirected(1) == Some(number) {
        // What was printed comes first.
        flush();
    }
    match open_files().get_mut(number as usize) {
        Some(Some(file)) => file,
        _ => fail(line, "ValueError: underlying buffer has been detached"),
    }
}

/// The file with a number, for an action on text.
fn open_file(number: i64, line: i64) -> &'static mut OpenFile {
    match known_file(number, line) {
        file if file.is_closed() => fail(line, "ValueError: I/O operation on closed file."),
        file => file,
    }
}

/// The file with a number, for an action on bytes, such as `read of`.
fn open_data(number: i64, action: &str, line: i64) -> &'static mut OpenFile {
    match known_file(number, line) {
        file if file.is_closed() => fail(line, &format!("ValueError: {action} closed file")),
        file => file,
    }
}

fn unsupported(action: &str, line: i64) -> ! {
    fail(line, &format!("io.UnsupportedOperation: {action}"))
}

/// Writes out everything at the end of the program.
fn close_files() {
    for file in unsafe { &mut *OPEN_FILES.0.get() }.iter_mut().flatten() {
        let _ = file.write_waiting();
    }
}

/// Which of Python's exceptions an error of the system is.
fn error_class(error: &std::io::Error) -> (&'static str, i32, &'static str) {
    use std::io::ErrorKind;
    match error.kind() {
        ErrorKind::NotFound => ("FileNotFoundError", 2, "No such file or directory"),
        ErrorKind::PermissionDenied => ("PermissionError", 13, "Permission denied"),
        ErrorKind::AlreadyExists => ("FileExistsError", 17, "File exists"),
        ErrorKind::NotADirectory => ("NotADirectoryError", 20, "Not a directory"),
        ErrorKind::IsADirectory => ("IsADirectoryError", 21, "Is a directory"),
        ErrorKind::InvalidInput | ErrorKind::InvalidFilename => ("OSError", 22, "Invalid argument"),
        _ => ("OSError", 0, ""),
    }
}

const INVALID_ARGUMENT: SystemError = SystemError { class: "OSError", number: 22, windows: None, reason: "Invalid argument", files: &[] };

/// Fails with an error of the system, for functions of `os`.
fn fail_system(error: std::io::Error, files: &[&str], line: i64) -> ! {
    let (class, number, _) = error_class(&error);
    let text = error.to_string();
    let text = text.split(" (os error").next().unwrap_or_default().trim_end_matches('.');
    let code = error.raw_os_error().map(i64::from);
    let (number, windows) = match code {
        Some(code) if cfg!(windows) => (if number == 0 { 22 } else { number as i64 }, Some(code)),
        code => (code.unwrap_or(number as i64), None),
    };
    SystemError { class, number, windows, reason: text, files }.fail(line)
}

fn quoted(text: &str) -> String {
    let mut out = String::new();
    str_repr(text, &mut out);
    out
}

/// How long the character starting with `byte` is.
fn char_len(byte: u8) -> usize {
    match byte {
        0xF0.. => 4,
        0xE0.. => 3,
        0xC0.. => 2,
        _ => 1,
    }
}

impl OpenFile {
    fn is_closed(&self) -> bool {
        matches!(self.raw, Raw::Closed)
    }

    /// Reads more into the buffer. For a terminal, this is at most a line.
    fn fill(&mut self) -> std::io::Result<()> {
        self.buffer.drain(..self.used);
        self.used = 0;
        let before = self.buffer.len();
        match &mut self.raw {
            Raw::File(_) | Raw::Memory(_) => {
                let file = self.raw.stream().expect("just checked");
                let size = 1 << 16;
                self.buffer.resize(before + size, 0);
                let count = loop {
                    match file.read(&mut self.buffer[before..]) {
                        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                        other => break other,
                    }
                };
                self.buffer.truncate(before + *count.as_ref().unwrap_or(&0));
                count?;
            }
            Raw::Input => {
                system::read_line(&mut self.buffer)?;
            }
            Raw::Output | Raw::Errors | Raw::Closed => {}
        }
        self.at_end = self.buffer.len() == before;
        Ok(())
    }

    fn write_waiting(&mut self) -> std::io::Result<()> {
        if self.waiting.is_empty() {
            return Ok(());
        }
        let waiting = std::mem::take(&mut self.waiting);
        match self.raw.stream() {
            Some(file) => {
                if self.append {
                    file.seek(std::io::SeekFrom::End(0))?;
                }
                file.write_all(&waiting)
            }
            _ => Ok(()),
        }
    }

    /// Writes what is left, and closes the file also if that fails.
    fn close(&mut self) -> std::io::Result<()> {
        let result = self.write_waiting();
        (self.raw, self.buffer, self.used) = (Raw::Closed, Vec::new(), 0);
        result
    }

    /// Prepares for reading.
    fn start_reading(&mut self, line: i64) {
        self.check(line, |file| file.write_waiting());
        if let Raw::Input = self.raw {
            flush();
        }
    }

    fn check<T>(&mut self, line: i64, action: impl FnOnce(&mut Self) -> std::io::Result<T>) -> T {
        action(self).unwrap_or_else(|error| {
            let (class, code, text) = error_class(&error);
            match code {
                0 => fail(line, &format!("OSError: {error}")),
                _ => SystemError { class, number: code as i64, windows: None, reason: text, files: &[] }.fail(line),
            }
        })
    }

    /// Makes at least `count` unused bytes available, unless the file ends.
    fn need(&mut self, count: usize, line: i64) {
        while self.buffer.len() - self.used < count && !self.at_end {
            self.check(line, |file| file.fill());
        }
        // Input from a terminal can go on after an end.
        if let Raw::Input = self.raw {
            self.at_end = false;
        }
    }

    /// Prepares for reading text.
    fn start_text(&mut self, line: i64) {
        if !self.readable {
            unsupported("not readable", line);
        }
        self.start_reading(line);
        if !std::mem::take(&mut self.fresh) {
            return;
        }
        let wanted = self.codec.mark().len();
        self.need(wanted, line);
        let rest = &self.buffer[self.used..];
        let (mut len, found) = self.codec.start(rest);
        if self.codec == Codec::Utf8Sig && rest.len() < wanted && self.codec.mark().starts_with(rest) {
            // Python ignores a part of a mark if nothing follows.
            len = rest.len();
        }
        if len == 0 && rest.len() >= 2 && self.codec == Codec::Utf16(Order::Marked) {
            let problem = Problem { codec: "utf-16", start: 0, end: 2, reason: "Stream does not start with BOM" };
            cannot_decode(&rest[..2], &problem, line);
        }
        // Something can be written here before the next time.
        self.fresh = rest.is_empty();
        (self.used, self.found) = (self.used + len, found);
        self.skipped = if found.unit() > 1 { len } else { 0 };
    }

    /// Takes the next line of a text whose characters have several bytes. Returns
    /// where it is in the buffer.
    fn take_wide_line(&mut self, line: i64) -> std::ops::Range<usize> {
        let (unit, mut len) = (self.found.unit(), 0);
        loop {
            self.need(len + unit, line);
            let rest = &self.buffer[self.used..];
            if rest.len() < len + unit {
                return self.take_rest();
            }
            let value = self.found.value(&rest[len..]);
            let before = if len > 0 { self.found.value(&rest[len - unit..]) } else { 0 };
            len += unit;
            if value == '\r' as u32 && self.ends == Ends::Any {
                self.need(len + unit, line);
                let rest = &self.buffer[self.used + len..];
                if rest.len() >= unit && self.found.value(rest) == '\n' as u32 {
                    len += unit;
                }
            } else if value != '\n' as u32 || self.ends == Ends::Both && before != '\r' as u32 {
                continue;
            }
            self.used += len;
            return self.used - len..self.used;
        }
    }

    /// Takes the next line with its line end, as it is in the file.
    fn take_line(&mut self, ends: Ends, line: i64) -> std::ops::Range<usize> {
        let mut searched = 0;
        loop {
            let rest = &self.buffer[self.used..];
            if let Some(at) = rest[searched..].iter().position(|b| *b == b'\n' || ends == Ends::Any && *b == b'\r') {
                let mut end = searched + at + 1;
                if ends == Ends::Both && !rest[..end].ends_with(b"\r\n") {
                    searched = end;
                    continue;
                }
                if rest[end - 1] == b'\r' {
                    self.need(end + 1, line);
                    end += (self.buffer.get(self.used + end) == Some(&b'\n')) as usize;
                }
                self.used += end;
                return self.used - end..self.used;
            }
            searched = rest.len();
            self.need(searched + 1, line);
            if self.buffer.len() - self.used == searched {
                return self.take_rest();
            }
        }
    }

    /// Takes all that is in the buffer.
    fn take_rest(&mut self) -> std::ops::Range<usize> {
        std::mem::replace(&mut self.used, self.buffer.len())..self.buffer.len()
    }

    /// Decodes a part of the buffer.
    fn decode(&mut self, part: std::ops::Range<usize>, line: i64) -> *const PyStr {
        let skipped = std::mem::take(&mut self.skipped);
        let mut text = decode(self.found, &self.buffer[part], &self.errors, skipped, line);
        if self.translate && text.contains('\r') {
            text = text.replace("\r\n", "\n").replace('\r', "\n").into();
        }
        new_str(&text)
    }

    /// The number of bytes of the character that starts `at` bytes after the
    /// current position, or 0 at the end.
    fn char_len(&mut self, at: usize, line: i64) -> usize {
        let (codec, unit) = (self.found, self.found.unit());
        let mut rest = self.ahead(at, unit, line);
        if rest.len() < unit {
            return rest.len();
        }
        match codec {
            Codec::Utf8 if rest[0].is_ascii() => 1,
            Codec::Utf8 => {
                let len = char_len(rest[0]);
                rest = self.ahead(at, len, line);
                match std::str::from_utf8(&rest[..len.min(rest.len())]) {
                    Ok(_) => len,
                    Err(error) => error.error_len().unwrap_or(len).min(rest.len()),
                }
            }
            Codec::Utf16(_) if (0xD800..0xDC00).contains(&codec.value(rest)) => {
                rest = self.ahead(at, 4, line);
                match rest.get(2..4).map(|next| codec.value(next)) {
                    Some(0xDC00..0xE000) => 4,
                    Some(_) => 2,
                    None => rest.len(),
                }
            }
            _ => unit,
        }
    }

    /// What is in the buffer from `at` bytes after the current position on: at
    /// least `count` bytes, unless the file ends.
    fn ahead(&mut self, at: usize, count: usize, line: i64) -> &[u8] {
        self.need(at + count, line);
        &self.buffer[self.used + at..]
    }

    fn write_data(&mut self, data: &[u8], line: i64) {
        if self.used < self.buffer.len() || self.at_end {
            // Writing goes on where reading stopped.
            let position = self.position(line);
            self.move_to(std::io::SeekFrom::Start(position), line);
        }
        self.waiting.extend_from_slice(data);
        if self.waiting.len() >= 1 << 16 {
            self.check(line, |file| file.write_waiting());
        }
    }

    fn write_text(&mut self, new: &str, line: i64) {
        let new = if self.line_end == "\n" { new.into() } else { std::borrow::Cow::Owned(new.replace('\n', self.line_end)) };
        if self.codec == Codec::Utf8 {
            self.write_data(new.as_bytes(), line);
        } else {
            let data = encode(self.codec, &new, &self.errors, self.unmarked, line);
            self.unmarked = false;
            self.write_data(&data, line);
        }
    }

    /// Where the next read or write happens, in bytes.
    fn position(&mut self, line: i64) -> u64 {
        self.check(line, |file| file.write_waiting());
        if self.raw.stream().is_none() {
            unsupported("underlying stream is not seekable", line);
        }
        let unused = (self.buffer.len() - self.used) as u64;
        self.check(line, |file| match file.raw.stream() {
            Some(file) => Ok(file.stream_position()?.saturating_sub(unused)),
            _ => unreachable!("just checked"),
        })
    }

    fn move_to(&mut self, place: std::io::SeekFrom, line: i64) -> u64 {
        self.check(line, |file| file.write_waiting());
        self.buffer.clear();
        (self.used, self.at_end) = (0, false);
        if self.raw.stream().is_none() {
            unsupported("underlying stream is not seekable", line);
        }
        self.check(line, |file| match file.raw.stream() {
            Some(file) => file.seek(place),
            _ => unreachable!("just checked"),
        })
    }
}

/// Reads a line of text for `input` and `readline`, with its end.
fn file_line(number: i64, line: i64) -> (&'static mut OpenFile, std::ops::Range<usize>) {
    let file = open_file(number, line);
    file.start_text(line);
    let part = if file.found.unit() > 1 { file.take_wide_line(line) } else { file.take_line(file.ends, line) };
    (file, part)
}

#[no_mangle]
pub unsafe extern "C" fn py_file_open(
    path: *const PyStr, mode: *const PyStr, encoding: *const PyStr, errors: *const PyStr, ends: i64, line: i64,
) -> i64 {
    guard(|| {
        let (path, mode) = (text(path), text(mode));
        let count = |wanted: &str| mode.matches(|c| wanted.contains(c)).count();
        let known = count("+") < 2 && count("tb") < 2 && mode.chars().count() == count("rwax+tb");
        if !known {
            fail(line, &format!("ValueError: invalid mode: {}", quoted(mode)));
        }
        if count("rwax") != 1 {
            fail(line, "ValueError: must have exactly one of create/read/write/append mode");
        }
        // `open` passes this encoding if it knows that the mode is binary.
        let binary = text(encoding) == "@binary";
        if mode.contains('b') != binary {
            fail(line, "ValueError: a mode for bytes must be somewhere in the program as a text, as in open(path, 'rb')");
        }
        let codec = if binary { Codec::Utf8 } else { find_codec(text(encoding), line) };
        if !["strict", "ignore", "replace", "backslashreplace", "xmlcharrefreplace"].contains(&text(errors)) {
            check_handler(text(errors), line);
        }
        let (update, write) = (mode.contains('+'), !mode.contains('r'));
        let mut options = std::fs::OpenOptions::new();
        options.read(!write || update).write(write || update);
        // Windows does not let such files get shorter, so they do it themselves.
        options.append(mode.contains('a') && !cfg!(windows)).truncate(mode.contains('w'));
        options.create(mode.contains(['w', 'a'])).create_new(mode.contains('x'));
        let raw = options.open(path).and_then(|file| {
            // Some systems only complain about a directory later. Windows knows nothing
            // about `nul`.
            if file.metadata().is_ok_and(|found| found.is_dir()) { Err(std::io::ErrorKind::IsADirectory.into()) } else { Ok(file) }
        });
        let raw = raw.unwrap_or_else(|error| {
            let (class, code, reason) = error_class(&error);
            match code {
                0 => fail_system(error, &[path], line),
                _ => SystemError { class, number: code as i64, windows: None, reason, files: &[path] }.fail(line),
            }
        });
        let mut file = OpenFile {
            raw: Raw::File(raw),
            readable: !write || update,
            writable: write || update,
            buffer: Vec::new(),
            used: 0,
            at_end: false,
            waiting: Vec::new(),
            translate: ends == 0 && !binary,
            ends: match ends {
                2 => Ends::Newline,
                3 => Ends::Both,
                _ => Ends::Any,
            },
            line_end: if !binary && ((cfg!(windows) && ends == 0) || ends == 3) { "\r\n" } else { "\n" },
            codec,
            errors: text(errors).into(),
            fresh: true,
            unmarked: true,
            found: codec,
            skipped: 0,
            append: mode.contains('a'),
            owners: 1,
        };
        if file.append {
            file.unmarked = file.move_to(std::io::SeekFrom::End(0), line) == 0;
            file.fresh = file.unmarked;
            // Reading cannot start at a mark there.
            file.found = if file.fresh { codec } else { codec.start(&[]).1 };
        }
        add_file(file)
    })
}

/// Gives a file a number.
fn add_file(file: OpenFile) -> i64 {
    let files = open_files();
    let place = files.iter().skip(3).position(|file| file.is_none()).map_or(files.len(), |place| place + 3);
    if place == files.len() {
        files.push(None);
    }
    files[place] = Some(file);
    place as i64
}

/// Opens an `io.StringIO`, or with `ends < 0` an `io.BytesIO`.
#[no_mangle]
pub unsafe extern "C" fn py_file_memory(data: *const PyStr, ends: i64, _line: i64) -> i64 {
    add_file(OpenFile {
        raw: Raw::Memory(std::io::Cursor::new(raw(data).to_vec())),
        readable: true,
        writable: true,
        buffer: Vec::new(),
        used: 0,
        at_end: false,
        waiting: Vec::new(),
        translate: ends == 0,
        ends: match ends {
            2 => Ends::Newline,
            3 => Ends::Both,
            _ => Ends::Any,
        },
        line_end: if ends == 3 { "\r\n" } else { "\n" },
        codec: Codec::Utf8,
        errors: "strict".into(),
        fresh: false,
        unmarked: false,
        found: Codec::Utf8,
        skipped: 0,
        append: false,
        owners: 1,
    })
}

/// All that an `io.BytesIO` or `io.StringIO` has.
#[no_mangle]
pub extern "C" fn py_file_contents(number: i64, line: i64) -> *const PyStr {
    guard(|| {
        let file = open_data(number, "I/O operation on", line);
        file.check(line, |file| file.write_waiting());
        match &file.raw {
            Raw::Memory(data) => new_bytes(data.get_ref()),
            _ => unreachable!("the library only asks for these"),
        }
    })
}

/// Where the standard output and the errors go, if not where they belong.
static REDIRECTED: [std::sync::atomic::AtomicI64; 2] = [std::sync::atomic::AtomicI64::new(-1), std::sync::atomic::AtomicI64::new(-1)];

/// The number of the file that output 1 or 2 goes to instead.
fn redirected(output: usize) -> Option<i64> {
    let target = REDIRECTED[output - 1].load(std::sync::atomic::Ordering::Relaxed);
    (target >= 0).then_some(target)
}

fn write_redirected(target: i64, data: &[u8]) {
    let Some(Some(file)) = open_files().get_mut(target as usize) else { return };
    if data.is_empty() || file.is_closed() {
        return;
    }
    match (&file.raw, std::str::from_utf8(data)) {
        (Raw::Errors, _) => system::print_error(data),
        (Raw::Output, _) => {
            let _ = system::print(data);
        }
        (_, Ok(new)) => file.write_text(new, 0),
        _ => file.write_data(data, 0),
    }
}

/// Writes to the standard error output.
fn print_error(data: &[u8]) {
    match redirected(2) {
        Some(1) => write_bytes(data),
        Some(target) => write_redirected(target, data),
        None => system::print_error(data),
    }
}

/// Sends output 1 or 2 to a file, or with -1 where it belongs. Returns where it went.
#[no_mangle]
pub extern "C" fn py_file_redirect(output: i64, target: i64, line: i64) -> i64 {
    guard(|| {
        flush();
        if target >= 0 {
            open_file(target, line);
        }
        let target = if target == output { -1 } else { target };
        REDIRECTED[output as usize - 1].swap(target, std::sync::atomic::Ordering::Relaxed)
    })
}

#[no_mangle]
pub extern "C" fn py_file_read(number: i64, count: i64, line: i64) -> *const PyStr {
    guard(|| {
        let file = open_file(number, line);
        file.start_text(line);
        if count < 0 {
            loop {
                let before = file.buffer.len() - file.used;
                file.need(before + 1, line);
                if file.buffer.len() - file.used == before {
                    break;
                }
            }
            let rest = file.take_rest();
            let result = file.decode(rest, line);
            if file.buffer.len() > 1 << 20 {
                // It is not needed any more.
                (file.buffer, file.used) = (Vec::new(), 0);
            }
            return result;
        }
        let (mut len, unit) = (0, file.found.unit());
        for _ in 0..count {
            let codec = file.found;
            let is = |data: &[u8], wanted: char| data.len() >= unit && codec.value(data) == wanted as u32;
            if file.translate && is(file.ahead(len, unit, line), '\r') && is(file.ahead(len + unit, unit, line), '\n') {
                len += unit;
            }
            match file.char_len(len, line) {
                0 => break,
                more => len += more,
            }
        }
        file.used += len;
        file.decode(file.used - len..file.used, line)
    })
}

#[no_mangle]
pub extern "C" fn py_file_read_data(number: i64, count: i64, line: i64) -> *const PyStr {
    guard(|| {
        if !known_file(number, line).readable {
            unsupported("read", line);
        }
        let file = open_data(number, "read of", line);
        file.start_reading(line);
        let wanted = usize::try_from(count).unwrap_or(usize::MAX - file.used);
        file.need(wanted, line);
        let end = file.used + wanted.min(file.buffer.len() - file.used);
        let result = new_bytes(&file.buffer[file.used..end]);
        file.used = end;
        result
    })
}

#[no_mangle]
pub extern "C" fn py_file_line_data(number: i64, line: i64) -> *const PyStr {
    guard(|| {
        if !known_file(number, line).readable {
            unsupported("read", line);
        }
        let file = open_data(number, "readline of", line);
        file.start_reading(line);
        let part = file.take_line(Ends::Newline, line);
        new_bytes(&file.buffer[part])
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_file_write_data(number: i64, new: *const PyStr, line: i64) -> i64 {
    guard(|| {
        if !known_file(number, line).writable {
            unsupported("write", line);
        }
        let file = open_data(number, "write to", line);
        match file.raw {
            Raw::Errors => {
                flush();
                print_error(raw(new));
            }
            Raw::Output => write_bytes(raw(new)),
            _ => file.write_data(raw(new), line),
        }
        raw(new).len() as i64
    })
}

#[no_mangle]
pub extern "C" fn py_file_line(number: i64, line: i64) -> *const PyStr {
    guard(|| {
        let (file, part) = file_line(number, line);
        file.decode(part, line)
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_file_next(object: *mut PyObject, line: i64) -> *const PyStr {
    let classes = &*FILE_CLASSES.0.get();
    let (_, place) = classes.iter().find(|(class, _)| *class == (*object).class).expect("the object is a file");
    py_file_line(*attributes(object).add(*place) as i64, line)
}

#[no_mangle]
pub unsafe extern "C" fn py_file_write(number: i64, new: *const PyStr, line: i64) -> i64 {
    guard(|| {
        let (new, count) = (text(new), (*new).chars as i64);
        let file = open_file(number, line);
        if !file.writable {
            unsupported("not writable", line);
        }
        match file.raw {
            Raw::Errors => {
                flush();
                print_error(new.as_bytes());
            }
            Raw::Output => write(new),
            _ => file.write_text(new, line),
        }
        count
    })
}

#[no_mangle]
pub extern "C" fn py_file_flush(number: i64, line: i64) {
    guard(|| {
        let file = open_file(number, line);
        match file.raw {
            Raw::Output => flush(),
            _ => file.check(line, |file| file.write_waiting()),
        }
    })
}

#[no_mangle]
pub extern "C" fn py_file_close(number: i64, line: i64) {
    guard(|| {
        let file = known_file(number, line);
        if let Raw::Output = file.raw {
            flush();
        }
        file.check(line, |file| file.close());
    })
}

#[no_mangle]
pub extern "C" fn py_file_closed(number: i64, line: i64) -> u8 {
    guard(|| known_file(number, line).is_closed() as u8)
}

/// Notes that another object uses the file too.
#[no_mangle]
pub extern "C" fn py_file_share(number: i64, line: i64) -> i64 {
    guard(|| {
        known_file(number, line).owners += 1;
        number
    })
}

/// Notes that an object does not use the file any more.
#[no_mangle]
pub extern "C" fn py_file_leave(number: i64, _line: i64) {
    let Some(place) = open_files().get_mut(number as usize) else { return };
    let Some(file) = place.as_mut().filter(|_| number > 2) else { return };
    file.owners -= 1;
    if file.owners == 0 {
        let _ = file.write_waiting();
        *place = None;
    }
}

#[no_mangle]
pub extern "C" fn py_file_seek(number: i64, offset: i64, from: i64, binary: u8, line: i64) -> i64 {
    guard(|| {
        let binary = binary != 0;
        let file = if binary { open_data(number, "seek of", line) } else { open_file(number, line) };
        let place = match (from, offset) {
            (0, 0..) => std::io::SeekFrom::Start(offset as u64),
            (0, _) if binary => INVALID_ARGUMENT.fail(line),
            (0, _) => fail(line, &format!("ValueError: negative seek position {offset}")),
            (1, 0) => std::io::SeekFrom::Start(file.position(line)),
            (2, 0) => std::io::SeekFrom::End(0),
            (1 | 2, _) if binary => {
                let base = if from == 1 { file.position(line) } else { file.move_to(std::io::SeekFrom::End(0), line) };
                match base.checked_add_signed(offset) {
                    Some(place) => std::io::SeekFrom::Start(place),
                    None => INVALID_ARGUMENT.fail(line),
                }
            }
            (1, _) => unsupported("can't do nonzero cur-relative seeks", line),
            (2, _) => unsupported("can't do nonzero end-relative seeks", line),
            _ if binary => fail(line, &format!("ValueError: whence value {from} unsupported")),
            _ => fail(line, &format!("ValueError: invalid whence ({from}, should be 0, 1 or 2)")),
        };
        let position = file.move_to(place, line);
        (file.fresh, file.unmarked) = (position == 0, position == 0);
        position as i64
    })
}

#[no_mangle]
pub extern "C" fn py_file_tell(number: i64, binary: u8, line: i64) -> i64 {
    guard(|| {
        let file = if binary != 0 { known_file(number, line) } else { open_file(number, line) };
        if file.is_closed() {
            fail(line, "ValueError: I/O operation on closed file");
        }
        file.position(line) as i64
    })
}

/// Makes the file `size` bytes long, or if `here` is set, ends it at the current
/// position.
#[no_mangle]
pub extern "C" fn py_file_truncate(number: i64, size: i64, here: u8, binary: u8, line: i64) -> i64 {
    guard(|| {
        let file = if binary != 0 { open_data(number, "truncate of", line) } else { open_file(number, line) };
        if !file.writable {
            unsupported("truncate", line);
        }
        let position = file.position(line);
        let size = if here != 0 { position } else { size as u64 };
        if size > i64::MAX as u64 {
            INVALID_ARGUMENT.fail(line);
        }
        // What was read ahead can be gone.
        file.move_to(std::io::SeekFrom::Start(position), line);
        file.check(line, |file| match file.raw.stream() {
            Some(file) => file.set_size(size),
            _ => unreachable!("only files have a position"),
        });
        size as i64
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_file_print(new: *const PyStr, now: u8, _line: i64) {
    write(text(new));
    if now != 0 {
        flush();
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_class_file(class: i64, place: i64) {
    if let Ok(place) = usize::try_from(place) {
        (*FILE_CLASSES.0.get()).push((class as usize, place));
    }
}

/// Closes the file of an object that is about to be freed.
unsafe fn close_with(object: *mut PyObject) {
    let classes = &*FILE_CLASSES.0.get();
    if let Some((_, place)) = classes.iter().find(|(class, _)| *class == (*object).class) {
        let number = *attributes(object).add(*place) as i64;
        py_file_leave(number, 0);
    }
}

// ---- os ----

#[no_mangle]
pub unsafe extern "C" fn py_os_is(path: *const PyStr, question: i64, _line: i64) -> u8 {
    if question == 3 {
        return std::fs::symlink_metadata(text(path)).is_ok_and(|found| found.file_type().is_symlink()) as u8;
    }
    let found = std::fs::metadata(text(path));
    found.is_ok_and(|found| match question {
        0 => true,
        1 => found.is_file(),
        _ => found.is_dir(),
    }) as u8
}

/// Returns the path itself. The compiler calls `__fspath__` of other objects for it.
#[no_mangle]
pub unsafe extern "C" fn py_os_path(path: *const PyStr, _line: i64) -> *const PyStr {
    py_retain(path as *mut PyStr);
    path
}

/// The path without links, or as it is if it does not exist.
#[no_mangle]
pub unsafe extern "C" fn py_os_real(path: *const PyStr, _line: i64) -> *const PyStr {
    match std::fs::canonicalize(text(path)) {
        // Windows adds a prefix for long paths.
        Ok(found) => new_str(found.to_string_lossy().trim_start_matches("\\\\?\\")),
        Err(_) => py_os_path(path, 0),
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_os_size(path: *const PyStr, line: i64) -> i64 {
    guard(|| match std::fs::metadata(text(path)) {
        Ok(found) => found.len() as i64,
        Err(error) => fail_system(error, &[text(path)], line),
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_os_change(path: *const PyStr, action: i64, line: i64) {
    guard(|| {
        let path = text(path);
        let done = match action {
            0 => std::fs::remove_file(path),
            1 => std::fs::create_dir(path),
            _ => std::fs::remove_dir(path),
        };
        done.unwrap_or_else(|error| fail_system(error, &[path], line))
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_os_rename(from: *const PyStr, to: *const PyStr, replace: u8, line: i64) {
    guard(|| {
        let (from, to) = (text(from), text(to));
        let paths = [from, to];
        if cfg!(windows) && replace == 0 && std::fs::symlink_metadata(to).is_ok() && std::fs::symlink_metadata(from).is_ok() {
            // ERROR_ALREADY_EXISTS
            fail_system(std::io::Error::from_raw_os_error(183), &paths, line);
        }
        std::fs::rename(from, to).unwrap_or_else(|error| fail_system(error, &paths, line))
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_os_list(path: *const PyStr, line: i64) -> *mut PyList {
    guard(|| {
        let path = text(path);
        let names: std::io::Result<Vec<String>> = std::fs::read_dir(path)
            .and_then(|all| all.map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned())).collect());
        match names {
            Ok(names) => str_list(names.iter().map(String::as_str)),
            Err(error) => fail_system(error, &[path], line),
        }
    })
}

#[no_mangle]
pub extern "C" fn py_os_folder(line: i64) -> *const PyStr {
    guard(|| match std::env::current_dir() {
        Ok(path) => new_str(&path.to_string_lossy()),
        Err(error) => fail_system(error, &["."], line),
    })
}

/// The value of an environment variable. Some names are not allowed.
fn variable(name: &str) -> Option<std::ffi::OsString> {
    if name.is_empty() || name.contains(['=', '\0']) { None } else { std::env::var_os(name) }
}

#[no_mangle]
pub unsafe extern "C" fn py_os_has_variable(name: *const PyStr, _line: i64) -> u8 {
    variable(text(name)).is_some() as u8
}

#[no_mangle]
pub unsafe extern "C" fn py_os_variable(name: *const PyStr, _line: i64) -> *const PyStr {
    new_str(&variable(text(name)).unwrap_or_default().to_string_lossy())
}

/// Counts items for `Counter`, or does nothing and returns false if only the library
/// can do it.
#[no_mangle]
pub unsafe extern "C" fn py_count_items(counts: *mut PyDict, list: *const PyList, _line: i64) -> u8 {
    let kind = (*list).kind & 255;
    let fits = matches!(kind, KIND_INT | KIND_BIG | KIND_STR) && (*counts).kind & 255 == kind && dict(counts).value_kind() & 255 == KIND_BIG;
    if !fits || kind == KIND_STR && items(list).contains(&0) {
        return 0;
    }
    for key in items(list) {
        let count = dict_slot(counts, *key);
        let old = if *count == 0 { py_big_from_int(0) } else { *count };
        *count = py_big_add(old, py_big_from_int(1));
        py_big_release(old);
    }
    1
}

/// Makes the next permutation of a list. Its first places, as many as `cycles` has items,
/// are the ones that count; `cycles` says how many items each will still get.
#[no_mangle]
pub unsafe extern "C" fn py_permute(pool: *mut PyList, cycles: *mut PyList, _line: i64) -> u8 {
    let pool = std::slice::from_raw_parts_mut((*pool).items, (*pool).len);
    // Integers that can be big are 2n + 1 while they are small.
    let (one, shift) = if (*cycles).kind & 255 == KIND_BIG { (1, 1) } else { (0, 0) };
    let cycles = std::slice::from_raw_parts_mut((*cycles).items, (*cycles).len);
    let n = pool.len();
    for i in (0..cycles.len()).rev() {
        let left = (cycles[i] >> shift) as usize - 1;
        if left != 0 {
            cycles[i] = (left as u64) << shift | one;
            pool.swap(i, n - left);
            return 1;
        }
        pool[i..].rotate_left(1);
        cycles[i] = ((n - i) as u64) << shift | one;
    }
    0
}

/// Days before each month of a year that is not a leap year.
const DAYS_BEFORE: [i64; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];

/// The number of a day, where 1 is the first day of year 1.
#[no_mangle]
pub extern "C" fn py_date_to_days(year: i64, month: i64, day: i64, _line: i64) -> i64 {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let before = year - 1;
    let month_start = DAYS_BEFORE[(month - 1).rem_euclid(12) as usize] + (month > 2 && leap) as i64;
    before * 365 + before.div_euclid(4) - before.div_euclid(100) + before.div_euclid(400) + month_start + day
}

/// Microseconds since the start of 1970, for valid values.
#[no_mangle]
pub extern "C" fn py_date_to_us(year: i64, month: i64, day: i64, hour: i64, minute: i64, second: i64, us: i64, line: i64) -> i64 {
    let days = py_date_to_days(year, month, day, line) - 719163;
    (((days * 24 + hour) * 60 + minute) * 60 + second) * 1_000_000 + us
}

/// The date for the number of a day from 1 to 3652059: the day in the lowest 5 bits,
/// the month in the next 4, and then the year.
#[no_mangle]
pub extern "C" fn py_date_from_days(days: i64, _line: i64) -> i64 {
    // Years start in March here, so that a leap day is the last one.
    let days = days + 305;
    let (era, day) = (days / 146097, days % 146097);
    let year = (day - day / 1460 + day / 36524 - day / 146096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let (month, next) = if month < 10 { (month + 3, 0) } else { (month - 9, 1) };
    (era * 400 + year + next) << 9 | month << 5 | day
}

/// The sum of a date, a time, and a duration in days, seconds and microseconds, like
/// [`py_datetime_from_us`].
#[no_mangle]
pub extern "C" fn py_datetime_add(
    year: i64, month: i64, day: i64, hour: i64, minute: i64, second: i64, us: i64,
    days: i64, seconds: i64, more: i64, line: i64,
) -> i64 {
    let time = ((hour * 60 + minute) * 60 + second + seconds) * 1_000_000 + us + more;
    let next = day + days + time.div_euclid(86_400_000_000);
    if (1..=28).contains(&next) {
        // Within the month, which is most common.
        return ((year << 9 | month << 5 | next) << 37) | py_time_from_us(time.rem_euclid(86_400_000_000), line);
    }
    let days = days + py_date_to_days(year, month, day, line) - 719_163;
    // There are no dates outside, and the sum below could overflow.
    if days.abs() > 4_000_000 {
        return -1;
    }
    py_datetime_from_us(days * 86_400_000_000 + time, line)
}

/// Whether there is such a date and time. False for some rare ones that exist, which the
/// caller checks again to find the right error.
#[no_mangle]
pub extern "C" fn py_is_datetime(year: i64, month: i64, day: i64, hour: i64, minute: i64, second: i64, us: i64, _line: i64) -> u8 {
    let is_time = (0..24).contains(&hour) & (0..60).contains(&minute) & (0..60).contains(&second) & (0..1_000_000).contains(&us);
    let has_day = (1..=28).contains(&day) || day == 31 && matches!(month, 1 | 3 | 5 | 7 | 8 | 10 | 12) || (day == 29 || day == 30) && month != 2;
    (is_time & (1..10_000).contains(&year) & (1..13).contains(&month) & has_day) as u8
}

/// The date and time for microseconds since the start of 1970: 37 bits as from
/// [`py_time_from_us`], and then the date. -1 if the year is not from 1 to 9999.
#[no_mangle]
pub extern "C" fn py_datetime_from_us(us: i64, line: i64) -> i64 {
    let (days, us) = (us.div_euclid(86_400_000_000), us.rem_euclid(86_400_000_000));
    if !(-719_162..=2_932_896).contains(&days) {
        return -1;
    }
    py_date_from_days(days + 719_163, line) << 37 | py_time_from_us(us, line)
}

/// The time for the microseconds of a day: 20 bits for microseconds, 6 for seconds, 6
/// for minutes, and then the hour.
#[no_mangle]
pub extern "C" fn py_time_from_us(us: i64, _line: i64) -> i64 {
    let (seconds, us) = (us / 1_000_000, us % 1_000_000);
    (seconds / 3600) << 32 | (seconds / 60 % 60) << 26 | (seconds % 60) << 20 | us
}
