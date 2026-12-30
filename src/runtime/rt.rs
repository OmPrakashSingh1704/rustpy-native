// The runtime library linked into every compiled program.
//
// The driver compiles this file on its own, as a library that is linked with
// the object file holding the program's code. It must use only the standard library, and its function
// signatures must match the table in `mod.rs`.

use std::cmp::Ordering;
use std::io::{IsTerminal, Write};
use std::sync::Mutex;

extern "C" {
    /// The program's top-level code. Calls fail with a RecursionError once the
    /// stack pointer drops below `stack_limit`.
    fn py_main(stack_limit: usize);
}

const STACK_SIZE: usize = 256 << 20;
/// Stack kept free for the runtime's own functions.
const STACK_RESERVE: usize = 1 << 20;

/// Runs the program. Called by the `main` that the driver generates.
pub fn start() -> ! {
    let program = std::thread::Builder::new().stack_size(STACK_SIZE).spawn(|| {
        let marker = 0u8;
        let top = &marker as *const u8 as usize;
        unsafe { py_main(top - STACK_SIZE + STACK_RESERVE) };
        let mut code = 0;
        unsafe {
            let raised = py_take_raised();
            if !raised.is_null() {
                code = report(raised);
                py_object_release(raised);
            }
        }
        check_leaks();
        code
    });
    let code = program.expect("cannot start the main thread").join().unwrap_or(101);
    flush();
    std::process::exit(code);
}

// ---- Output ----

static OUT: Mutex<Vec<u8>> = Mutex::new(Vec::new());

fn flush() {
    let mut out = OUT.lock().unwrap();
    let mut stdout = std::io::stdout().lock();
    if stdout.write_all(&out).and_then(|_| stdout.flush()).is_err() {
        // Nobody is reading any more, for example after `| head`.
        std::process::exit(1);
    }
    out.clear();
}

fn write(text: &str) {
    static TERMINAL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let mut out = OUT.lock().unwrap();
    out.extend_from_slice(text.as_bytes());
    let full = out.len() >= 1 << 16;
    drop(out);
    if full || (text.contains('\n') && *TERMINAL.get_or_init(|| std::io::stdout().is_terminal())) {
        flush();
    }
}

/// Prints a message and ends the program.
fn fatal(message: &str) -> ! {
    flush();
    eprintln!("{message}");
    std::process::exit(1);
}

// ---- Errors ----

/// State that only the thread that runs the program uses.
struct Single<T>(std::cell::UnsafeCell<T>);
unsafe impl<T> Sync for Single<T> {}

// If nothing in the program can catch errors, the first one ends it. Otherwise
// an error becomes the pending exception. Compiled code looks for one after
// every call that can fail, and ignores the result of the call if there is one.
//
// Inside the runtime, errors travel by unwinding, but only up to the `guard`
// of the function that compiled code called: there is no way to unwind through
// compiled code.

extern "C" {
    /// The exception on its way to a handler, or null. The program owns it.
    /// Defined by the code generator.
    static mut py_raised: *mut PyObject;
}

static CATCHING: Single<bool> = Single(std::cell::UnsafeCell::new(false));

/// What unwinding carries; the exception itself is pending.
struct Raised;

/// Called first if the program can catch errors.
#[no_mangle]
pub unsafe extern "C" fn py_catch_errors() {
    *CATCHING.0.get() = true;
}

/// Reports an error such as `KeyError: 'x'` without unwinding, for functions
/// that compiled code calls directly. The result has no meaning.
#[cold]
fn raise<T>(line: i64, message: &str) -> T {
    unsafe {
        if !*CATCHING.0.get() {
            fatal(&located(line, message));
        }
        let (name, text) = message.split_once(": ").unwrap_or((message, ""));
        // A KeyError shows the key as `repr` does, and so does the message.
        let args = if name == "KeyError" {
            text.to_string()
        } else {
            let mut quoted = String::new();
            str_repr(text, &mut quoted);
            quoted
        };
        let exception = py_object_new(find_class(name) as i64);
        py_exception_init(exception, new_str(text), new_str(&format!("({args})")));
        py_raise(exception, line);
        std::mem::zeroed()
    }
}

/// Like [`raise`], for use below a [`guard`].
#[cold]
fn fail(line: i64, message: &str) -> ! {
    raise::<()>(line, message);
    resume_unwind(Raised)
}

fn resume_unwind(raised: Raised) -> ! {
    std::panic::resume_unwind(Box::new(raised))
}

/// Stops an error that travels by unwinding.
fn catch<T>(run: impl FnOnce() -> T) -> Result<T, Raised> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).map_err(|payload| match payload.downcast::<Raised>() {
        Ok(raised) => *raised,
        // A bug in the runtime, which has already been reported.
        Err(_) => std::process::exit(101),
    })
}

/// Encloses functions that can fail and that compiled code calls. The result
/// has no meaning after an error.
fn guard<T>(run: impl FnOnce() -> T) -> T {
    catch(run).unwrap_or_else(|_| unsafe { std::mem::zeroed() })
}

/// Must follow calls of compiled code.
unsafe fn check_raised() {
    if !py_raised.is_null() {
        resume_unwind(Raised);
    }
}

fn located(line: i64, message: &str) -> String {
    if line > 0 { format!("line {line}: {message}") } else { message.to_string() }
}

// Attributes of exceptions, see `hidden_fields` in the type analysis.
const TEXT: usize = 0;
const ARGS: usize = 1;
const LINE: usize = 2;
/// The attributes of what `__exit__` gets as the type of an exception.
const TYPE_NAME: usize = 0;
const TYPE_TEXT: usize = 1;

/// What `str` gives for an exception or type. `None` for other objects.
unsafe fn hidden_text(object: *mut PyObject) -> Option<*mut PyStr> {
    if object.is_null() {
        return None;
    }
    let place = class_data((*object).class).text?;
    Some(*attributes(object).add(place) as *mut PyStr)
}

unsafe fn is_exception(object: *const PyObject) -> bool {
    class_data((*object).class).text == Some(TEXT)
}

/// Finds a builtin class. If the program uses its name for something else, the
/// name of the class starts with `@`.
unsafe fn find_class(name: &str) -> usize {
    let classes = &*CLASSES.0.get();
    classes.iter().position(|class| class.name.trim_start_matches('@') == name).expect("the class exists")
}

/// Stores the text and the arguments of an exception. Takes ownership of them.
#[no_mangle]
pub unsafe extern "C" fn py_exception_init(exception: *mut PyObject, text: *const PyStr, args: *const PyStr) {
    for (place, value) in [(TEXT, text), (ARGS, args)] {
        let old = std::mem::replace(&mut *attributes(exception).add(place), value as u64);
        py_release(old as *mut PyStr);
    }
}

/// Makes an exception the pending one, and takes ownership of it.
#[no_mangle]
pub unsafe extern "C" fn py_raise(exception: *mut PyObject, line: i64) {
    if exception.is_null() {
        return raise(line, "TypeError: exceptions must derive from BaseException");
    }
    // An exception that is raised again keeps the first line.
    let place = attributes(exception).add(LINE);
    if *place == 0 {
        *place = line as u64;
    }
    if !*CATCHING.0.get() {
        std::process::exit(report(exception));
    }
    py_raised = exception;
}

/// Passes on the pending exception, so that there is none any more.
#[no_mangle]
pub unsafe extern "C" fn py_take_raised() -> *mut PyObject {
    std::mem::replace(&mut *std::ptr::addr_of_mut!(py_raised), std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn py_exception_matches(exception: *const PyObject, class: i64) -> u8 {
    is_subclass((*exception).class, class as usize) as u8
}

/// Prints an exception that nothing caught, and returns the exit code.
unsafe fn report(exception: *mut PyObject) -> i32 {
    let message = catch(|| {
        let shown = object_to_str(exception);
        let message = text(shown).to_string();
        py_release(shown as *mut PyStr);
        message
    });
    let message = message.unwrap_or_else(|_| {
        py_object_release(py_take_raised());
        "<exception str() failed>".to_string()
    });
    flush();
    if is_subclass((*exception).class, find_class("SystemExit")) {
        let args = text(*attributes(exception).add(ARGS) as *const PyStr);
        return match args {
            "()" | "(None)" => 0,
            _ => args[1..args.len() - 1].parse::<i64>().map_or_else(
                |_| {
                    eprintln!("{message}");
                    1
                },
                |code| code as i32,
            ),
        };
    }
    let separator = if message.is_empty() { "" } else { ": " };
    let line = *attributes(exception).add(LINE) as i64;
    eprintln!("{}", located(line, &format!("{}{separator}{message}", class_name(exception))));
    1
}

/// The type of an exception, as an object of the class `class`.
#[no_mangle]
pub unsafe extern "C" fn py_exception_type(exception: *const PyObject, class: i64) -> *mut PyObject {
    let name = class_name(exception);
    // The class for types is the last one that is not from the program.
    let module = if (*exception).class > class as usize { "__main__." } else { "" };
    let result = py_object_new(class);
    *attributes(result).add(TYPE_NAME) = new_str(name) as u64;
    *attributes(result).add(TYPE_TEXT) = new_str(&format!("<class '{module}{name}'>")) as u64;
    result
}

#[no_mangle]
pub unsafe extern "C" fn py_object_type_name(object: *const PyObject) -> *const PyStr {
    new_str(class_name(object))
}

fn overflow<T>(line: i64) -> T {
    raise(line, "OverflowError: integer result does not fit in 64 bits")
}

#[no_mangle]
pub extern "C" fn py_overflow(line: i64) {
    overflow(line)
}

#[no_mangle]
pub unsafe extern "C" fn py_unbound(name: *const PyStr, is_local: u8, line: i64) {
    let error = if is_local != 0 { "UnboundLocalError" } else { "NameError" };
    raise(line, &format!("{error}: '{}' is used before it is assigned", text(name)))
}

#[no_mangle]
pub extern "C" fn py_recursion() {
    raise(0, "RecursionError: maximum recursion depth exceeded")
}

// ---- Strings ----

/// The header of a string; `capacity` bytes of storage follow it, of which the
/// first `len` hold UTF-8. Must match `codegen::compile`.
///
/// Strings are reference counted. Runtime functions borrow their arguments
/// unless noted otherwise, and hand ownership of their result to the caller.
#[repr(C)]
pub struct PyStr {
    /// The number of owners, or [`IMMORTAL`] for literals, which live in
    /// read-only memory. The program has one thread, so no atomics are needed.
    refs: i64,
    len: usize,
    capacity: usize,
    /// The number of characters. Equal to `len` if the text is all ASCII, which
    /// makes indexing fast.
    chars: usize,
}

const IMMORTAL: i64 = -1;
/// Marks a freed string in checked builds.
#[cfg(rustpy_check)]
const DEAD: i64 = i64::MIN;
const HEADER: usize = size_of::<PyStr>();

unsafe fn bytes(s: *const PyStr) -> *mut u8 {
    s.add(1) as *mut u8
}

unsafe fn text<'a>(s: *const PyStr) -> &'a str {
    check_alive(s);
    std::str::from_utf8_unchecked(std::slice::from_raw_parts(bytes(s), (*s).len))
}

/// Allocation of string storage. Small blocks are kept for reuse in one free
/// list per size, because programs make and drop short strings all the time.
mod heap {
    use super::*;
    use std::alloc::{alloc, dealloc, handle_alloc_error, realloc, Layout};
    use std::cell::UnsafeCell;

    /// Small blocks come in multiples of this size.
    const STEP: usize = 16;
    const CLASSES: usize = 32;

    /// The first free block of each size; each block starts with the next one.
    struct FreeLists(UnsafeCell<[*mut PyStr; CLASSES + 1]>);
    // Only the thread that runs the program uses strings.
    unsafe impl Sync for FreeLists {}
    static FREE: FreeLists = FreeLists(UnsafeCell::new([std::ptr::null_mut(); CLASSES + 1]));

    fn layout(capacity: usize) -> Layout {
        match capacity.checked_add(HEADER).and_then(|size| Layout::from_size_align(size, 8).ok()) {
            Some(layout) => layout,
            None => fatal("MemoryError: string is too long"),
        }
    }

    /// Allocates a multiple of [`STEP`] bytes, uninitialized.
    pub fn allocate_block(size: usize) -> *mut u8 {
        let class = size / STEP;
        unsafe {
            if class <= CLASSES {
                let head = &mut (*FREE.0.get())[class];
                let block = *head;
                if !block.is_null() {
                    *head = *(block as *mut *mut PyStr);
                    return block as *mut u8;
                }
            }
            let layout = Layout::from_size_align_unchecked(size, 8);
            let block = alloc(layout);
            if block.is_null() {
                handle_alloc_error(layout);
            }
            block
        }
    }

    #[cfg(not(rustpy_check))]
    pub unsafe fn free_block(block: *mut u8, size: usize) {
        let class = size / STEP;
        if class <= CLASSES {
            let head = &mut (*FREE.0.get())[class];
            *(block as *mut *mut PyStr) = *head;
            *head = block as *mut PyStr;
        } else {
            dealloc(block, Layout::from_size_align_unchecked(size, 8));
        }
    }

    /// Returns an empty string with one owner and at least `capacity` bytes.
    pub fn allocate(capacity: usize) -> *mut PyStr {
        // Rounding up makes the block fit its size class exactly.
        let size = layout(capacity).size().next_multiple_of(STEP);
        unsafe {
            let block = allocate_block(size) as *mut PyStr;
            block.write(PyStr { refs: 1, len: 0, capacity: size - HEADER, chars: 0 });
            #[cfg(rustpy_check)]
            LIVE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            block
        }
    }

    /// Grows a string that has one owner. The old pointer becomes invalid.
    pub unsafe fn grow(s: *mut PyStr, capacity: usize) -> *mut PyStr {
        let old = layout((*s).capacity);
        // Checked builds always move, to expose stale pointers.
        if old.size() <= STEP * CLASSES || cfg!(rustpy_check) {
            let new = allocate(capacity);
            std::ptr::copy_nonoverlapping(bytes(s), bytes(new), (*s).len);
            (*new).len = (*s).len;
            (*new).chars = (*s).chars;
            free(s);
            return new;
        }
        let new = realloc(s as *mut u8, old, layout(capacity).size()) as *mut PyStr;
        if new.is_null() {
            handle_alloc_error(layout(capacity));
        }
        (*new).capacity = capacity;
        new
    }

    #[cfg(not(rustpy_check))]
    pub unsafe fn free(s: *mut PyStr) {
        free_block(s as *mut u8, layout((*s).capacity).size());
    }

    /// Checked builds keep freed strings, marked as dead, so that any later
    /// use is noticed.
    #[cfg(rustpy_check)]
    pub unsafe fn free(s: *mut PyStr) {
        let _ = dealloc as unsafe fn(*mut u8, Layout);
        (*s).refs = DEAD;
        LIVE.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }
}

#[cfg(rustpy_check)]
static LIVE: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

#[cfg(rustpy_check)]
fn check_leaks() {
    let live = LIVE.load(std::sync::atomic::Ordering::Relaxed);
    if live != 0 {
        fatal(&format!("reference counting bug: {live} object(s) leaked"));
    }
}

#[cfg(not(rustpy_check))]
fn check_leaks() {}

/// Works for all objects, since each starts with its reference count.
unsafe fn check_alive<T>(_object: *const T) {
    #[cfg(rustpy_check)]
    if matches!(*(_object as *const i64), DEAD | 0) {
        fatal("reference counting bug: a freed object was used");
    }
}

/// Adds an owner to a string or list.
#[no_mangle]
pub unsafe extern "C" fn py_retain(s: *mut PyStr) {
    check_alive(s);
    if (*s).refs != IMMORTAL {
        (*s).refs += 1;
    }
}

/// Removes an owner. Null stands for a variable that was never assigned.
#[no_mangle]
pub unsafe extern "C" fn py_release(s: *mut PyStr) {
    if s.is_null() {
        return;
    }
    check_alive(s);
    if (*s).refs == IMMORTAL {
        return;
    }
    (*s).refs -= 1;
    if (*s).refs == 0 {
        heap::free(s);
    }
}

/// Appends text of `chars` characters for which there must be room.
unsafe fn push(s: *mut PyStr, text: &str, chars: usize) {
    debug_assert!((*s).len + text.len() <= (*s).capacity);
    std::ptr::copy_nonoverlapping(text.as_ptr(), bytes(s).add((*s).len), text.len());
    (*s).len += text.len();
    (*s).chars += chars;
}

fn new_str(text: &str) -> *const PyStr {
    let s = heap::allocate(text.len());
    unsafe { push(s, text, text.chars().count()) };
    s
}

#[no_mangle]
pub extern "C" fn py_str_buffer(capacity: i64) -> *const PyStr {
    heap::allocate(capacity as usize)
}

#[no_mangle]
pub unsafe extern "C" fn py_str_repr(s: *const PyStr) -> *const PyStr {
    let mut out = String::new();
    str_repr(text(s), &mut out);
    new_str(&out)
}

/// Concatenates. Takes ownership of `a` and extends it in place if nobody else
/// owns it, so that building a string piece by piece takes linear time.
#[no_mangle]
pub unsafe extern "C" fn py_str_append(a: *mut PyStr, b: *const PyStr) -> *const PyStr {
    let (left, right) = (text(a), text(b));
    let (left_chars, right_chars) = ((*a).chars, (*b).chars);
    // Neither length can exceed isize::MAX, so this cannot overflow.
    let len = left.len() + right.len();
    if (*a).refs == 1 {
        let mut target = a;
        if len > (*a).capacity {
            target = heap::grow(a, len.max((*a).capacity.saturating_mul(2)));
        }
        push(target, right, right_chars);
        return target;
    }
    let result = heap::allocate(len);
    push(result, left, left_chars);
    push(result, right, right_chars);
    py_release(a);
    result
}

/// Appends an integer to a string that has one owner, and takes ownership.
#[no_mangle]
pub unsafe extern "C" fn py_str_append_int(s: *mut PyStr, n: i64) -> *const PyStr {
    check_alive(s);
    let mut buffer = [0; 20];
    let digits = int_repr(n, &mut buffer);
    let len = (*s).len + digits.len();
    let target = if len > (*s).capacity { heap::grow(s, len.saturating_mul(2)) } else { s };
    push(target, digits, digits.len());
    target
}

#[no_mangle]
pub unsafe extern "C" fn py_str_repeat(s: *const PyStr, count: i64) -> *const PyStr {
    let text = text(s);
    let count = if text.is_empty() { 0 } else { count.max(0) as usize };
    let len = text.len().checked_mul(count).unwrap_or(usize::MAX);
    let result = heap::allocate(len);
    for _ in 0..count {
        push(result, text, (*s).chars);
    }
    result
}

#[no_mangle]
pub unsafe extern "C" fn py_str_len(s: *const PyStr) -> i64 {
    check_alive(s);
    (*s).chars as i64
}

#[no_mangle]
pub unsafe extern "C" fn py_str_truthy(s: *const PyStr) -> u8 {
    !text(s).is_empty() as u8
}

#[no_mangle]
pub unsafe extern "C" fn py_str_compare(a: *const PyStr, b: *const PyStr) -> i64 {
    // UTF-8 byte order is code point order, which is what Python uses.
    text(a).cmp(text(b)) as i64
}

/// Formats an integer into `buffer`, which fits even the longest one.
fn int_repr(n: i64, buffer: &mut [u8; 20]) -> &str {
    let mut rest = n.unsigned_abs();
    let mut start = buffer.len();
    loop {
        start -= 1;
        buffer[start] = b'0' + (rest % 10) as u8;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    if n < 0 {
        start -= 1;
        buffer[start] = b'-';
    }
    std::str::from_utf8(&buffer[start..]).unwrap()
}

#[no_mangle]
pub extern "C" fn py_int_to_str(n: i64) -> *const PyStr {
    new_str(int_repr(n, &mut [0; 20]))
}

#[no_mangle]
pub extern "C" fn py_float_to_str(n: f64) -> *const PyStr {
    new_str(&float_repr(n))
}

#[no_mangle]
pub extern "C" fn py_bool_to_str(b: u8) -> *const PyStr {
    new_str(bool_repr(b))
}

fn bool_repr(b: u8) -> &'static str {
    if b != 0 { "True" } else { "False" }
}

/// Formats like Python's `repr`: the shortest digits that round-trip, with an
/// exponent when it is below -4 or at least 16.
fn float_repr(n: f64) -> String {
    if n.is_nan() {
        return "nan".into();
    }
    if n.is_infinite() {
        return if n > 0.0 { "inf" } else { "-inf" }.into();
    }
    // Rust and Python agree on how many digits are needed. When two such
    // decimals are equally close, Python takes the even one, which is also how
    // Rust rounds to a given precision.
    let mut scientific = format!("{n:e}");
    let precision = scientific.split('e').next().unwrap().split_once('.').map_or(0, |(_, f)| f.len());
    let even = format!("{n:.precision$e}");
    let rounded = even.parse() == Ok(n);
    if rounded {
        scientific = even;
    }
    let (digits, exponent) = scientific.split_once('e').unwrap();
    let exponent: i32 = exponent.parse().unwrap();
    if n != 0.0 && !(-4..16).contains(&exponent) {
        let sign = if exponent < 0 { '-' } else { '+' };
        return format!("{digits}e{sign}{:02}", exponent.abs());
    }
    let decimals = precision as i32 - exponent;
    if rounded && decimals > 0 {
        return format!("{n:.*}", decimals as usize);
    }
    format!("{n:?}")
}

#[no_mangle]
pub extern "C" fn py_print_int(n: i64) {
    write(int_repr(n, &mut [0; 20]));
}

#[no_mangle]
pub extern "C" fn py_print_float(n: f64) {
    write(&float_repr(n));
}

#[no_mangle]
pub extern "C" fn py_print_bool(b: u8) {
    write(bool_repr(b));
}

#[no_mangle]
pub unsafe extern "C" fn py_print_str(s: *const PyStr) {
    write(text(s));
}

#[no_mangle]
pub unsafe extern "C" fn py_str_contains(s: *const PyStr, part: *const PyStr) -> u8 {
    text(s).contains(text(part)) as u8
}

/// The strings of one ASCII character, which are needed so often that they
/// exist in advance. Never written to, because they are immortal.
#[repr(C)]
struct AsciiChar {
    header: PyStr,
    text: [u8; 8],
}

static ASCII: [AsciiChar; 128] = {
    const EMPTY: AsciiChar = AsciiChar { header: PyStr { refs: IMMORTAL, len: 1, capacity: 1, chars: 1 }, text: [0; 8] };
    let mut table = [EMPTY; 128];
    let mut i = 0;
    while i < 128 {
        table[i].text[0] = i as u8;
        i += 1;
    }
    table
};

fn char_str(c: char) -> *const PyStr {
    match ASCII.get(c as usize) {
        Some(ascii) => ascii as *const AsciiChar as *const PyStr,
        None => new_str(c.encode_utf8(&mut [0; 4])),
    }
}

/// The character at a byte offset.
#[no_mangle]
pub unsafe extern "C" fn py_str_char(s: *const PyStr, offset: i64) -> *const PyStr {
    char_str(text(s)[offset as usize..].chars().next().unwrap())
}

#[no_mangle]
pub unsafe extern "C" fn py_str_index(s: *const PyStr, index: i64, line: i64) -> *const PyStr {
    let (text, chars) = (text(s), (*s).chars);
    let index = if index < 0 { index + chars as i64 } else { index };
    if !(0..chars as i64).contains(&index) {
        return raise(line, "IndexError: string index out of range");
    }
    let index = index as usize;
    let ascii = chars == text.len();
    char_str(if ascii { text.as_bytes()[index] as char } else { text.chars().nth(index).unwrap() })
}

/// Resolves the bounds of a slice. An empty one may have them in any order.
fn slice_bounds(lower: i64, upper: i64, len: usize) -> std::ops::Range<usize> {
    let clamp = |i: i64| (if i < 0 { i + len as i64 } else { i }).clamp(0, len as i64) as usize;
    let (lower, upper) = (clamp(lower), clamp(upper));
    lower..upper.max(lower)
}

#[no_mangle]
pub unsafe extern "C" fn py_str_slice(s: *const PyStr, lower: i64, upper: i64) -> *const PyStr {
    let (text, chars) = (text(s), (*s).chars);
    let range = slice_bounds(lower, upper, chars);
    if chars == text.len() {
        return new_str(&text[range]);
    }
    let offset = |chars: usize| text.char_indices().nth(chars).map_or(text.len(), |(i, _)| i);
    new_str(&text[offset(range.start)..offset(range.end)])
}

/// The positions that a slice with a step takes. `omitted` tells which bounds
/// are missing: 1 for the lower one plus 2 for the upper one.
fn slice_steps(lower: i64, upper: i64, step: i64, omitted: i64, len: usize, line: i64) -> impl Iterator<Item = usize> {
    if step == 0 {
        fail(line, "ValueError: slice step cannot be zero");
    }
    let (len, step) = (len as i128, step as i128);
    // Going backwards, the bounds are one place further to the left.
    let (first, last) = if step > 0 { (0, len) } else { (-1, len - 1) };
    let resolve = |bound: i64| {
        let bound = bound as i128;
        (if bound < 0 { bound + len } else { bound }).clamp(first, last)
    };
    let (start, end) = if step > 0 { (first, last) } else { (last, first) };
    let start = if omitted & 1 != 0 { start } else { resolve(lower) };
    let end = if omitted & 2 != 0 { end } else { resolve(upper) };
    let inside = move |at: &i128| if step > 0 { *at < end } else { *at > end };
    std::iter::successors(Some(start), move |at| Some(at + step)).take_while(inside).map(|at| at as usize)
}

#[no_mangle]
pub unsafe extern "C" fn py_str_slice_step(
    s: *const PyStr, lower: i64, upper: i64, step: i64, omitted: i64, line: i64,
) -> *const PyStr {
    guard(|| {
        let (text, chars) = (text(s), (*s).chars);
        let steps = slice_steps(lower, upper, step, omitted, chars, line);
        if chars == text.len() {
            let bytes = text.as_bytes();
            return new_str(&steps.map(|at| bytes[at] as char).collect::<String>());
        }
        let all: Vec<char> = text.chars().collect();
        new_str(&steps.map(|at| all[at]).collect::<String>())
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_str_upper(s: *const PyStr) -> *const PyStr {
    new_str(&text(s).to_uppercase())
}

#[no_mangle]
pub unsafe extern "C" fn py_str_lower(s: *const PyStr) -> *const PyStr {
    new_str(&text(s).to_lowercase())
}

/// What Python regards as white space, which is slightly more than Rust does.
fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}

#[no_mangle]
pub unsafe extern "C" fn py_str_strip(s: *const PyStr, sides: i64) -> *const PyStr {
    let mut text = text(s);
    if sides & 1 != 0 {
        text = text.trim_start_matches(is_space);
    }
    if sides & 2 != 0 {
        text = text.trim_end_matches(is_space);
    }
    new_str(text)
}

fn str_list<'a>(parts: impl Iterator<Item = &'a str>) -> *mut PyList {
    new_list(KIND_STR, parts.map(|part| new_str(part) as u64).collect())
}

/// Splits at white space, at most `most` times unless it is negative.
#[no_mangle]
pub unsafe extern "C" fn py_str_split(s: *const PyStr, most: i64, from_right: u8) -> *mut PyList {
    let mut rest = text(s);
    if most < 0 {
        return str_list(rest.split(is_space).filter(|part| !part.is_empty()));
    }
    let mut parts = Vec::new();
    loop {
        rest = if from_right != 0 { rest.trim_end_matches(is_space) } else { rest.trim_start_matches(is_space) };
        if rest.is_empty() {
            break;
        }
        let split = if parts.len() as i64 == most {
            None
        } else if from_right != 0 {
            rest.rsplit_once(is_space)
        } else {
            rest.split_once(is_space).map(|(part, rest)| (rest, part))
        };
        let (next, part) = split.unwrap_or(("", rest));
        parts.push(part);
        rest = next;
    }
    if from_right != 0 {
        parts.reverse();
    }
    str_list(parts.into_iter())
}

#[no_mangle]
pub unsafe extern "C" fn py_str_split_on(
    s: *const PyStr, separator: *const PyStr, most: i64, from_right: u8, line: i64,
) -> *mut PyList {
    guard(|| {
        let (text, separator) = (text(s), text(separator));
        if separator.is_empty() {
            fail(line, "ValueError: empty separator");
        }
        let parts = usize::try_from(most).map_or(usize::MAX, |most| most.saturating_add(1));
        if from_right == 0 {
            return str_list(text.splitn(parts, separator));
        }
        let mut parts: Vec<&str> = text.rsplitn(parts, separator).collect();
        parts.reverse();
        str_list(parts.into_iter())
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_str_lines(s: *const PyStr, keep_ends: u8) -> *mut PyList {
    let mut rest = text(s);
    let mut lines = Vec::new();
    while !rest.is_empty() {
        let is_end = |c| matches!(c, '\n'..='\r' | '\x1c'..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}');
        let len = rest.find(is_end).unwrap_or(rest.len());
        let end = if rest[len..].starts_with("\r\n") { 2 } else { rest[len..].chars().next().map_or(0, char::len_utf8) };
        lines.push(&rest[..if keep_ends != 0 { len + end } else { len }]);
        rest = &rest[len + end..];
    }
    str_list(lines.into_iter())
}

/// Returns a tuple of what is before the separator, the separator, and the rest.
#[no_mangle]
pub unsafe extern "C" fn py_str_partition(
    s: *const PyStr, separator: *const PyStr, from_right: u8, line: i64,
) -> *mut PyTuple {
    guard(|| {
        let (whole, separator) = (text(s), text(separator));
        if separator.is_empty() {
            fail(line, "ValueError: empty separator");
        }
        let found = if from_right != 0 { whole.rsplit_once(separator) } else { whole.split_once(separator) };
        let parts = match found {
            Some((before, after)) => [before, separator, after],
            None if from_right != 0 => ["", "", whole],
            None => [whole, "", ""],
        };
        let tuple = py_tuple_new(KIND_STR | KIND_STR << 4 | KIND_STR << 8, 3);
        for (i, part) in parts.into_iter().enumerate() {
            *(tuple.add(1) as *mut u64).add(i) = new_str(part) as u64;
        }
        tuple
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_str_join(separator: *const PyStr, parts: *const PyList) -> *const PyStr {
    let between = text(separator);
    let parts = items(parts);
    let size: usize = parts.iter().map(|part| text(*part as *const PyStr).len() + between.len()).sum();
    let result = heap::allocate(size);
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            push(result, between, (*separator).chars);
        }
        let part = *part as *const PyStr;
        push(result, text(part), (*part).chars);
    }
    result
}

#[no_mangle]
pub unsafe extern "C" fn py_str_replace(
    s: *const PyStr, old: *const PyStr, new: *const PyStr, most: i64,
) -> *const PyStr {
    let (s, old, new) = (text(s), text(old), text(new));
    new_str(&usize::try_from(most).map_or_else(|_| s.replace(old, new), |most| s.replacen(old, new, most)))
}

#[no_mangle]
pub unsafe extern "C" fn py_str_remove(s: *const PyStr, part: *const PyStr, suffix: u8) -> *const PyStr {
    let (s, part) = (text(s), text(part));
    let rest = if suffix != 0 { s.strip_suffix(part) } else { s.strip_prefix(part) };
    new_str(rest.unwrap_or(s))
}

#[no_mangle]
pub unsafe extern "C" fn py_str_starts_with(s: *const PyStr, part: *const PyStr) -> u8 {
    text(s).starts_with(text(part)) as u8
}

#[no_mangle]
pub unsafe extern "C" fn py_str_ends_with(s: *const PyStr, part: *const PyStr) -> u8 {
    text(s).ends_with(text(part)) as u8
}

/// The characters from `start` to `end`, and the position of the first one.
/// `None` if the start is behind the end, where not even "" can be found.
unsafe fn char_range<'a>(s: *const PyStr, start: i64, end: i64) -> Option<(usize, &'a str)> {
    let (text, chars) = (text(s), (*s).chars as i64);
    let resolve = |bound: i64| (if bound < 0 { bound + chars } else { bound }).max(0);
    let (start, end) = (resolve(start), resolve(end).min(chars));
    if start > end {
        return None;
    }
    let (start, end) = (start as usize, end as usize);
    if text.len() == chars as usize {
        return Some((start, &text[start..end]));
    }
    let offset = |at: usize| text.char_indices().nth(at).map_or(text.len(), |(i, _)| i);
    Some((start, &text[offset(start)..offset(end)]))
}

/// `mode` is 1 to start on the right, plus 2 to fail if nothing is found.
#[no_mangle]
pub unsafe extern "C" fn py_str_find(
    s: *const PyStr, part: *const PyStr, start: i64, end: i64, mode: i64, line: i64,
) -> i64 {
    guard(|| {
        let part = text(part);
        let found = char_range(s, start, end).and_then(|(first, text)| {
            let offset = if mode & 1 != 0 { text.rfind(part) } else { text.find(part) }?;
            Some((first + text[..offset].chars().count()) as i64)
        });
        if found.is_none() && mode & 2 != 0 {
            fail(line, "ValueError: substring not found");
        }
        found.unwrap_or(-1)
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_str_count(s: *const PyStr, part: *const PyStr, start: i64, end: i64) -> i64 {
    char_range(s, start, end).map_or(0, |(_, range)| range.matches(text(part)).count() as i64)
}

#[no_mangle]
pub unsafe extern "C" fn py_str_strip_of(s: *const PyStr, chars: *const PyStr, sides: i64) -> *const PyStr {
    let (mut s, chars) = (text(s), text(chars));
    if sides & 1 != 0 {
        s = s.trim_start_matches(|c| chars.contains(c));
    }
    if sides & 2 != 0 {
        s = s.trim_end_matches(|c| chars.contains(c));
    }
    new_str(s)
}

/// Pads on the sides given by `sides`: 1 for the left, 2 for the right, 3 for both.
#[no_mangle]
pub unsafe extern "C" fn py_str_pad(
    s: *const PyStr, width: i64, fill: *const PyStr, sides: i64, line: i64,
) -> *const PyStr {
    guard(|| {
        if (*fill).chars != 1 {
            fail(line, "TypeError: The fill character must be exactly one character long");
        }
        let missing = width.saturating_sub((*s).chars as i64).max(0);
        let left = match sides {
            1 => missing,
            2 => 0,
            // Python's way of rounding.
            _ => missing / 2 + (missing & width & 1),
        };
        pad(text(s), text(fill), left as usize, (missing - left) as usize)
    })
}

fn pad(s: &str, fill: &str, left: usize, right: usize) -> *const PyStr {
    let result = heap::allocate(fill.len().saturating_mul(left + right).saturating_add(s.len()));
    unsafe {
        (0..left).for_each(|_| push(result, fill, 1));
        push(result, s, s.chars().count());
        (0..right).for_each(|_| push(result, fill, 1));
    }
    result
}

#[no_mangle]
pub unsafe extern "C" fn py_str_zeros(s: *const PyStr, width: i64) -> *const PyStr {
    let missing = width.saturating_sub((*s).chars as i64).max(0) as usize;
    let s = text(s);
    let (sign, digits) = s.split_at(s.starts_with(['+', '-']) as usize);
    let result = heap::allocate(s.len().saturating_add(missing));
    push(result, sign, sign.len());
    (0..missing).for_each(|_| push(result, "0", 1));
    push(result, digits, digits.chars().count());
    result
}

fn is_cased(c: char) -> bool {
    c.is_lowercase() || c.is_uppercase()
}

/// Appends a character as it looks at the start of a word: "ß" becomes "Ss".
fn push_title(c: char, out: &mut String) {
    let mut upper = c.to_uppercase();
    out.extend(upper.next());
    out.extend(upper.flat_map(char::to_lowercase));
}

/// Appends the character at `offset` in lower case. A sigma has another form at
/// the end of a word.
fn push_lower(text: &str, offset: usize, c: char, out: &mut String) {
    // Punctuation that can be part of a word.
    let ignored = |c: &char| matches!(c, '\'' | '.' | ':' | '^' | '`' | '\u{b7}' | '\u{2019}');
    let cased = |c: Option<char>| c.is_some_and(is_cased);
    let is_final = || {
        let after = &text[offset + c.len_utf8()..];
        cased(text[..offset].chars().rev().find(|c| !ignored(c))) && !cased(after.chars().find(|c| !ignored(c)))
    };
    if c == 'Σ' && is_final() {
        out.push('ς');
    } else {
        out.extend(c.to_lowercase());
    }
}

/// 0 for `title`, 1 for `capitalize`, 2 for `swapcase`.
#[no_mangle]
pub unsafe extern "C" fn py_str_case(s: *const PyStr, which: i64) -> *const PyStr {
    let text = text(s);
    let mut out = String::with_capacity(text.len());
    let mut in_word = false;
    for (i, c) in text.char_indices() {
        let starts = if which == 0 { !in_word } else { i == 0 };
        in_word = is_cased(c);
        match which {
            2 if !c.is_uppercase() => out.extend(c.to_uppercase()),
            0 | 1 if starts => push_title(c, &mut out),
            _ => push_lower(text, i, c, &mut out),
        }
    }
    new_str(&out)
}

/// The value of a decimal digit in any script.
fn decimal_value(c: char) -> Option<u32> {
    /// The zeros; the other digits always follow in order.
    const ZEROS: [u32; 67] = [
        0x660, 0x6f0, 0x7c0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66, 0xde6, 0xe50, 0xed0, 0xf20,
        0x1040, 0x1090, 0x17e0, 0x1810, 0x1946, 0x19d0, 0x1a80, 0x1a90, 0x1b50, 0x1bb0, 0x1c40, 0x1c50, 0xa620, 0xa8d0,
        0xa900, 0xa9d0, 0xa9f0, 0xaa50, 0xabf0, 0xff10, 0x104a0, 0x10d30, 0x11066, 0x110f0, 0x11136, 0x111d0, 0x112f0,
        0x11450, 0x114d0, 0x11650, 0x116c0, 0x11730, 0x118e0, 0x11950, 0x11c50, 0x11d50, 0x11da0, 0x11f50, 0x16a60,
        0x16ac0, 0x16b50, 0x1d7ce, 0x1d7d8, 0x1d7e2, 0x1d7ec, 0x1d7f6, 0x1e140, 0x1e2f0, 0x1e4f0, 0x1e950, 0x1fbf0,
    ];
    if c.is_ascii() {
        return c.to_digit(10);
    }
    let zero = ZEROS.partition_point(|zero| *zero <= c as u32).checked_sub(1)?;
    Some(c as u32 - ZEROS[zero]).filter(|value| *value < 10)
}

/// Digits also include those in circles, superscripts and the like.
fn is_digit(c: char) -> bool {
    decimal_value(c).is_some()
        || matches!(c as u32, 0xb2..=0xb3 | 0xb9 | 0x1369..=0x1371 | 0x19da | 0x2070 | 0x2074..=0x2079 | 0x2080..=0x2089
            | 0x2460..=0x2468 | 0x2474..=0x247c | 0x2488..=0x2490 | 0x24ea | 0x24f5..=0x24fd | 0x24ff | 0x2776..=0x277e
            | 0x2780..=0x2788 | 0x278a..=0x2792 | 0x10a40..=0x10a43 | 0x10e60..=0x10e68 | 0x11052..=0x1105a
            | 0x1f100..=0x1f10a)
}

/// Answers the questions `isdigit`, `isdecimal`, `isnumeric`, `isalpha`,
/// `isalnum`, `isspace`, `isupper`, `islower`, `istitle` and `isascii`.
#[no_mangle]
pub unsafe extern "C" fn py_str_is(s: *const PyStr, which: i64) -> u8 {
    let text = text(s);
    let all = |test: fn(char) -> bool| !text.is_empty() && text.chars().all(test);
    let result = match which {
        0 => all(is_digit),
        1 => all(|c| decimal_value(c).is_some()),
        2 => all(|c| c.is_numeric()),
        3 => all(|c| c.is_alphabetic() && !c.is_numeric()),
        4 => all(|c| c.is_alphanumeric()),
        5 => all(is_space),
        6 => text.chars().any(char::is_uppercase) && !text.chars().any(char::is_lowercase),
        7 => text.chars().any(char::is_lowercase) && !text.chars().any(char::is_uppercase),
        8 => {
            let mut after_cased = false;
            let fits = |c: char| {
                let fine = if after_cased { !c.is_uppercase() } else { !c.is_lowercase() };
                after_cased = is_cased(c);
                fine
            };
            text.chars().all(fits) && text.chars().any(is_cased)
        }
        _ => text.is_ascii(),
    };
    result as u8
}

// ---- Between text and numbers ----

/// Removes the underscores between digits. `None` if there are others.
fn without_underscores(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut after_digit = false;
    while let Some(c) = chars.next() {
        if c == '_' {
            if !after_digit || !chars.peek().is_some_and(char::is_ascii_alphanumeric) {
                return None;
            }
            after_digit = false;
        } else {
            after_digit = c.is_ascii_alphanumeric();
            out.push(c);
        }
    }
    Some(out)
}

/// White space around numbers is ignored, and digits can be of any script.
fn number_text(text: &str) -> String {
    let digit = |c: char| decimal_value(c).map_or(c, |value| (b'0' + value as u8) as char);
    text.trim_matches(is_space).chars().map(digit).collect()
}

/// Reads an integer. The error is `true` if it is only too large.
fn parse_int(text: &str, mut base: u32) -> Result<i64, bool> {
    let text = number_text(text);
    let (negative, mut digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(&text)),
    };
    let prefix = digits.get(..2).map(str::to_ascii_lowercase);
    let prefix = match prefix.as_deref() {
        Some("0x") => 16,
        Some("0o") => 8,
        Some("0b") => 2,
        _ => 0,
    };
    if prefix != 0 && (base == prefix || base == 0) {
        base = prefix;
        digits = &digits[2..];
        digits = digits.strip_prefix('_').unwrap_or(digits);
    }
    let digits = without_underscores(digits).ok_or(false)?;
    if base == 0 {
        if digits.starts_with('0') && digits.contains(|c| c != '0') {
            return Err(false);
        }
        base = 10;
    }
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(base)) {
        return Err(false);
    }
    let sign = if negative { "-" } else { "" };
    i64::from_str_radix(&(sign.to_string() + &digits), base).map_err(|_| true)
}

#[no_mangle]
pub unsafe extern "C" fn py_str_to_int(s: *const PyStr, base: i64, line: i64) -> i64 {
    guard(|| {
        if base != 0 && !(2..=36).contains(&base) {
            fail(line, "ValueError: int() base must be >= 2 and <= 36, or 0");
        }
        parse_int(text(s), base as u32).unwrap_or_else(|too_large| {
            if too_large {
                overflow::<()>(line);
            resume_unwind(Raised);
            }
            let mut message = format!("ValueError: invalid literal for int() with base {base}: ");
            str_repr(text(s), &mut message);
            fail(line, &message)
        })
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_str_to_float(s: *const PyStr, line: i64) -> f64 {
    guard(|| {
        let digits = number_text(text(s));
        // Only digits can have underscores between them, unlike the "e".
        let misplaced = digits.contains('_') && digits.contains(|c: char| c.is_ascii_alphabetic() && !matches!(c, 'e' | 'E'))
            || ["_e", "_E", "e_", "E_"].iter().any(|pair| digits.contains(pair));
        let value = without_underscores(&digits).filter(|_| !misplaced).and_then(|digits| digits.parse().ok());
        value.unwrap_or_else(|| {
            let mut message = "ValueError: could not convert string to float: ".to_string();
            str_repr(text(s), &mut message);
            fail(line, &message)
        })
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_ord(s: *const PyStr, line: i64) -> i64 {
    guard(|| {
        let mut chars = text(s).chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => c as i64,
            _ => fail(line, &format!("TypeError: ord() expected a character, but string of length {} found", (*s).chars)),
        }
    })
}

#[no_mangle]
pub extern "C" fn py_chr(code: i64, line: i64) -> *const PyStr {
    guard(|| {
        match u32::try_from(code).ok().map(char::from_u32) {
            Some(Some(c)) => char_str(c),
            Some(None) if code < 0x110000 => fail(line, "ValueError: chr() of a surrogate is not supported"),
            _ => fail(line, "ValueError: chr() arg not in range(0x110000)"),
        }
    })
}

/// Prints a prompt and reads a line.
#[no_mangle]
pub unsafe extern "C" fn py_input(prompt: *const PyStr, line: i64) -> *const PyStr {
    guard(|| {
        use std::io::BufRead;
        write(text(prompt));
        flush();
        let mut bytes = Vec::new();
        if let Err(error) = std::io::stdin().lock().read_until(b'\n', &mut bytes) {
            fail(line, &format!("OSError: {error}"));
        }
        if bytes.is_empty() {
            fail(line, "EOFError: EOF when reading a line");
        }
        if bytes.ends_with(b"\n") {
            bytes.pop();
            if bytes.ends_with(b"\r") {
                bytes.pop();
            }
        }
        new_str(&String::from_utf8_lossy(&bytes))
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_str_chars(s: *const PyStr) -> *mut PyList {
    new_list(KIND_STR, text(s).chars().map(|c| char_str(c) as u64).collect())
}

// ---- Values of any type ----

// Types are identified by a "kind" of four bits. Containers store the kinds of
// their contents. Values are 64 bits each: an int, the bits
// of a float, a bool as 0 or 1, 0 for None, or a pointer.
const KIND_INT: i64 = 0;
const KIND_FLOAT: i64 = 1;
const KIND_BOOL: i64 = 2;
const KIND_STR: i64 = 3;
const KIND_LIST: i64 = 5;
const KIND_DICT: i64 = 6;
const KIND_TUPLE: i64 = 7;
const KIND_OBJECT: i64 = 8;

unsafe fn retain_values<'a>(kind: i64, values: impl IntoIterator<Item = &'a u64>) {
    if kind & 15 == KIND_OBJECT {
        return values.into_iter().for_each(|value| py_object_retain(*value as *mut PyObject));
    }
    if matches!(kind & 15, KIND_STR | KIND_LIST | KIND_DICT | KIND_TUPLE) {
        values.into_iter().for_each(|value| py_retain(*value as *mut PyStr));
    }
}

unsafe fn release_values<'a>(kind: i64, values: impl IntoIterator<Item = &'a u64>) {
    let values = values.into_iter();
    match kind & 15 {
        KIND_STR => values.for_each(|value| py_release(*value as *mut PyStr)),
        KIND_LIST => values.for_each(|value| py_list_release(*value as *mut PyList)),
        KIND_DICT => values.for_each(|value| py_dict_release(*value as *mut PyDict)),
        KIND_TUPLE => values.for_each(|value| py_tuple_release(*value as *mut PyTuple)),
        KIND_OBJECT => values.for_each(|value| py_object_release(*value as *mut PyObject)),
        _ => {}
    }
}

unsafe fn values_equal(kind: i64, a: u64, b: u64) -> bool {
    match kind & 15 {
        KIND_FLOAT => f64::from_bits(a) == f64::from_bits(b),
        KIND_STR => a == b || text(a as *const PyStr) == text(b as *const PyStr),
        KIND_LIST => lists_equal(a as *const PyList, b as *const PyList),
        KIND_DICT => dicts_equal(a as *const PyDict, b as *const PyDict),
        KIND_TUPLE => tuples_equal(a as *const PyTuple, b as *const PyTuple),
        KIND_OBJECT => objects_equal(a as *mut PyObject, b as *mut PyObject),
        _ => a == b,
    }
}

/// Compares two values. The outcome is `None` if a NaN decides it, unless
/// `total` is set: then NaN counts as the largest float.
unsafe fn compare_values(kind: i64, a: u64, b: u64, total: bool, line: i64) -> Option<Ordering> {
    match kind & 15 {
        KIND_FLOAT => {
            let (a, b) = (f64::from_bits(a), f64::from_bits(b));
            a.partial_cmp(&b).or_else(|| total.then(|| a.is_nan().cmp(&b.is_nan())))
        }
        KIND_STR => Some(text(a as *const PyStr).cmp(text(b as *const PyStr))),
        KIND_LIST => {
            let kind = (*(a as *const PyList)).kind;
            compare_items(items(a as *const PyList), items(b as *const PyList), |_| kind, total, line)
        }
        KIND_TUPLE => {
            let kinds = (*(a as *const PyTuple)).kind;
            compare_items(tuple_items(a as *const PyTuple), tuple_items(b as *const PyTuple), |i| kinds >> (4 * i), total, line)
        }
        KIND_OBJECT => {
            let (a, b) = (a as *mut PyObject, b as *mut PyObject);
            Some(if object_order(a, b, HOOK_LT, line) {
                Ordering::Less
            } else if object_order(b, a, HOOK_LT, line) {
                Ordering::Greater
            } else {
                Ordering::Equal
            })
        }
        _ => Some((a as i64).cmp(&(b as i64))),
    }
}

/// The first items that differ decide, or else the lengths.
unsafe fn compare_items(a: &[u64], b: &[u64], kind: impl Fn(usize) -> i64, total: bool, line: i64) -> Option<Ordering> {
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        match compare_values(kind(i), *x, *y, total, line) {
            Some(Ordering::Equal) => {}
            decided => return decided,
        }
    }
    Some(a.len().cmp(&b.len()))
}

/// The order used for sorting.
unsafe fn order_values(kind: i64, a: u64, b: u64, line: i64) -> Ordering {
    compare_values(kind, a, b, true, line).unwrap_or(Ordering::Equal)
}

unsafe fn value_repr(kind: i64, value: u64, out: &mut String) {
    match kind & 15 {
        KIND_INT => out.push_str(int_repr(value as i64, &mut [0; 20])),
        KIND_FLOAT => out.push_str(&float_repr(f64::from_bits(value))),
        KIND_BOOL => out.push_str(bool_repr(value as u8)),
        KIND_STR => str_repr(text(value as *const PyStr), out),
        KIND_LIST => list_repr(value as *const PyList, out),
        KIND_DICT => dict_repr(value as *const PyDict, out),
        KIND_TUPLE => tuple_repr(value as *const PyTuple, out),
        KIND_OBJECT => object_repr(value as *mut PyObject, out),
        _ => out.push_str("None"),
    }
}

unsafe fn value_truthy(kind: i64, value: u64, line: i64) -> bool {
    match kind & 15 {
        KIND_FLOAT => f64::from_bits(value) != 0.0,
        KIND_STR => py_str_truthy(value as *const PyStr) != 0,
        KIND_LIST => !items(value as *const PyList).is_empty(),
        KIND_DICT => dict(value as *const PyDict).len != 0,
        KIND_TUPLE => !tuple_items(value as *const PyTuple).is_empty(),
        KIND_OBJECT => object_truthy(value as *mut PyObject, line),
        _ => value != 0,
    }
}

// ---- Lists ----

/// A list. Compiled code reads `len` and `items` directly, so their offsets
/// must match the constants in the code generator.
///
/// All items have the same type, so a list can never contain itself, not even
/// indirectly. The same goes for dicts. That is why reference counting alone
/// frees everything.
#[repr(C)]
pub struct PyList {
    refs: i64,
    len: usize,
    capacity: usize,
    items: *mut u64,
    /// The kind of the items.
    kind: i64,
}

unsafe fn items<'a>(list: *const PyList) -> &'a [u64] {
    check_alive(list);
    std::slice::from_raw_parts((*list).items, (*list).len)
}

/// Changes a list through a `Vec` that temporarily takes over its storage.
unsafe fn edit<R>(list: *mut PyList, change: impl FnOnce(&mut Vec<u64>) -> R) -> R {
    check_alive(list);
    let list = &mut *list;
    let mut vec = std::mem::ManuallyDrop::new(Vec::from_raw_parts(list.items, list.len, list.capacity));
    let result = change(&mut vec);
    (list.items, list.len, list.capacity) = (vec.as_mut_ptr(), vec.len(), vec.capacity());
    result
}

/// Takes ownership of the items.
fn new_list(kind: i64, items: Vec<u64>) -> *mut PyList {
    #[cfg(rustpy_check)]
    LIVE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut items = std::mem::ManuallyDrop::new(items);
    let (len, capacity) = (items.len(), items.capacity());
    Box::into_raw(Box::new(PyList { refs: 1, len, capacity, items: items.as_mut_ptr(), kind }))
}

#[no_mangle]
pub extern "C" fn py_list_new(kind: i64, capacity: i64) -> *mut PyList {
    new_list(kind, Vec::with_capacity(capacity as usize))
}

#[no_mangle]
pub unsafe extern "C" fn py_list_release(list: *mut PyList) {
    if list.is_null() {
        return;
    }
    check_alive(list);
    (*list).refs -= 1;
    if (*list).refs > 0 {
        return;
    }
    let kind = (*list).kind;
    let items = Vec::from_raw_parts((*list).items, (*list).len, (*list).capacity);
    release_values(kind, &items);
    #[cfg(not(rustpy_check))]
    drop(Box::from_raw(list));
    #[cfg(rustpy_check)]
    {
        // Kept, marked as dead and without items, so that later use is noticed.
        (*list).refs = DEAD;
        (*list).len = 0;
        LIVE.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }
}

#[no_mangle]
pub extern "C" fn py_index_error(write: u8, line: i64) {
    let what = if write != 0 { "list assignment index" } else { "list index" };
    raise(line, &format!("IndexError: {what} out of range"))
}

#[no_mangle]
pub unsafe extern "C" fn py_list_append(list: *mut PyList, item: u64) {
    check_alive(list);
    if (*list).len < (*list).capacity {
        *(*list).items.add((*list).len) = item;
        (*list).len += 1;
    } else {
        edit(list, |items| items.push(item));
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_list_pop(list: *mut PyList, index: i64, line: i64) -> u64 {
    let len = items(list).len() as i64;
    if len == 0 {
        return raise(line, "IndexError: pop from empty list");
    }
    let index = if index < 0 { index + len } else { index };
    if !(0..len).contains(&index) {
        return raise(line, "IndexError: pop index out of range");
    }
    edit(list, |items| items.remove(index as usize))
}

#[no_mangle]
pub unsafe extern "C" fn py_list_extend(list: *mut PyList, other: *const PyList) {
    retain_values((*list).kind, items(other));
    if std::ptr::eq(list, other) {
        edit(list, |own| own.extend_from_within(..));
    } else {
        edit(list, |own| own.extend_from_slice(items(other)));
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_list_concat(a: *const PyList, b: *const PyList) -> *mut PyList {
    let joined = [items(a), items(b)].concat();
    retain_values((*a).kind, &joined);
    new_list((*a).kind, joined)
}

#[no_mangle]
pub unsafe extern "C" fn py_list_repeat(list: *const PyList, count: i64) -> *mut PyList {
    let count = count.max(0) as usize;
    if items(list).len().checked_mul(count).map_or(true, |len| len > isize::MAX as usize / 8) {
        fatal("MemoryError: list is too long");
    }
    let repeated = items(list).repeat(count);
    retain_values((*list).kind, &repeated);
    new_list((*list).kind, repeated)
}

#[no_mangle]
pub unsafe extern "C" fn py_list_slice(list: *const PyList, lower: i64, upper: i64) -> *mut PyList {
    let items = items(list);
    let part = items[slice_bounds(lower, upper, items.len())].to_vec();
    retain_values((*list).kind, &part);
    new_list((*list).kind, part)
}

#[no_mangle]
pub unsafe extern "C" fn py_list_equal(a: *const PyList, b: *const PyList) -> u8 {
    guard(|| lists_equal(a, b) as u8)
}

unsafe fn lists_equal(a: *const PyList, b: *const PyList) -> bool {
    let (x, y) = (items(a), items(b));
    x.len() == y.len() && x.iter().zip(y).all(|(x, y)| values_equal((*a).kind, *x, *y))
}

#[no_mangle]
pub unsafe extern "C" fn py_list_contains(list: *const PyList, item: u64) -> u8 {
    guard(|| {
        position(list, item).is_some() as u8
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_list_compare(a: *const PyList, b: *const PyList, op: i64, line: i64) -> u8 {
    guard(|| {
        satisfies(compare_values(KIND_LIST, a as u64, b as u64, false, line), op)
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_list_unpack(list: *const PyList, count: i64, line: i64) {
    let len = items(list).len() as i64;
    if len < count {
        return raise(line, &format!("ValueError: not enough values to unpack (expected {count}, got {len})"));
    }
    if len > count {
        return raise(line, &format!("ValueError: too many values to unpack (expected {count})"));
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_list_unpack_rest(list: *const PyList, least: i64, line: i64) {
    let len = items(list).len() as i64;
    if len < least {
        return raise(line, &format!("ValueError: not enough values to unpack (expected at least {least}, got {len})"));
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_list_slice_step(
    list: *const PyList, lower: i64, upper: i64, step: i64, omitted: i64, line: i64,
) -> *mut PyList {
    guard(|| {
        let items = items(list);
        let part: Vec<u64> = slice_steps(lower, upper, step, omitted, items.len(), line).map(|at| items[at]).collect();
        retain_values((*list).kind, &part);
        new_list((*list).kind, part)
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_list_reversed(list: *const PyList) -> *mut PyList {
    let copy = py_list_copy(list);
    py_list_reverse(copy);
    copy
}

/// Whether some item counts as true, or as false.
unsafe fn has_item(list: *const PyList, wanted: bool, line: i64) -> bool {
    check_alive(list);
    // A `__bool__` method could change the list, so look at it anew each time.
    let mut index = 0;
    while index < (*list).len {
        if value_truthy((*list).kind, *(*list).items.add(index), line) == wanted {
            return true;
        }
        index += 1;
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn py_list_any(list: *const PyList, line: i64) -> u8 {
    guard(|| has_item(list, true, line) as u8)
}

#[no_mangle]
pub unsafe extern "C" fn py_list_all(list: *const PyList, line: i64) -> u8 {
    guard(|| !has_item(list, false, line) as u8)
}

/// Quotes a string like Python's `repr`.
fn str_repr(text: &str, out: &mut String) {
    let quote = if text.contains('\'') && !text.contains('"') { '"' } else { '\'' };
    out.push(quote);
    for c in text.chars() {
        match c {
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\\' => out.push_str("\\\\"),
            c if c == quote => out.extend(['\\', c]),
            '\0'..='\x1f' | '\x7f'..='\u{a0}' | '\u{ad}' => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push(quote);
}

unsafe fn list_repr(list: *const PyList, out: &mut String) {
    out.push('[');
    for (i, item) in items(list).iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        value_repr((*list).kind, *item, out);
    }
    out.push(']');
}

#[no_mangle]
pub unsafe extern "C" fn py_list_to_str(list: *const PyList) -> *const PyStr {
    guard(|| {
        let mut out = String::new();
        list_repr(list, &mut out);
        new_str(&out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_list_print(list: *const PyList) {
    guard(|| {
        let mut out = String::new();
        list_repr(list, &mut out);
        write(&out);
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_list_sort(list: *mut PyList, reverse: u8, line: i64) {
    guard(|| sort_list(list, reverse, line))
}

unsafe fn sort_list(list: *mut PyList, reverse: u8, line: i64) {
    let kind = (*list).kind;
    if items(list).iter().any(|item| holds_objects(kind, *item)) {
        return sort_objects(list, reverse != 0, line);
    }
    edit(list, |items| {
        if kind & 15 == KIND_INT && reverse == 0 {
            // Equal ints cannot be told apart, so a faster sort will do.
            items.sort_unstable_by_key(|item| *item as i64);
        } else if reverse == 0 {
            items.sort_by(|a, b| order_values(kind, *a, *b, line));
        } else {
            items.sort_by(|a, b| order_values(kind, *b, *a, line));
        }
    });
}

/// Whether comparing a value calls methods of the program.
unsafe fn holds_objects(kind: i64, value: u64) -> bool {
    match kind & 15 {
        KIND_OBJECT => true,
        KIND_LIST => {
            let list = value as *const PyList;
            items(list).iter().any(|item| holds_objects((*list).kind, *item))
        }
        KIND_TUPLE => {
            let tuple = value as *const PyTuple;
            tuple_items(tuple).iter().enumerate().any(|(i, item)| holds_objects((*tuple).kind >> (4 * i), *item))
        }
        _ => false,
    }
}

/// A stable merge sort. The program's own `__lt__` may contradict itself, which
/// the standard library's sort does not always accept. As in Python, the list
/// looks empty in the meantime.
unsafe fn sort_objects(list: *mut PyList, reverse: bool, line: i64) {
    let kind = (*list).kind;
    let mut from = edit(list, std::mem::take);
    let mut to = Vec::with_capacity(from.len());
    let mut width = 1;
    // After an error, the list gets its items back in the order so far.
    let result = catch(|| while width < from.len() {
        to.clear();
        for part in from.chunks(2 * width) {
            let (mut left, mut right) = part.split_at(width.min(part.len()));
            while let (Some(a), Some(b)) = (left.first(), right.first()) {
                let (x, y) = if reverse { (*a, *b) } else { (*b, *a) };
                // Equal items keep their order.
                let less = if kind == KIND_OBJECT {
                    object_order(x as *mut PyObject, y as *mut PyObject, HOOK_LT, line)
                } else {
                    order_values(kind, x, y, line) == Ordering::Less
                };
                let side = if less { &mut right } else { &mut left };
                to.push(side[0]);
                *side = &side[1..];
            }
            to.extend_from_slice(left);
            to.extend_from_slice(right);
        }
        std::mem::swap(&mut from, &mut to);
        width *= 2;
    });
    let added = edit(list, |items| std::mem::replace(items, from));
    release_values(kind, &added);
    if let Err(raised) = result {
        resume_unwind(raised);
    }
}

/// The order that sorts `keys`. Unlike the standard library's sort, this accepts
/// methods of the program that contradict themselves.
unsafe fn sorted_indexes(keys: *const PyList, reverse: bool, line: i64) -> Vec<usize> {
    let kind = (*keys).kind;
    let keys = items(keys).to_vec();
    let mut from: Vec<usize> = (0..keys.len()).collect();
    if !keys.iter().any(|key| holds_objects(kind, *key)) {
        // Equal keys keep their order, also in reverse.
        from.sort_by(|a, b| {
            let (a, b) = if reverse { (*b, *a) } else { (*a, *b) };
            order_values(kind, keys[a], keys[b], line)
        });
        return from;
    }
    let less = |a: usize, b: usize| match kind {
        KIND_OBJECT => object_order(keys[a] as *mut PyObject, keys[b] as *mut PyObject, HOOK_LT, line),
        _ => order_values(kind, keys[a], keys[b], line) == Ordering::Less,
    };
    let mut to = Vec::with_capacity(from.len());
    let mut width = 1;
    while width < from.len() {
        to.clear();
        for part in from.chunks(2 * width) {
            let (mut left, mut right) = part.split_at(width.min(part.len()));
            while let (Some(a), Some(b)) = (left.first(), right.first()) {
                let (x, y) = if reverse { (*a, *b) } else { (*b, *a) };
                let side = if less(x, y) { &mut right } else { &mut left };
                to.push(side[0]);
                *side = &side[1..];
            }
            to.extend_from_slice(left);
            to.extend_from_slice(right);
        }
        std::mem::swap(&mut from, &mut to);
        width *= 2;
    }
    from
}

/// Sorts a list by keys that were computed from its items. As in Python, the
/// list looks empty in the meantime. After an error, it is as before.
unsafe fn sort_by(list: *mut PyList, keys: *const PyList, reverse: bool, line: i64) {
    let mut old = edit(list, std::mem::take);
    let order = catch(|| {
        let order = sorted_indexes(keys, reverse, line);
        if order.len() != old.len() {
            fail(line, "ValueError: list modified during sort");
        }
        order
    });
    if let Ok(order) = &order {
        old = order.iter().map(|i| old[*i]).collect();
    }
    let added = edit(list, |items| std::mem::replace(items, old));
    release_values((*list).kind, &added);
    if let Err(raised) = order {
        resume_unwind(raised);
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_list_sort_by(list: *mut PyList, keys: *const PyList, reverse: u8, line: i64) {
    guard(|| sort_by(list, keys, reverse != 0, line))
}

#[no_mangle]
pub unsafe extern "C" fn py_list_sorted_by(list: *const PyList, keys: *const PyList, reverse: u8, line: i64) -> *mut PyList {
    let copy = py_list_copy(list);
    guard(|| {
        catch(|| sort_by(copy, keys, reverse != 0, line)).unwrap_or_else(|raised| {
            py_list_release(copy);
            resume_unwind(raised)
        });
        copy
    })
}

/// Finds the first item whose key is the smallest or largest.
#[no_mangle]
pub unsafe extern "C" fn py_list_extreme_by(list: *const PyList, keys: *const PyList, max: u8, line: i64) -> u64 {
    guard(|| {
        let wanted = if max != 0 { Ordering::Greater } else { Ordering::Less };
        let (kind, keys) = ((*keys).kind, items(keys));
        let better = |best: usize, i: usize| {
            if compare_values(kind, keys[i], keys[best], false, line) == Some(wanted) { i } else { best }
        };
        let Some(best) = (0..keys.len()).reduce(better).and_then(|best| items(list).get(best).copied()) else {
            let name = if max != 0 { "max" } else { "min" };
            fail(line, &format!("ValueError: {name}() iterable argument is empty"));
        };
        retain_values((*list).kind, &[best]);
        best
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_list_copy(list: *const PyList) -> *mut PyList {
    let copy = items(list).to_vec();
    retain_values((*list).kind, &copy);
    new_list((*list).kind, copy)
}

#[no_mangle]
pub unsafe extern "C" fn py_list_sorted(list: *const PyList, reverse: u8, line: i64) -> *mut PyList {
    let copy = py_list_copy(list);
    guard(|| {
        catch(|| sort_list(copy, reverse, line)).unwrap_or_else(|raised| {
            py_list_release(copy);
            resume_unwind(raised)
        });
        copy
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_list_reverse(list: *mut PyList) {
    edit(list, |items| items.reverse());
}

#[no_mangle]
pub unsafe extern "C" fn py_list_insert(list: *mut PyList, index: i64, item: u64) {
    let at = slice_bounds(index, i64::MAX, items(list).len()).start;
    retain_values((*list).kind, &[item]);
    edit(list, |items| items.insert(at, item));
}

unsafe fn position(list: *const PyList, item: u64) -> Option<usize> {
    check_alive(list);
    // An `__eq__` method could change the list, so look at it anew each time.
    let mut index = 0;
    while index < (*list).len {
        if values_equal((*list).kind, *(*list).items.add(index), item) {
            return Some(index);
        }
        index += 1;
    }
    None
}

unsafe fn remove_at(list: *mut PyList, index: usize) {
    let removed = edit(list, |items| items.remove(index));
    release_values((*list).kind, &[removed]);
}

#[no_mangle]
pub unsafe extern "C" fn py_list_remove(list: *mut PyList, item: u64, line: i64) {
    guard(|| {
        match position(list, item) {
            Some(index) => remove_at(list, index),
            None => fail(line, "ValueError: list.remove(x): x not in list"),
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_list_delete(list: *mut PyList, index: i64, line: i64) {
    let len = items(list).len() as i64;
    let index = if index < 0 { index + len } else { index };
    if !(0..len).contains(&index) {
        return py_index_error(1, line);
    }
    remove_at(list, index as usize);
}

#[no_mangle]
pub unsafe extern "C" fn py_list_index(list: *const PyList, item: u64, line: i64) -> i64 {
    guard(|| {
        match position(list, item) {
            Some(index) => index as i64,
            None => {
                let mut message = "ValueError: ".to_string();
                value_repr((*list).kind, item, &mut message);
                fail(line, &(message + " is not in list"))
            }
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_list_count(list: *const PyList, item: u64) -> i64 {
    guard(|| {
        items(list).iter().filter(|other| values_equal((*list).kind, **other, item)).count() as i64
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_list_clear(list: *mut PyList) {
    let removed = edit(list, std::mem::take);
    release_values((*list).kind, &removed);
}

#[no_mangle]
pub unsafe extern "C" fn py_list_sum_int(list: *const PyList, line: i64) -> i64 {
    let sum = items(list).iter().try_fold(0i64, |sum, item| sum.checked_add(*item as i64));
    sum.unwrap_or_else(|| overflow(line))
}

/// Adds with compensation for rounding errors, as Python does since 3.12.
#[no_mangle]
pub unsafe extern "C" fn py_list_sum_float(list: *const PyList) -> f64 {
    let (mut sum, mut lost) = (0.0f64, 0.0f64);
    for item in items(list) {
        let item = f64::from_bits(*item);
        let next = sum + item;
        lost += if sum.abs() >= item.abs() { (sum - next) + item } else { (item - next) + sum };
        sum = next;
    }
    if lost != 0.0 && lost.is_finite() { sum + lost } else { sum }
}

/// Finds the first smallest or largest item.
#[no_mangle]
pub unsafe extern "C" fn py_list_extreme(list: *const PyList, max: u8, line: i64) -> u64 {
    guard(|| {
        let kind = (*list).kind;
        let wanted = if max != 0 { Ordering::Greater } else { Ordering::Less };
        let best = items(list).iter().copied().reduce(|best, item| {
            if compare_values(kind, item, best, false, line) == Some(wanted) { item } else { best }
        });
        let Some(best) = best else {
            let name = if max != 0 { "max" } else { "min" };
            fail(line, &format!("ValueError: {name}() iterable argument is empty"));
        };
        retain_values(kind, &[best]);
        best
    })
}

// ---- Tuples ----

/// The header of a tuple; the items follow it, 64 bits each. Compiled code reads
/// `len` and the items directly.
#[repr(C)]
pub struct PyTuple {
    refs: i64,
    len: usize,
    /// The kinds of the items, four bits each, the first one lowest.
    kind: i64,
}

fn tuple_size(len: usize) -> usize {
    (size_of::<PyTuple>() + 8 * len).next_multiple_of(16)
}

unsafe fn tuple_items<'a>(tuple: *const PyTuple) -> &'a [u64] {
    check_alive(tuple);
    std::slice::from_raw_parts(tuple.add(1) as *const u64, (*tuple).len)
}

/// The caller must store the items at once.
#[no_mangle]
pub unsafe extern "C" fn py_tuple_new(kind: i64, len: i64) -> *mut PyTuple {
    #[cfg(rustpy_check)]
    LIVE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tuple = heap::allocate_block(tuple_size(len as usize)) as *mut PyTuple;
    tuple.write(PyTuple { refs: 1, len: len as usize, kind });
    tuple
}

#[no_mangle]
pub unsafe extern "C" fn py_tuple_release(tuple: *mut PyTuple) {
    if tuple.is_null() {
        return;
    }
    check_alive(tuple);
    (*tuple).refs -= 1;
    if (*tuple).refs > 0 {
        return;
    }
    // Not through `tuple_items`, which would complain about the count of 0.
    let (len, kind) = ((*tuple).len, (*tuple).kind);
    for (i, item) in std::slice::from_raw_parts(tuple.add(1) as *const u64, len).iter().enumerate() {
        release_values(kind >> (4 * i), [item]);
    }
    #[cfg(not(rustpy_check))]
    heap::free_block(tuple as *mut u8, tuple_size(len));
    #[cfg(rustpy_check)]
    {
        // Kept, marked as dead and empty, so that later use is noticed.
        (*tuple).refs = DEAD;
        (*tuple).len = 0;
        LIVE.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_tuple_equal(a: *const PyTuple, b: *const PyTuple) -> u8 {
    guard(|| tuples_equal(a, b) as u8)
}

unsafe fn tuples_equal(a: *const PyTuple, b: *const PyTuple) -> bool {
    let (x, y) = (tuple_items(a), tuple_items(b));
    let same = |i: usize| values_equal((*a).kind >> (4 * i), x[i], y[i]);
    x.len() == y.len() && (0..x.len()).all(same)
}

#[no_mangle]
pub unsafe extern "C" fn py_tuple_compare(a: *const PyTuple, b: *const PyTuple, op: i64, line: i64) -> u8 {
    guard(|| {
        satisfies(compare_values(KIND_TUPLE, a as u64, b as u64, false, line), op)
    })
}

/// The item at an index that is only known now. All items have the same type.
#[no_mangle]
pub unsafe extern "C" fn py_tuple_index(tuple: *const PyTuple, index: i64, line: i64) -> u64 {
    let items = tuple_items(tuple);
    let at = if index < 0 { index + items.len() as i64 } else { index };
    let Some(item) = usize::try_from(at).ok().and_then(|at| items.get(at)) else {
        return raise(line, "IndexError: tuple index out of range");
    };
    retain_values((*tuple).kind, [item]);
    *item
}

/// All items must have the same type.
#[no_mangle]
pub unsafe extern "C" fn py_tuple_to_list(tuple: *const PyTuple) -> *mut PyList {
    let items = tuple_items(tuple);
    retain_values((*tuple).kind, items);
    new_list((*tuple).kind & 15, items.to_vec())
}

unsafe fn tuple_repr(tuple: *const PyTuple, out: &mut String) {
    let items = tuple_items(tuple);
    out.push('(');
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        value_repr((*tuple).kind >> (4 * i), *item, out);
    }
    out.push_str(if items.len() == 1 { ",)" } else { ")" });
}

#[no_mangle]
pub unsafe extern "C" fn py_tuple_to_str(tuple: *const PyTuple) -> *const PyStr {
    guard(|| {
        let mut out = String::new();
        tuple_repr(tuple, &mut out);
        new_str(&out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_tuple_print(tuple: *const PyTuple) {
    guard(|| {
        let mut out = String::new();
        tuple_repr(tuple, &mut out);
        write(&out);
    })
}

// ---- Objects ----

/// The header of an object; its attributes follow it, 64 bits each. Compiled
/// code reads `class` and the attributes directly. Null stands for None.
#[repr(C)]
pub struct PyObject {
    refs: i64,
    class: usize,
    /// One bit for each attribute that has been assigned, as far as the
    /// compiler is not sure of it anyway.
    assigned: u64,
}

struct ClassData {
    name: String,
    /// How to print it, if this is not a class but a function.
    function: Option<String>,
    /// The only value of a function that captures nothing. It is never freed.
    value: *mut PyObject,
    parent: Option<usize>,
    /// For exceptions and types, the attribute with the text that `str` gives.
    text: Option<usize>,
    /// The kinds of the attributes.
    fields: Vec<i64>,
    /// Methods that the runtime calls, with the classes that a second operand must have.
    hooks: [Option<(*const u8, usize)>; 9],
}

// The positions in `HOOKS` in the type analysis.
const HOOK_REPR: usize = 0;
const HOOK_STR: usize = 1;
const HOOK_EQ: usize = 2;
const HOOK_LT: usize = 3;
const HOOK_LE: usize = 4;
const HOOK_GT: usize = 5;
const HOOK_GE: usize = 6;
const HOOK_LEN: usize = 7;
const HOOK_BOOL: usize = 8;

static CLASSES: Single<Vec<ClassData>> = Single(std::cell::UnsafeCell::new(Vec::new()));

/// Classes are only added before the program starts.
unsafe fn class_data(id: usize) -> &'static ClassData {
    &(&*CLASSES.0.get())[id]
}

#[no_mangle]
pub unsafe extern "C" fn py_class_define(id: i64, name: *const PyStr, parent: i64) {
    let name = text(name);
    let parent = usize::try_from(parent).ok();
    let hidden = match name {
        // If the program has the builtin exceptions, this is the first class.
        "BaseException" | "@BaseException" if id == 0 => Some(TEXT),
        "@type" => Some(TYPE_TEXT),
        _ => parent.and_then(|parent| class_data(parent).text),
    };
    let class = ClassData {
        name: name.to_string(),
        function: None,
        value: std::ptr::null_mut(),
        parent,
        text: hidden,
        fields: Vec::new(),
        hooks: [None; 9],
    };
    (*CLASSES.0.get()).push(class);
}

#[no_mangle]
pub unsafe extern "C" fn py_class_field(id: i64, kind: i64) {
    (&mut *CLASSES.0.get())[id as usize].fields.push(kind);
}

#[no_mangle]
pub unsafe extern "C" fn py_class_hook(id: i64, hook: i64, function: *const u8, owner: i64) {
    (&mut *CLASSES.0.get())[id as usize].hooks[hook as usize] = Some((function, owner as usize));
}

#[no_mangle]
pub unsafe extern "C" fn py_function_define(id: i64, name: *const PyStr, description: *const PyStr) {
    py_class_define(id, name, -1);
    (&mut *CLASSES.0.get())[id as usize].function = Some(text(description).to_string());
}

#[no_mangle]
pub unsafe extern "C" fn py_function_static(id: i64) -> *mut PyObject {
    let class = &mut (&mut *CLASSES.0.get())[id as usize];
    if class.value.is_null() {
        class.value = Box::leak(Box::new(PyObject { refs: 1, class: id as usize, assigned: 0 }));
    }
    (*class.value).refs += 1;
    class.value
}

#[no_mangle]
pub unsafe extern "C" fn py_function_name(function: *const PyObject, line: i64) -> *const PyStr {
    if function.is_null() {
        return raise(line, "AttributeError: 'NoneType' object has no attribute '__name__'");
    }
    check_alive(function);
    new_str(class_name(function))
}

#[no_mangle]
pub extern "C" fn py_not_callable(line: i64) {
    raise(line, "TypeError: 'NoneType' object is not callable")
}

/// Descriptions that end in "of" or "at" lack the object or the address.
unsafe fn function_repr(function: *mut PyObject, description: &str) -> String {
    if description.ends_with(" of") {
        let mut object = String::new();
        object_repr(*attributes(function) as *mut PyObject, &mut object);
        return format!("<{description} {object}>");
    }
    if description.ends_with(" at") {
        return format!("<{description} 0x{:016X}>", function as usize);
    }
    format!("<{description}>")
}

fn object_size(fields: usize) -> usize {
    (size_of::<PyObject>() + 8 * fields).next_multiple_of(16)
}

unsafe fn attributes(object: *mut PyObject) -> *mut u64 {
    object.add(1) as *mut u64
}

#[no_mangle]
pub unsafe extern "C" fn py_object_new(class: i64) -> *mut PyObject {
    #[cfg(rustpy_check)]
    LIVE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let class = class as usize;
    let fields = class_data(class).fields.len();
    let object = heap::allocate_block(object_size(fields)) as *mut PyObject;
    object.write(PyObject { refs: 1, class, assigned: 0 });
    std::ptr::write_bytes(attributes(object), 0, fields);
    object
}

#[no_mangle]
pub unsafe extern "C" fn py_object_retain(object: *mut PyObject) {
    if !object.is_null() {
        check_alive(object);
        (*object).refs += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_object_release(object: *mut PyObject) {
    if object.is_null() {
        return;
    }
    check_alive(object);
    (*object).refs -= 1;
    if (*object).refs > 0 {
        return;
    }
    // Freeing an object can free others, and those yet others. A long linked
    // list would need too much stack, so they have to wait their turn.
    struct Waiting {
        busy: bool,
        objects: Vec<*mut PyObject>,
    }
    static WAITING: Single<Waiting> = Single(std::cell::UnsafeCell::new(Waiting { busy: false, objects: Vec::new() }));
    let waiting = WAITING.0.get();
    if (*waiting).busy {
        return (*waiting).objects.push(object);
    }
    (*waiting).busy = true;
    free_object(object);
    while let Some(next) = (*waiting).objects.pop() {
        free_object(next);
    }
    (*waiting).busy = false;
}

unsafe fn free_object(object: *mut PyObject) {
    let fields = &class_data((*object).class).fields;
    for (i, kind) in fields.iter().enumerate() {
        release_values(*kind, [&*attributes(object).add(i)]);
    }
    #[cfg(not(rustpy_check))]
    heap::free_block(object as *mut u8, object_size(fields.len()));
    #[cfg(rustpy_check)]
    {
        // Kept and marked as dead, so that later use is noticed.
        (*object).refs = DEAD;
        LIVE.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_object_has(object: *const PyObject, attribute: i64) -> u8 {
    check_alive(object);
    ((*object).assigned >> attribute & 1) as u8
}

#[no_mangle]
pub unsafe extern "C" fn py_object_mark(object: *mut PyObject, attribute: i64) {
    check_alive(object);
    (*object).assigned |= 1 << attribute;
}

unsafe fn class_name(object: *const PyObject) -> &'static str {
    if object.is_null() { "NoneType" } else { class_data((*object).class).name.trim_start_matches('@') }
}

#[no_mangle]
pub unsafe extern "C" fn py_no_attribute(object: *const PyObject, name: *const PyStr, line: i64) {
    raise(line, &format!("AttributeError: '{}' object has no attribute '{}'", class_name(object), text(name)))
}

/// The method of an object that the runtime can call.
unsafe fn hook(object: *const PyObject, hook: usize) -> Option<(*const u8, usize)> {
    if object.is_null() {
        return None;
    }
    check_alive(object);
    class_data((*object).class).hooks[hook]
}

unsafe fn is_subclass(class: usize, of: usize) -> bool {
    let mut class = Some(class);
    while let Some(id) = class {
        if id == of {
            return true;
        }
        class = class_data(id).parent;
    }
    false
}

/// Compares with the method `index` of `a`, or else with `reflected` of `b`,
/// which goes first if `b` is of a subclass. `None` if neither works.
unsafe fn compare_objects(a: *mut PyObject, b: *mut PyObject, index: usize, reflected: usize) -> Option<bool> {
    let b_first = !a.is_null() && !b.is_null() && (*a).class != (*b).class && is_subclass((*b).class, (*a).class);
    if b_first {
        if let Some(result) = call_comparison(b, a, reflected) {
            return Some(result);
        }
    }
    call_comparison(a, b, index).or_else(|| if b_first { None } else { call_comparison(b, a, reflected) })
}

/// Calls a comparison method. `None` if there is none that accepts `other`.
unsafe fn call_comparison(object: *mut PyObject, other: *mut PyObject, index: usize) -> Option<bool> {
    let (function, owner) = hook(object, index)?;
    if other.is_null() {
        return None;
    }
    if !is_subclass((*other).class, owner) {
        return None;
    }
    // Compiled functions own their arguments.
    py_object_retain(object);
    py_object_retain(other);
    let function: unsafe extern "C" fn(*mut PyObject, *mut PyObject) -> u8 = std::mem::transmute(function);
    let result = function(object, other) != 0;
    check_raised();
    Some(result)
}

unsafe fn objects_equal(a: *mut PyObject, b: *mut PyObject) -> bool {
    compare_objects(a, b, HOOK_EQ, HOOK_EQ).unwrap_or(std::ptr::eq(a, b))
}

/// Evaluates an ordering such as `a < b`, given the index of its method.
unsafe fn object_order(a: *mut PyObject, b: *mut PyObject, index: usize, line: i64) -> bool {
    let (symbol, reflected) = match index {
        HOOK_LT => ("<", HOOK_GT),
        HOOK_LE => ("<=", HOOK_GE),
        HOOK_GT => (">", HOOK_LT),
        _ => (">=", HOOK_LE),
    };
    compare_objects(a, b, index, reflected).unwrap_or_else(|| {
        let (a, b) = (class_name(a), class_name(b));
        fail(line, &format!("TypeError: '{symbol}' not supported between instances of '{a}' and '{b}'"))
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_object_compare(a: *mut PyObject, b: *mut PyObject, op: i64, line: i64) -> u8 {
    guard(|| {
        let result = match op {
            0 => objects_equal(a, b),
            1 => !objects_equal(a, b),
            2 => object_order(a, b, HOOK_LT, line),
            3 => object_order(a, b, HOOK_LE, line),
            4 => object_order(a, b, HOOK_GT, line),
            _ => object_order(a, b, HOOK_GE, line),
        };
        result as u8
    })
}

unsafe fn call_len(object: *mut PyObject, line: i64) -> Option<i64> {
    let (function, _) = hook(object, HOOK_LEN)?;
    py_object_retain(object);
    let function: unsafe extern "C" fn(*mut PyObject) -> i64 = std::mem::transmute(function);
    let len = function(object);
    check_raised();
    if len < 0 {
        fail(line, "ValueError: __len__() should return >= 0");
    }
    Some(len)
}

#[no_mangle]
pub unsafe extern "C" fn py_object_len(object: *mut PyObject, line: i64) -> i64 {
    guard(|| {
        call_len(object, line)
            .unwrap_or_else(|| fail(line, &format!("TypeError: object of type '{}' has no len()", class_name(object))))
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_object_truthy(object: *mut PyObject, line: i64) -> u8 {
    guard(|| object_truthy(object, line) as u8)
}

unsafe fn object_truthy(object: *mut PyObject, line: i64) -> bool {
    if let Some((function, _)) = hook(object, HOOK_BOOL) {
        py_object_retain(object);
        let function: unsafe extern "C" fn(*mut PyObject) -> u8 = std::mem::transmute(function);
        let result = function(object);
        check_raised();
        return result != 0;
    }
    call_len(object, line).map_or(!object.is_null(), |len| len != 0)
}

unsafe fn call_to_str(object: *mut PyObject, index: usize) -> Option<*const PyStr> {
    let (function, _) = hook(object, index)?;
    py_object_retain(object);
    let function: unsafe extern "C" fn(*mut PyObject) -> *const PyStr = std::mem::transmute(function);
    let result = function(object);
    check_raised();
    Some(result)
}

#[no_mangle]
pub unsafe extern "C" fn py_object_repr(object: *mut PyObject) -> *const PyStr {
    guard(|| object_to_repr(object))
}

unsafe fn object_to_repr(object: *mut PyObject) -> *const PyStr {
    if object.is_null() {
        return new_str("None");
    }
    if let Some(description) = &class_data((*object).class).function {
        return new_str(&function_repr(object, description));
    }
    call_to_str(object, HOOK_REPR).unwrap_or_else(|| {
        if let Some(hidden) = hidden_text(object) {
            // An exception, or else a type.
            let args = if is_exception(object) { *attributes(object).add(ARGS) as *const PyStr } else { hidden };
            let name = if is_exception(object) { class_name(object) } else { "" };
            return new_str(&format!("{name}{}", text(args)));
        }
        new_str(&format!("<__main__.{} object at 0x{:016X}>", class_name(object), object as usize))
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_object_to_str(object: *mut PyObject) -> *const PyStr {
    guard(|| object_to_str(object))
}

unsafe fn object_to_str(object: *mut PyObject) -> *const PyStr {
    call_to_str(object, HOOK_STR).unwrap_or_else(|| match hidden_text(object) {
        Some(text) => {
            py_retain(text);
            text
        }
        None => object_to_repr(object),
    })
}

unsafe fn object_repr(object: *mut PyObject, out: &mut String) {
    let repr = object_to_repr(object);
    out.push_str(text(repr));
    py_release(repr as *mut PyStr);
}

#[no_mangle]
pub unsafe extern "C" fn py_object_print(object: *mut PyObject) {
    guard(|| {
        let text = object_to_str(object);
        py_print_str(text);
        py_release(text as *mut PyStr);
    })
}

// ---- Dicts ----

/// A dict. The entries are kept in insertion order, and a hash table holds
/// their indexes. Compiled code reads `len` directly.
#[repr(C)]
pub struct PyDict {
    refs: i64,
    /// The number of entries that are in use.
    len: usize,
    /// The kind of the keys, and above it that of the values.
    kind: i64,
    /// Removed entries stay, with a hash of 0, until the table is rebuilt.
    entries: Vec<Entry>,
    /// Open addressing with linear probing: 0 for a free place, or else the
    /// index of an entry plus 1. The size is a power of two, or 0.
    table: Vec<u32>,
}

#[derive(Clone, Copy)]
struct Entry {
    hash: u64,
    key: u64,
    value: u64,
}

/// Hashes a key. The result is never 0.
unsafe fn hash_key(kind: i64, key: u64) -> u64 {
    fn mix(state: u64, word: u64) -> u64 {
        let product = (state ^ word) as u128 * 0x9e37_79b9_7f4a_7c15_f39c_c060_5ced_c835;
        (product as u64) ^ ((product >> 64) as u64)
    }
    let hash = match kind & 15 {
        KIND_STR => {
            let bytes = text(key as *const PyStr).as_bytes();
            let mut chunks = bytes.chunks_exact(8);
            let mut hash = bytes.len() as u64;
            for chunk in &mut chunks {
                hash = mix(hash, u64::from_le_bytes(chunk.try_into().unwrap()));
            }
            let tail = chunks.remainder().iter().fold(0, |tail, byte| tail << 8 | *byte as u64);
            mix(hash, tail)
        }
        KIND_TUPLE => {
            let tuple = key as *const PyTuple;
            tuple_items(tuple).iter().enumerate().fold(1, |hash, (i, item)| mix(hash, hash_key((*tuple).kind >> (4 * i), *item)))
        }
        // 0.0 and -0.0 are equal.
        KIND_FLOAT if f64::from_bits(key) == 0.0 => mix(1, 0),
        _ => mix(1, key),
    };
    hash | 1 << 63
}

impl PyDict {
    fn value_kind(&self) -> i64 {
        self.kind >> 4
    }

    fn live(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(|entry| entry.hash != 0)
    }

    unsafe fn find(&self, hash: u64, key: u64) -> Option<usize> {
        let mask = self.table.len().checked_sub(1)?;
        let mut place = hash as usize & mask;
        while self.table[place] != 0 {
            let index = self.table[place] as usize - 1;
            let entry = &self.entries[index];
            if entry.hash == hash && values_equal(self.kind, entry.key, key) {
                return Some(index);
            }
            place = (place + 1) & mask;
        }
        None
    }

    fn place(table: &mut [u32], hash: u64, index: usize) {
        let mask = table.len() - 1;
        let mut place = hash as usize & mask;
        while table[place] != 0 {
            place = (place + 1) & mask;
        }
        table[place] = index as u32 + 1;
    }

    /// Makes room for `more` entries and drops the removed ones.
    fn rebuild(&mut self, more: usize) {
        let size = ((self.len + more) * 2).next_power_of_two().max(8);
        if size > u32::MAX as usize {
            fatal("MemoryError: dict is too large");
        }
        self.entries.retain(|entry| entry.hash != 0);
        self.table.clear();
        self.table.resize(size, 0);
        for (index, entry) in self.entries.iter().enumerate() {
            Self::place(&mut self.table, entry.hash, index);
        }
    }

    /// Adds a key that is not there yet. Takes ownership of key and value.
    fn insert(&mut self, hash: u64, key: u64, value: u64) -> &mut Entry {
        // Two thirds full, counting removed entries.
        if (self.entries.len() + 1) * 3 > self.table.len() * 2 {
            self.rebuild(self.len + 1);
        }
        let index = self.entries.len();
        Self::place(&mut self.table, hash, index);
        self.entries.push(Entry { hash, key, value });
        self.len += 1;
        &mut self.entries[index]
    }

    /// Removes an entry and returns its value, which the caller then owns.
    unsafe fn remove(&mut self, index: usize) -> u64 {
        let entry = self.entries[index];
        self.entries[index].hash = 0;
        self.len -= 1;
        if self.len == 0 {
            self.entries.clear();
            self.table.clear();
        }
        release_values(self.kind, &[entry.key]);
        entry.value
    }
}

unsafe fn dict<'a>(dict: *const PyDict) -> &'a PyDict {
    check_alive(dict);
    &*dict
}

unsafe fn dict_mut<'a>(dict: *mut PyDict) -> &'a mut PyDict {
    check_alive(dict);
    &mut *dict
}

fn new_dict(kind: i64, len: usize, entries: Vec<Entry>, table: Vec<u32>) -> *mut PyDict {
    #[cfg(rustpy_check)]
    LIVE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    Box::into_raw(Box::new(PyDict { refs: 1, len, kind, entries, table }))
}

#[no_mangle]
pub extern "C" fn py_dict_new(kind: i64, capacity: i64) -> *mut PyDict {
    let result = new_dict(kind, 0, Vec::new(), Vec::new());
    if capacity > 0 {
        unsafe { (*result).rebuild(capacity as usize) };
    }
    result
}

unsafe fn release_entries(kind: i64, entries: &[Entry]) {
    let live = || entries.iter().filter(|entry| entry.hash != 0);
    release_values(kind, live().map(|entry| &entry.key));
    release_values(kind >> 4, live().map(|entry| &entry.value));
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_release(this: *mut PyDict) {
    if this.is_null() {
        return;
    }
    check_alive(this);
    (*this).refs -= 1;
    if (*this).refs > 0 {
        return;
    }
    let kind = (*this).kind;
    release_entries(kind, &std::mem::take(&mut (*this).entries));
    #[cfg(not(rustpy_check))]
    drop(Box::from_raw(this));
    #[cfg(rustpy_check)]
    {
        // Kept, marked as dead and empty, so that later use is noticed.
        (*this).refs = DEAD;
        (*this).len = 0;
        (*this).table = Vec::new();
        LIVE.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }
}

unsafe fn key_error(kind: i64, key: u64, line: i64) -> ! {
    let mut message = "KeyError: ".to_string();
    value_repr(kind, key, &mut message);
    fail(line, &message)
}

/// The address of the value for a key that must exist.
#[no_mangle]
pub unsafe extern "C" fn py_dict_item(this: *const PyDict, key: u64, line: i64) -> *const u64 {
    let this = dict(this);
    match this.find(hash_key(this.kind, key), key) {
        Some(index) => &this.entries[index].value,
        None => guard(|| key_error(this.kind, key, line)),
    }
}

/// The address of the value for a key, which is added if necessary. The caller
/// must store a value there; a new one is 0.
#[no_mangle]
pub unsafe extern "C" fn py_dict_slot(this: *mut PyDict, key: u64) -> *mut u64 {
    let this = dict_mut(this);
    let hash = hash_key(this.kind, key);
    if let Some(index) = this.find(hash, key) {
        return &mut this.entries[index].value;
    }
    retain_values(this.kind, &[key]);
    &mut this.insert(hash, key, 0).value
}

/// The index of the next entry of a loop at or after `from`, or -1 at the end.
#[no_mangle]
pub unsafe extern "C" fn py_dict_next(this: *const PyDict, from: i64, len: i64, line: i64) -> i64 {
    let this = dict(this);
    if this.len as i64 != len {
        return raise(line, "RuntimeError: dictionary changed size during iteration");
    }
    let from = from as usize;
    let rest = this.entries.get(from..).unwrap_or(&[]);
    rest.iter().position(|entry| entry.hash != 0).map_or(-1, |skipped| (from + skipped) as i64)
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_entry_key(this: *const PyDict, index: i64) -> u64 {
    dict(this).entries[index as usize].key
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_entry_value(this: *const PyDict, index: i64) -> u64 {
    dict(this).entries[index as usize].value
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_contains(this: *const PyDict, key: u64) -> u8 {
    let this = dict(this);
    this.find(hash_key(this.kind, key), key).is_some() as u8
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_equal(a: *const PyDict, b: *const PyDict) -> u8 {
    guard(|| dicts_equal(a, b) as u8)
}

unsafe fn dicts_equal(a: *const PyDict, b: *const PyDict) -> bool {
    let (a, b) = (dict(a), dict(b));
    let same = |entry: &Entry| match b.find(entry.hash, entry.key) {
        Some(index) => values_equal(a.value_kind(), entry.value, b.entries[index].value),
        None => false,
    };
    a.len == b.len && a.live().all(same)
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_get(this: *const PyDict, key: u64, default: u64) -> u64 {
    let this = dict(this);
    let found = this.find(hash_key(this.kind, key), key);
    let value = found.map_or(default, |index| this.entries[index].value);
    retain_values(this.value_kind(), &[value]);
    value
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_pop(this: *mut PyDict, key: u64, line: i64) -> u64 {
    let this = dict_mut(this);
    match this.find(hash_key(this.kind, key), key) {
        Some(index) => this.remove(index),
        None => guard(|| key_error(this.kind, key, line)),
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_pop_or(this: *mut PyDict, key: u64, default: u64) -> u64 {
    let this = dict_mut(this);
    if let Some(index) = this.find(hash_key(this.kind, key), key) {
        return this.remove(index);
    }
    retain_values(this.value_kind(), &[default]);
    default
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_set_default(this: *mut PyDict, key: u64, default: u64) -> u64 {
    let this = dict_mut(this);
    let hash = hash_key(this.kind, key);
    let value = match this.find(hash, key) {
        Some(index) => this.entries[index].value,
        None => {
            retain_values(this.kind, &[key]);
            retain_values(this.value_kind(), &[default]);
            this.insert(hash, key, default).value
        }
    };
    retain_values(this.value_kind(), &[value]);
    value
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_update(this: *mut PyDict, other: *const PyDict) {
    if std::ptr::eq(this, other) {
        return;
    }
    let kind = (*this).kind;
    for entry in dict(other).live() {
        let slot = py_dict_slot(this, entry.key);
        retain_values(kind >> 4, &[entry.value]);
        let old = std::mem::replace(&mut *slot, entry.value);
        // The value of a new key is 0, a null pointer.
        release_values(kind >> 4, &[old]);
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_clear(this: *mut PyDict) {
    let this = dict_mut(this);
    let entries = std::mem::take(&mut this.entries);
    this.table.clear();
    this.len = 0;
    release_entries(this.kind, &entries);
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_add_rest(this: *mut PyDict, other: *const PyDict, names: *const PyStr) {
    let kind = (*this).kind;
    for entry in dict(other).live() {
        if !text(names).split(',').any(|name| name == text(entry.key as *const PyStr)) {
            let slot = py_dict_slot(this, entry.key);
            retain_values(kind >> 4, &[entry.value]);
            *slot = entry.value;
        }
    }
}

/// The names of missing arguments, as Python lists them.
fn missing(function: &str, what: &str, names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("'{name}'")).collect();
    let list = match &quoted[..] {
        [name] => name.clone(),
        [a, b] => format!("{a} and {b}"),
        [all @ .., last] => format!("{}, and {last}", all.join(", ")),
        [] => String::new(),
    };
    let plural = if names.len() == 1 { "" } else { "s" };
    format!("TypeError: {function}() missing {} required {what} argument{plural}: {list}", names.len())
}

/// Checks whether `*list` fits a function. The rule has the parts
/// `function|before|least|most|names|problem`: how many arguments come before
/// the list, how many the function takes in total, the names of all parameters,
/// and what is wrong if there are more, unless it is just the number.
#[no_mangle]
pub unsafe extern "C" fn py_check_items(list: *const PyList, rule: *const PyStr, line: i64) {
    guard(|| {
        let parts: Vec<&str> = text(rule).split('|').collect();
        let number = |i: usize| parts[i].parse::<usize>().unwrap_or(0);
        let (function, least, most) = (parts[0], number(2), number(3));
        let got = number(1) + items(list).len();
        if got < least {
            let names: Vec<&str> = parts[4].split(',').skip(got).take(least - got).collect();
            fail(line, &missing(function, "positional", &names));
        }
        if got > most {
            if !parts[5].is_empty() {
                fail(line, &format!("TypeError: {function}() {}", parts[5]));
            }
            let takes = if least == most { most.to_string() } else { format!("from {least} to {most}") };
            let plural = if (least, most) == (1, 1) { "" } else { "s" };
            let were = if got == 1 { "was" } else { "were" };
            fail(line, &format!("TypeError: {function}() takes {takes} positional argument{plural} but {got} {were} given"));
        }
    })
}

/// Checks whether `**dict` fits a function. The rule has the parts
/// `function|positional|keyword-only|optional|taken|unfit|rest`: names that must
/// be there, by kind, names that can be there, names that already have a value,
/// names for which the values have the wrong type, and `*` if the function
/// accepts any other name.
#[no_mangle]
pub unsafe extern "C" fn py_check_options(options: *const PyDict, rule: *const PyStr, line: i64) {
    guard(|| {
        let parts: Vec<&str> = text(rule).split('|').collect();
        let function = parts[0];
        let has = |part: usize, name: &str| parts[part].split(',').any(|known| known == name);
        let names: Vec<&str> = dict(options).live().map(|entry| text(entry.key as *const PyStr)).collect();
        for name in &names {
            if has(4, name) {
                fail(line, &format!("TypeError: {function}() got multiple values for argument '{name}'"));
            }
            if has(5, name) {
                fail(line, &format!("TypeError: {function}() cannot take '{name}' from '**' here, because its type differs from its default"));
            }
            if !has(1, name) && !has(2, name) && !has(3, name) && parts[6].is_empty() {
                fail(line, &format!("TypeError: {function}() got an unexpected keyword argument '{name}'"));
            }
        }
        for (part, what) in [(1, "positional"), (2, "keyword-only")] {
            let absent: Vec<&str> = parts[part].split(',').filter(|name| !name.is_empty() && !names.contains(name)).collect();
            if !absent.is_empty() {
                fail(line, &missing(function, what, &absent));
            }
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_copy(this: *const PyDict) -> *mut PyDict {
    let this = dict(this);
    retain_values(this.kind, this.live().map(|entry| &entry.key));
    retain_values(this.value_kind(), this.live().map(|entry| &entry.value));
    new_dict(this.kind, this.len, this.entries.clone(), this.table.clone())
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_keys(this: *const PyDict) -> *mut PyList {
    let this = dict(this);
    let keys: Vec<u64> = this.live().map(|entry| entry.key).collect();
    retain_values(this.kind, &keys);
    new_list(this.kind & 15, keys)
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_values(this: *const PyDict) -> *mut PyList {
    let this = dict(this);
    let values: Vec<u64> = this.live().map(|entry| entry.value).collect();
    retain_values(this.value_kind(), &values);
    new_list(this.value_kind(), values)
}

unsafe fn dict_repr(this: *const PyDict, out: &mut String) {
    let this = dict(this);
    out.push('{');
    for (i, entry) in this.live().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        value_repr(this.kind, entry.key, out);
        out.push_str(": ");
        value_repr(this.value_kind(), entry.value, out);
    }
    out.push('}');
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_to_str(this: *const PyDict) -> *const PyStr {
    guard(|| {
        let mut out = String::new();
        dict_repr(this, &mut out);
        new_str(&out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_dict_print(this: *const PyDict) {
    guard(|| {
        let mut out = String::new();
        dict_repr(this, &mut out);
        write(&out);
    })
}

// ---- Formatting ----

/// A format such as `>8.2f`, see "Format Specification Mini-Language" in the
/// Python documentation.
struct Spec {
    fill: char,
    /// One of `<`, `>`, `^` and `=`, which pads after the sign.
    align: char,
    sign: char,
    no_negative_zero: bool,
    alternate: bool,
    width: usize,
    /// `,` or `_`
    separator: Option<char>,
    precision: Option<usize>,
    /// The type, such as `f`, or a space if there is none.
    kind: char,
}

const MAX_PRECISION: usize = u16::MAX as usize;

impl Spec {
    fn parse(spec: &str, type_name: &str, line: i64) -> Spec {
        let chars: Vec<char> = spec.chars().collect();
        let mut at = 0;
        let is_align = |i: usize| chars.get(i).is_some_and(|c| "<>^=".contains(*c));
        let default_align = if type_name == "str" { '<' } else { '>' };
        let mut result = Spec {
            fill: ' ',
            align: default_align,
            sign: '-',
            no_negative_zero: false,
            alternate: false,
            width: 0,
            separator: None,
            precision: None,
            kind: ' ',
        };
        let (mut has_fill, mut has_align) = (false, false);
        if is_align(1) {
            (result.fill, result.align) = (chars[0], chars[1]);
            (has_fill, has_align) = (true, true);
            at = 2;
        } else if is_align(0) {
            result.align = chars[0];
            has_align = true;
            at = 1;
        }
        let eat = |at: &mut usize, options: &str| {
            let c = chars.get(*at).copied().filter(|c| options.contains(*c));
            *at += c.is_some() as usize;
            c
        };
        let sign = eat(&mut at, " +-");
        result.sign = sign.unwrap_or('-');
        result.no_negative_zero = eat(&mut at, "z").is_some();
        result.alternate = eat(&mut at, "#").is_some();
        if !has_fill && eat(&mut at, "0").is_some() {
            result.fill = '0';
            if !has_align && default_align == '>' {
                result.align = '=';
            }
        }
        let number = |at: &mut usize| {
            let start = *at;
            while chars.get(*at).is_some_and(|c| c.is_ascii_digit()) {
                *at += 1;
            }
            let digits: String = chars[start..*at].iter().collect();
            if digits.is_empty() {
                return None;
            }
            match digits.parse::<i64>() {
                Ok(number) => Some(number as usize),
                Err(_) => fail(line, "ValueError: Too many decimal digits in format string"),
            }
        };
        result.width = number(&mut at).unwrap_or(0);
        result.separator = eat(&mut at, ",_");
        if result.separator.is_some() {
            if let Some(second) = eat(&mut at, ",_") {
                let same = Some(second) == result.separator;
                let what = if same { format!("Cannot specify '{second}' with '{second}'.") } else { "Cannot specify both ',' and '_'.".into() };
                fail(line, &format!("ValueError: {what}"));
            }
        }
        if eat(&mut at, ".").is_some() {
            result.precision = number(&mut at);
            if result.precision.is_none() {
                fail(line, "ValueError: Format specifier missing precision");
            }
        }
        match chars[at..] {
            [] => {}
            [kind] => result.kind = kind,
            _ => fail(line, &format!("ValueError: Invalid format specifier '{spec}' for object of type '{type_name}'")),
        }
        let kind = result.kind;
        let known = match type_name {
            "str" => " s",
            "float" => " eEfFgGn%",
            _ => " bcdoxXneEfFgG%",
        };
        if !known.contains(kind) {
            fail(line, &format!("ValueError: Unknown format code '{kind}' for object of type '{type_name}'"));
        }
        if let Some(separator) = result.separator {
            let kind = if type_name == "str" { 's' } else { kind };
            if !" deEfFgG%".contains(kind) && !(separator == '_' && "boxX".contains(kind)) {
                fail(line, &format!("ValueError: Cannot specify '{separator}' with '{kind}'."));
            }
        }
        if type_name == "str" {
            let problem = match () {
                _ if sign == Some(' ') => "Space not allowed in string format specifier",
                _ if sign.is_some() => "Sign not allowed in string format specifier",
                _ if result.no_negative_zero => "Negative zero coercion (z) not allowed in string format specifier",
                _ if result.alternate => "Alternate form (#) not allowed in string format specifier",
                _ if result.align == '=' => "'=' alignment not allowed in string format specifier",
                _ => return result,
            };
            fail(line, &format!("ValueError: {problem}"));
        }
        result
    }

    /// Puts together a number: `digits` is its integer part, `rest` what comes
    /// after that.
    fn number(&self, negative: bool, prefix: &str, digits: &str, rest: &str, group: usize) -> *const PyStr {
        let sign = match self.sign {
            _ if negative => "-",
            '+' => "+",
            ' ' => " ",
            _ => "",
        };
        let fixed = sign.len() + prefix.len() + rest.len();
        // Zeros used as padding are grouped like the other digits.
        let zeros = self.fill == '0' && self.align == '=' && !digits.is_empty();
        match self.separator {
            Some(separator) if !digits.is_empty() => {
                let least = if zeros { self.width.saturating_sub(fixed) } else { 0 };
                self.pad(&[sign, prefix], &[&group_digits(digits, separator, group, least), rest])
            }
            _ => self.pad(&[sign, prefix], &[digits, rest]),
        }
    }

    /// Joins the parts and pads them to the width; with the alignment `=`,
    /// between the start and the end.
    fn pad(&self, start: &[&str], end: &[&str]) -> *const PyStr {
        let count = |parts: &[&str]| parts.iter().map(|part| part.chars().count()).sum::<usize>();
        let size: usize = start.iter().chain(end).map(|part| part.len()).sum();
        let chars = count(start) + count(end);
        let missing = self.width.saturating_sub(chars);
        let (left, middle, right) = match self.align {
            '<' => (0, 0, missing),
            '^' => (missing / 2, 0, missing - missing / 2),
            '=' => (0, missing, 0),
            _ => (missing, 0, 0),
        };
        let mut buffer = [0; 4];
        let fill: &str = self.fill.encode_utf8(&mut buffer);
        let result = heap::allocate(size.saturating_add(missing.saturating_mul(fill.len())));
        let repeat = |count| (0..count).for_each(|_| unsafe { push(result, fill, 1) });
        let write = |parts: &[&str]| parts.iter().for_each(|part| unsafe { push(result, part, 0) });
        repeat(left);
        write(start);
        repeat(middle);
        write(end);
        repeat(right);
        unsafe { (*result).chars += chars };
        result
    }
}

/// Calls `format` with a parsed format. The latest one written in the program is
/// remembered for each type, because loops use the same ones over and over.
unsafe fn with_spec(
    spec: *const PyStr,
    type_name: &'static str,
    line: i64,
    format: impl FnOnce(&Spec) -> *const PyStr,
) -> *const PyStr {
    const PLACES: usize = 16;
    struct Cache(std::cell::UnsafeCell<[Option<(*const PyStr, &'static str, Spec)>; PLACES]>);
    // Only the thread that runs the program formats values.
    unsafe impl Sync for Cache {}
    static CACHE: Cache = Cache(std::cell::UnsafeCell::new([const { None }; PLACES]));

    let source = text(spec);
    // Other strings can be freed, and their address used again.
    if (*spec).refs != IMMORTAL {
        return format(&Spec::parse(source, type_name, line));
    }
    let place = &mut (*CACHE.0.get())[spec as usize / 8 % PLACES];
    match place {
        Some((known, name, parsed)) if *known == spec && *name == type_name => format(parsed),
        _ => format(&place.insert((spec, type_name, Spec::parse(source, type_name, line))).2),
    }
}

/// Inserts separators between groups of digits, and leading zeros until the
/// result has at least `least` characters.
fn group_digits(digits: &str, separator: char, group: usize, least: usize) -> String {
    let mut digits = digits.bytes().rev().peekable();
    let mut result = Vec::with_capacity(32);
    loop {
        for i in 0..group {
            // A separator is always followed by a digit.
            if digits.peek().is_some() || result.len() < least || i == 0 {
                result.push(digits.next().unwrap_or(b'0'));
            }
        }
        if digits.peek().is_none() && result.len() >= least {
            break;
        }
        result.push(separator as u8);
    }
    result.reverse();
    String::from_utf8(result).unwrap()
}

fn format_int(n: i64, spec: &Spec, line: i64) -> *const PyStr {
    let size = n.unsigned_abs();
    let mut buffer = [0; 20];
    let text;
    let (prefix, digits) = match spec.kind {
        'e' | 'E' | 'f' | 'F' | 'g' | 'G' | '%' => return format_float(n as f64, spec, line),
        'b' => ("0b", { text = format!("{size:b}"); &text[..] }),
        'o' => ("0o", { text = format!("{size:o}"); &text[..] }),
        'x' => ("0x", { text = format!("{size:x}"); &text[..] }),
        'X' => ("0X", { text = format!("{size:X}"); &text[..] }),
        _ => ("", int_repr(n, &mut buffer).trim_start_matches('-')),
    };
    if spec.precision.is_some() {
        fail(line, "ValueError: Precision not allowed in integer format specifier");
    }
    if spec.no_negative_zero {
        fail(line, "ValueError: Negative zero coercion (z) not allowed in format specifier for integers");
    }
    if spec.kind == 'c' {
        if spec.sign != '-' {
            fail(line, "ValueError: Sign not allowed with integer format specifier 'c'");
        }
        if spec.alternate {
            fail(line, "ValueError: Alternate form (#) not allowed with integer format specifier 'c'");
        }
        let Some(c) = u32::try_from(n).ok().and_then(char::from_u32) else {
            fail(line, "OverflowError: %c arg not in range(0x110000)");
        };
        return spec.pad(&[], &[c.encode_utf8(&mut [0; 4])]);
    }
    let group = if prefix.is_empty() { 3 } else { 4 };
    spec.number(n < 0, if spec.alternate { prefix } else { "" }, digits, "", group)
}

/// Formats with an exponent of at least two digits, as Python does.
fn scientific(n: f64, decimals: usize) -> (String, i32) {
    let text = format!("{n:.decimals$e}");
    let (digits, exponent) = text.split_once('e').unwrap();
    (digits.to_string(), exponent.parse().unwrap())
}

fn exponent_text(exponent: i32) -> String {
    format!("e{}{:02}", if exponent < 0 { '-' } else { '+' }, exponent.abs())
}

fn format_float(n: f64, spec: &Spec, line: i64) -> *const PyStr {
    if spec.precision.is_some_and(|p| p > MAX_PRECISION) {
        fail(line, "ValueError: precision too big");
    }
    let percent = spec.kind == '%';
    let size = if percent { n.abs() * 100.0 } else { n.abs() };
    let upper = spec.kind.is_ascii_uppercase();
    let mut negative = n.is_sign_negative() && !n.is_nan();
    if !size.is_finite() {
        let name = if n.is_nan() { "nan" } else { "inf" };
        let name = if upper { name.to_uppercase() } else { name.to_string() };
        return spec.number(negative, "", "", &(name + if percent { "%" } else { "" }), 3);
    }
    let mut exponent = String::new();
    let mut digits = match (spec.kind.to_ascii_lowercase(), spec.precision) {
        ('f' | '%', precision) => format!("{size:.*}", precision.unwrap_or(6)),
        ('e', precision) => {
            let (digits, power) = scientific(size, precision.unwrap_or(6));
            exponent = exponent_text(power);
            digits
        }
        (' ', None) => {
            let text = float_repr(size);
            let (digits, power) = text.split_once('e').unwrap_or((&text, ""));
            if !power.is_empty() {
                exponent = format!("e{power}");
            }
            digits.to_string()
        }
        (kind, precision) => {
            let precision = precision.unwrap_or(6).max(1);
            let (mut digits, power) = scientific(size, precision - 1);
            // Without a type, there is always a digit after the point.
            let limit = precision as i32 - (kind == ' ') as i32;
            let fixed = power >= -4 && power < limit;
            if fixed {
                digits = format!("{size:.*}", (precision as i32 - 1 - power) as usize);
            } else {
                exponent = exponent_text(power);
            }
            if digits.contains('.') && !spec.alternate {
                digits.truncate(digits.trim_end_matches('0').trim_end_matches('.').len());
            }
            if fixed && kind == ' ' && !digits.contains('.') {
                digits.push_str(".0");
            }
            digits
        }
    };
    if spec.alternate && !digits.contains('.') {
        digits.push('.');
    }
    if spec.no_negative_zero && digits.bytes().all(|c| matches!(c, b'0' | b'.')) {
        negative = false;
    }
    let point = digits.find('.').unwrap_or(digits.len());
    if upper {
        exponent.make_ascii_uppercase();
    }
    digits.push_str(&exponent);
    if percent {
        digits.push('%');
    }
    spec.number(negative, "", &digits[..point], &digits[point..], 3)
}

#[no_mangle]
pub unsafe extern "C" fn py_format_int(n: i64, spec: *const PyStr, line: i64) -> *const PyStr {
    guard(|| {
        if text(spec).is_empty() {
            return py_int_to_str(n);
        }
        with_spec(spec, "int", line, |spec| format_int(n, spec, line))
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_format_bool(b: u8, spec: *const PyStr, line: i64) -> *const PyStr {
    guard(|| {
        if text(spec).is_empty() {
            return py_bool_to_str(b);
        }
        with_spec(spec, "bool", line, |spec| format_int(b as i64, spec, line))
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_format_float(n: f64, spec: *const PyStr, line: i64) -> *const PyStr {
    guard(|| {
        with_spec(spec, "float", line, |spec| format_float(n, spec, line))
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_format_str(s: *const PyStr, spec: *const PyStr, line: i64) -> *const PyStr {
    guard(|| {
        let text = text(s);
        with_spec(spec, "str", line, |spec| {
            let end = spec.precision.and_then(|chars| text.char_indices().nth(chars)).map_or(text.len(), |(i, _)| i);
            spec.pad(&[], &[&text[..end]])
        })
    })
}

/// What Python calls the type of a value.
unsafe fn type_name(kind: i64, value: u64) -> &'static str {
    match kind & 15 {
        KIND_INT => "int",
        KIND_FLOAT => "float",
        KIND_BOOL => "bool",
        KIND_STR => "str",
        KIND_LIST => "list",
        KIND_DICT => "dict",
        KIND_TUPLE => "tuple",
        KIND_OBJECT => class_name(value as *const PyObject),
        _ => "NoneType",
    }
}

/// `format % values`, where the values are in a tuple.
#[no_mangle]
pub unsafe extern "C" fn py_str_percent(format: *const PyStr, values: *const PyTuple, line: i64) -> *const PyStr {
    guard(|| {
        let chars: Vec<char> = text(format).chars().collect();
        let (kinds, values) = ((*values).kind, tuple_items(values));
        let mut out = String::new();
        let (mut at, mut used) = (0, 0);
        // Only a dict has values with names, and then it is the only value.
        let mapping = match values {
            [value] if kinds & 15 == KIND_DICT => Some(dict(*value as *const PyDict)),
            _ => None,
        };
        let mut next = || {
            let Some(value) = values.get(used) else { fail(line, "TypeError: not enough arguments for format string") };
            used += 1;
            (kinds >> (4 * (used - 1)) & 15, *value)
        };
        while at < chars.len() {
            let c = chars[at];
            at += 1;
            if c != '%' {
                out.push(c);
                continue;
            }
            let peek = |at: usize| match chars.get(at) {
                Some(c) => *c,
                None => fail(line, "ValueError: incomplete format"),
            };
            let mut named = None;
            if peek(at) == '(' {
                let Some(mapping) = mapping else { fail(line, "TypeError: format requires a mapping") };
                let (start, mut depth) = (at + 1, 1);
                while depth > 0 {
                    at += 1;
                    match chars.get(at) {
                        Some('(') => depth += 1,
                        Some(')') => depth -= 1,
                        Some(_) => {}
                        None => fail(line, "ValueError: incomplete format key"),
                    }
                }
                let key = new_str(&chars[start..at].iter().collect::<String>());
                at += 1;
                let is_str = mapping.kind & 15 == KIND_STR;
                let found = if is_str { mapping.find(hash_key(KIND_STR, key as u64), key as u64) } else { None };
                let Some(index) = found else {
                    let mut message = "KeyError: ".to_string();
                    str_repr(text(key), &mut message);
                    py_release(key as *mut PyStr);
                    fail(line, &message);
                };
                py_release(key as *mut PyStr);
                named = Some((mapping.value_kind() & 15, mapping.entries[index].value));
            }
            let (mut left, mut zeros, mut alternate, mut sign) = (false, false, false, "");
            loop {
                match peek(at) {
                    '-' => left = true,
                    '0' => zeros = true,
                    '#' => alternate = true,
                    '+' => sign = "+",
                    ' ' if sign.is_empty() => sign = " ",
                    ' ' => {}
                    _ => break,
                }
                at += 1;
            }
            let mut number = |at: &mut usize| {
                if peek(*at) == '*' {
                    *at += 1;
                    return match next() {
                        (KIND_INT | KIND_BOOL, value) => value as i64,
                        _ => fail(line, "TypeError: * wants int"),
                    };
                }
                let mut number = 0i64;
                while let Some(digit) = peek(*at).to_digit(10) {
                    number = number * 10 + digit as i64;
                    if number > i32::MAX as i64 {
                        fail(line, "ValueError: width too big");
                    }
                    *at += 1;
                }
                number
            };
            let width = number(&mut at);
            left |= width < 0;
            let width = width.unsigned_abs() as usize;
            let mut precision = None;
            if peek(at) == '.' {
                at += 1;
                precision = Some(number(&mut at).max(0) as usize);
            }
            while matches!(peek(at), 'h' | 'l' | 'L') {
                at += 1;
            }
            let code = peek(at);
            at += 1;
            if code == '%' {
                out.push('%');
                continue;
            }
            let (kind, value) = named.unwrap_or_else(&mut next);
            let (start, body) = match code {
                's' | 'r' | 'a' => {
                    let mut body = String::new();
                    match kind {
                        KIND_STR if code == 's' => body.push_str(text(value as *const PyStr)),
                        KIND_OBJECT if code == 's' => {
                            let result = object_to_str(value as *mut PyObject);
                            body.push_str(text(result));
                            py_release(result as *mut PyStr);
                        }
                        _ => value_repr(kind, value, &mut body),
                    }
                    if code == 'a' {
                        let escape = |c: char| match c as u32 {
                            0..=0x7f => c.to_string(),
                            n @ 0x80..=0xff => format!("\\x{n:02x}"),
                            n @ 0x100..=0xffff => format!("\\u{n:04x}"),
                            n => format!("\\U{n:08x}"),
                        };
                        body = body.chars().map(escape).collect();
                    }
                    if let Some(precision) = precision {
                        body = body.chars().take(precision).collect();
                    }
                    zeros = false;
                    (String::new(), body)
                }
                'c' => {
                    let c = match kind {
                        KIND_INT | KIND_BOOL => u32::try_from(value as i64).ok().and_then(char::from_u32),
                        KIND_STR if (*(value as *const PyStr)).chars == 1 => text(value as *const PyStr).chars().next(),
                        _ => fail(line, "TypeError: %c requires int or char"),
                    };
                    let Some(c) = c else { fail(line, "OverflowError: %c arg not in range(0x110000)") };
                    zeros = false;
                    (String::new(), c.to_string())
                }
                'd' | 'i' | 'u' | 'o' | 'x' | 'X' => {
                    let is_decimal = matches!(code, 'd' | 'i' | 'u');
                    let n = match kind {
                        KIND_INT | KIND_BOOL => value as i64,
                        KIND_FLOAT if is_decimal => {
                            let n = py_float_to_int(f64::from_bits(value), line);
                            check_raised();
                            n
                        }
                        _ => {
                            let wanted = if is_decimal { "a real number" } else { "an integer" };
                            let name = type_name(kind, value);
                            fail(line, &format!("TypeError: %{code} format: {wanted} is required, not {name}"));
                        }
                    };
                    let size = n.unsigned_abs();
                    let (prefix, digits) = match code {
                        'o' => ("0o", format!("{size:o}")),
                        'x' => ("0x", format!("{size:x}")),
                        'X' => ("0X", format!("{size:X}")),
                        _ => ("", size.to_string()),
                    };
                    let sign = if n < 0 { "-" } else { sign };
                    let prefix = if alternate { prefix } else { "" };
                    let missing = precision.unwrap_or(0).saturating_sub(digits.len());
                    (format!("{sign}{prefix}"), "0".repeat(missing) + &digits)
                }
                'e' | 'E' | 'f' | 'F' | 'g' | 'G' => {
                    let n = match kind {
                        KIND_INT | KIND_BOOL => value as i64 as f64,
                        KIND_FLOAT => f64::from_bits(value),
                        _ => fail(line, &format!("TypeError: must be real number, not {}", type_name(kind, value))),
                    };
                    let negative = n.is_sign_negative() && !n.is_nan();
                    let spec = Spec {
                        fill: ' ',
                        align: '>',
                        sign: '-',
                        no_negative_zero: false,
                        alternate,
                        width: 0,
                        separator: None,
                        precision,
                        kind: code,
                    };
                    let result = format_float(if negative { -n } else { n }, &spec, line);
                    let body = text(result).to_string();
                    py_release(result as *mut PyStr);
                    (if negative { "-" } else { sign }.to_string(), body)
                }
                _ => {
                    let place = at - 1;
                    fail(line, &format!("ValueError: unsupported format character '{code}' (0x{:x}) at index {place}", code as u32));
                }
            };
            let missing = width.saturating_sub(start.chars().count() + body.chars().count());
            if !left && !zeros {
                out.extend(std::iter::repeat(' ').take(missing));
            }
            out.push_str(&start);
            if !left && zeros {
                out.extend(std::iter::repeat('0').take(missing));
            }
            out.push_str(&body);
            if left {
                out.extend(std::iter::repeat(' ').take(missing));
            }
        }
        // Python accepts a single list or dict that is not used.
        if used < values.len() && !(values.len() == 1 && matches!(kinds & 15, KIND_LIST | KIND_DICT)) {
            fail(line, "TypeError: not all arguments converted during string formatting");
        }
        new_str(&out)
    })
}

// ---- Integers ----

#[no_mangle]
pub extern "C" fn py_int_shl(a: i64, count: i64, line: i64) -> i64 {
    if count < 0 {
        return raise(line, "ValueError: negative shift count");
    }
    if a == 0 {
        return 0;
    }
    let result = if count < 64 { a.wrapping_shl(count as u32) } else { 0 };
    if count >= 64 || result >> count != a {
        return overflow(line);
    }
    result
}

#[no_mangle]
pub extern "C" fn py_int_shr(a: i64, count: i64, line: i64) -> i64 {
    if count < 0 {
        return raise(line, "ValueError: negative shift count");
    }
    a >> count.min(63)
}

/// `pow(base, exponent, modulus)`. The result has the sign of the modulus.
#[no_mangle]
pub extern "C" fn py_pow_mod(base: i64, exponent: i64, modulus: i64, line: i64) -> i64 {
    guard(|| {
        if modulus == 0 {
            fail(line, "ValueError: pow() 3rd argument cannot be 0");
        }
        let size = (modulus as i128).abs();
        let mut base = (base as i128).rem_euclid(size);
        if exponent < 0 {
            // Euclid's algorithm finds the inverse.
            let (mut a, mut b, mut x, mut y) = (base, size, 1i128, 0i128);
            while b != 0 {
                let quotient = a / b;
                (a, b, x, y) = (b, a - quotient * b, y, x - quotient * y);
            }
            if a != 1 {
                fail(line, "ValueError: base is not invertible for the given modulus");
            }
            base = x.rem_euclid(size);
        }
        let mut rest = exponent.unsigned_abs();
        let mut result = 1 % size;
        while rest != 0 {
            if rest & 1 != 0 {
                result = result * base % size;
            }
            base = base * base % size;
            rest >>= 1;
        }
        (if modulus < 0 && result != 0 { result - size } else { result }) as i64
    })
}

/// Rounds to a power of ten if `digits` is negative; a tie goes to the even one.
#[no_mangle]
pub extern "C" fn py_round_int(n: i64, digits: i64, line: i64) -> i64 {
    if digits >= 0 {
        return n;
    }
    if digits < -19 {
        return 0;
    }
    let unit = 10i128.pow(digits.unsigned_abs() as u32);
    let (quotient, rest) = ((n as i128).div_euclid(unit), (n as i128).rem_euclid(unit));
    let up = rest * 2 > unit || (rest * 2 == unit && quotient % 2 != 0);
    i64::try_from((quotient + up as i128) * unit).unwrap_or_else(|_| overflow(line))
}

/// The last value of a range that is not empty.
#[no_mangle]
pub extern "C" fn py_range_last(start: i64, step: i64, count: i64) -> i64 {
    start.wrapping_add(step.wrapping_mul(count.wrapping_sub(1)))
}

/// Compares exactly; converting the int to a float first could round it.
#[no_mangle]
pub extern "C" fn py_int_float_compare(a: i64, b: f64, op: i64) -> u8 {
    const LIMIT: f64 = 9223372036854775808.0; // 2**63
    let order = if b.is_nan() {
        None
    } else if b >= LIMIT {
        Some(Ordering::Less)
    } else if b < -LIMIT {
        Some(Ordering::Greater)
    } else {
        let fraction = 0.0f64.partial_cmp(&b.fract()).unwrap();
        Some(a.cmp(&(b.trunc() as i64)).then(fraction))
    };
    satisfies(order, op)
}

/// Whether the outcome of a comparison makes the given `CompareOp` true.
fn satisfies(order: Option<Ordering>, op: i64) -> u8 {
    let result = match op {
        0 => order == Some(Ordering::Equal),
        1 => order != Some(Ordering::Equal),
        2 => order == Some(Ordering::Less),
        3 => order.is_some_and(Ordering::is_le),
        4 => order == Some(Ordering::Greater),
        _ => order.is_some_and(Ordering::is_ge),
    };
    result as u8
}

#[no_mangle]
pub extern "C" fn py_int_div(a: i64, b: i64, line: i64) -> f64 {
    if b == 0 {
        return raise(line, "ZeroDivisionError: division by zero");
    }
    const EXACT: u64 = 1 << 53;
    if a == 0 || (a.unsigned_abs() <= EXACT && b.unsigned_abs() <= EXACT) {
        return a as f64 / b as f64;
    }
    // Rounding both operands and then the quotient could be off by one digit.
    // Divide with at least 64 quotient bits instead, and round only once.
    let (n, d) = (a.unsigned_abs() as u128, b.unsigned_abs() as u128);
    let shift = n.leading_zeros();
    let n = n << shift;
    let quotient = (n / d) | (n % d != 0) as u128;
    let result = quotient as f64 / 2f64.powi(shift as i32);
    if (a < 0) != (b < 0) { -result } else { result }
}

#[no_mangle]
pub extern "C" fn py_int_floor_div(a: i64, b: i64, line: i64) -> i64 {
    if b == 0 {
        return raise(line, "ZeroDivisionError: integer division or modulo by zero");
    }
    match a.checked_div(b) {
        Some(q) => q - (a % b != 0 && (a < 0) != (b < 0)) as i64,
        None => overflow(line),
    }
}

#[no_mangle]
pub extern "C" fn py_int_mod(a: i64, b: i64, line: i64) -> i64 {
    if b == 0 {
        return raise(line, "ZeroDivisionError: integer modulo by zero");
    }
    let r = a.wrapping_rem(b);
    if r != 0 && (r < 0) != (b < 0) { r + b } else { r }
}

#[no_mangle]
pub extern "C" fn py_int_pow(base: i64, exponent: i64, line: i64) -> i64 {
    if exponent < 0 {
        return raise(line, "ValueError: a negative exponent gives a float; write a float base such as 2.0");
    }
    let result = match base {
        0 | 1 => Some(if exponent == 0 { 1 } else { base }),
        -1 => Some(if exponent % 2 == 0 { 1 } else { -1 }),
        _ => u32::try_from(exponent).ok().and_then(|e| base.checked_pow(e)),
    };
    result.unwrap_or_else(|| overflow(line))
}

/// The number of values in a range, as an unsigned 64-bit integer.
#[no_mangle]
pub extern "C" fn py_range_len(start: i64, stop: i64, step: i64, line: i64) -> i64 {
    if step == 0 {
        return raise(line, "ValueError: range() arg 3 must not be zero");
    }
    let (start, stop, step) = (start as i128, stop as i128, step as i128);
    let (span, step) = if step > 0 { (stop - start, step) } else { (start - stop, -step) };
    if span <= 0 { 0 } else { ((span + step - 1) / step) as u64 as i64 }
}

// ---- Floats ----

#[no_mangle]
pub extern "C" fn py_float_div(a: f64, b: f64, line: i64) -> f64 {
    if b == 0.0 {
        return raise(line, "ZeroDivisionError: float division by zero");
    }
    a / b
}

/// Returns the floored quotient and the modulo, computed as CPython does.
fn div_mod(a: f64, b: f64) -> (f64, f64) {
    let mut modulo = a % b;
    let mut quotient = (a - modulo) / b;
    if modulo == 0.0 {
        modulo = 0f64.copysign(b);
    } else if (b < 0.0) != (modulo < 0.0) {
        modulo += b;
        quotient -= 1.0;
    }
    if quotient == 0.0 {
        return (0f64.copysign(a / b), modulo);
    }
    let floor = quotient.floor();
    (if quotient - floor > 0.5 { floor + 1.0 } else { floor }, modulo)
}

#[no_mangle]
pub extern "C" fn py_float_floor_div(a: f64, b: f64, line: i64) -> f64 {
    if b == 0.0 {
        return raise(line, "ZeroDivisionError: float floor division by zero");
    }
    div_mod(a, b).0
}

#[no_mangle]
pub extern "C" fn py_float_mod(a: f64, b: f64, line: i64) -> f64 {
    if b == 0.0 {
        return raise(line, "ZeroDivisionError: float modulo by zero");
    }
    div_mod(a, b).1
}

/// The `pow` of the GNU toolchain for Windows can be off in the last digits, so
/// call the one in the system's C runtime, which is also what CPython uses.
#[cfg(all(windows, target_env = "gnu"))]
fn pow(a: f64, b: f64) -> f64 {
    use std::ffi::{c_char, c_void};
    extern "system" {
        fn LoadLibraryA(name: *const c_char) -> *mut c_void;
        fn GetProcAddress(library: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    type Pow = extern "C" fn(f64, f64) -> f64;
    static POW: std::sync::OnceLock<Option<Pow>> = std::sync::OnceLock::new();
    let function = POW.get_or_init(|| unsafe {
        let library = LoadLibraryA(c"ucrtbase.dll".as_ptr());
        if library.is_null() {
            return None;
        }
        // A null address becomes `None`.
        std::mem::transmute::<*mut c_void, Option<Pow>>(GetProcAddress(library, c"pow".as_ptr()))
    });
    function.map_or_else(|| a.powf(b), |pow| pow(a, b))
}

#[cfg(not(all(windows, target_env = "gnu")))]
fn pow(a: f64, b: f64) -> f64 {
    a.powf(b)
}

#[no_mangle]
pub extern "C" fn py_float_pow(a: f64, b: f64, line: i64) -> f64 {
    if a == 0.0 && b < 0.0 {
        return raise(line, "ZeroDivisionError: 0.0 cannot be raised to a negative power");
    }
    if a < 0.0 && a.is_finite() && b.is_finite() && b.fract() != 0.0 {
        return raise(line, "ValueError: the result is complex, which is not supported");
    }
    let result = pow(a, b);
    if result.is_infinite() && a.is_finite() && b.is_finite() {
        return raise(line, "OverflowError: float result is too large");
    }
    result
}

#[no_mangle]
pub extern "C" fn py_round_float(n: f64, line: i64) -> i64 {
    py_float_to_int(n.round_ties_even(), line)
}

/// Rounds the exact value of `n` to some digits after the point, or before it
/// if `digits` is negative. The result is the float closest to that.
#[no_mangle]
pub extern "C" fn py_round_float_to(n: f64, digits: i64, line: i64) -> f64 {
    // With more digits than this, every float stays as it is.
    if !n.is_finite() || n == 0.0 || digits > 323 {
        return n;
    }
    if digits < -308 {
        return 0f64.copysign(n);
    }
    if digits >= 0 {
        return format!("{n:.*}", digits as usize).parse().unwrap();
    }
    // All digits of the integer part, with a zero to carry into.
    let whole = format!("0{:.0}", n.abs().trunc());
    let cut = whole.len().saturating_sub(digits.unsigned_abs() as usize);
    if cut == 0 {
        return 0f64.copysign(n);
    }
    let (kept, dropped) = whole.split_at(cut);
    let mut kept = kept.as_bytes().to_vec();
    let half = format!("5{}", "0".repeat(dropped.len() - 1));
    let up = match dropped.cmp(&half) {
        Ordering::Equal => n.fract() != 0.0 || (kept[cut - 1] - b'0') % 2 != 0,
        order => order == Ordering::Greater,
    };
    if up {
        for digit in kept.iter_mut().rev() {
            if *digit < b'9' {
                *digit += 1;
                break;
            }
            *digit = b'0';
        }
    }
    let rounded: f64 = format!("{}e{}", String::from_utf8(kept).unwrap(), dropped.len()).parse().unwrap();
    if rounded.is_infinite() {
        return raise(line, "OverflowError: rounded value too large to represent");
    }
    rounded.copysign(n)
}

#[no_mangle]
pub extern "C" fn py_float_to_int(n: f64, line: i64) -> i64 {
    if n.is_nan() {
        return raise(line, "ValueError: cannot convert float NaN to integer");
    }
    if n.is_infinite() {
        return raise(line, "OverflowError: cannot convert float infinity to integer");
    }
    if !(-9223372036854775808.0..9223372036854775808.0).contains(&n) {
        return overflow(line);
    }
    n as i64
}
