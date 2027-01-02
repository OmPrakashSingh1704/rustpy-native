// ---- Exceptions ----

// The runtime is one file, so this continues `rt.rs`.

// An exception keeps its arguments in a tuple, and `str` and `repr` look at them
// when they are called. If the program reads `args` anywhere, the items of all
// these tuples have the kind that compiled code expects, see `args_kind`.
// Otherwise, every item has its own kind.

/// How exceptions of a class differ from others.
#[derive(Clone, Copy, PartialEq)]
enum Special {
    /// Not an exception.
    No,
    /// What `__exit__` gets as the type of an exception.
    Type,
    Plain,
    KeyError,
    OsError,
}

// Attributes of exceptions, see `hidden_fields` in the type analysis.
const ARGS: usize = 0;
const LINE: usize = 1;
const CAUSE: usize = 2;
const CONTEXT: usize = 3;
/// Bytes with the functions that the exception went through, see [`py_trace`].
const TRACE: usize = 4;
/// The list that `add_note` makes.
const NOTES: usize = 5;
/// Whether the context is not shown, because of `raise ... from ...`.
const SUPPRESS: usize = 6;
/// The list of the exceptions in a group, or null for other exceptions.
const GROUP: usize = 7;
// Only an OSError has these.
const ERRNO: usize = 8;
const STRERROR: usize = 9;
const FILENAME: usize = 10;
const FILENAME2: usize = 11;
const WINERROR: usize = 12;
/// The attributes of what `__exit__` gets as the type of an exception.
const TYPE_NAME: usize = 0;
const TYPE_TEXT: usize = 1;

/// A text that stands for a value which looks like that. It only occurs among the
/// arguments of a KeyError, if the program does not read them.
const KIND_SHOWN: i64 = 25;

/// Where arguments come from that the runtime makes. For each of them, the
/// program can say which kinds of values fit the type that it gives `args`.
#[derive(Clone, Copy)]
enum Origin {
    /// A key that is missing.
    Key,
    /// What a generator returned.
    Result,
    /// The numbers and texts of an OSError.
    System,
}

/// One bit for every kind that fits, or `None` if nothing reads such arguments.
static FITTING: Single<[Option<i64>; 3]> = Single(std::cell::UnsafeCell::new([None; 3]));

#[no_mangle]
pub unsafe extern "C" fn py_exception_kinds(origin: i64, kinds: i64) {
    (*FITTING.0.get())[origin as usize] = Some(kinds);
}

/// The kinds that items of tuples in arguments must have, by the number of items.
/// If there is no number, all items of any tuple have the same kind.
static SHAPES: Single<Vec<(Option<usize>, &'static [u8])>> = Single(std::cell::UnsafeCell::new(Vec::new()));

/// `kinds` is a literal, with one character for each item. `len` can be -1.
#[no_mangle]
pub unsafe extern "C" fn py_exception_tuple(len: i64, kinds: *const PyStr) {
    let kinds = std::slice::from_raw_parts(bytes(kinds), text(kinds).len());
    (*SHAPES.0.get()).push((usize::try_from(len).ok(), kinds));
}

/// A new tuple with the same values, which looks as compiled code expects.
unsafe fn shaped_tuple(tuple: *const PyTuple) -> u64 {
    let len = tuple_items(tuple).len();
    let shapes = &*SHAPES.0.get();
    let shape = shapes.iter().find(|(known, _)| known.map_or(true, |known| known == len));
    let kinds = match shape.expect("the compiler knows all of them") {
        (Some(_), kinds) => kinds.as_ptr(),
        (None, kinds) => same_kinds(kinds[0] as i64, len),
    };
    let result = new_tuple(kinds, len as i64);
    for (i, item) in tuple_items(tuple).iter().enumerate() {
        let from = tuple_kind(tuple, i);
        retain_values(from, [item]);
        (result.add(1) as *mut u64).add(i).write(convert(from, *item, *kinds.add(i) as i64, 0));
    }
    result as u64
}

/// A type that arguments must have, down to the items of tuples and frozensets.
struct Shape {
    kind: i64,
    /// Without a length, all items have the first shape.
    tuples: Vec<(Option<usize>, &'static [u8], Vec<Shape>)>,
    frozenset: Option<Box<Shape>>,
}

/// `None` if the kinds say enough.
static SHAPE: Single<Option<Shape>> = Single(std::cell::UnsafeCell::new(None));

/// `shape` is what `shape` in `src/ir/unwind.rs` writes.
#[no_mangle]
pub unsafe extern "C" fn py_exception_shape(shape: *const PyStr) {
    *SHAPE.0.get() = Some(Shape::read(&mut text(shape).chars().map(|c| c as usize)));
}

impl Shape {
    fn read(from: &mut impl Iterator<Item = usize>) -> Shape {
        let mut next = || from.next().expect("the compiler wrote all of it");
        let (kind, count) = (next() as i64, next());
        let mut shape = Shape { kind, tuples: Vec::new(), frozenset: None };
        for _ in 0..count {
            match from.next().expect("the compiler wrote all of it") {
                0 => shape.frozenset = Some(Box::new(Shape::read(from))),
                len => {
                    let items: Vec<Shape> = (0..if len == 1 { 1 } else { len - 2 }).map(|_| Shape::read(from)).collect();
                    let kinds: Vec<u8> = items.iter().map(|item| item.kind as u8).collect();
                    shape.tuples.push((len.checked_sub(2), kinds.leak(), items));
                }
            }
        }
        shape
    }

    fn is_simple(&self) -> bool {
        self.tuples.is_empty() && self.frozenset.is_none()
    }

    /// The same value as this type. Does not take ownership of it.
    unsafe fn give(&self, kind: i64, value: u64) -> u64 {
        let (actual, inside) = resolve(kind, value);
        let new = match actual {
            KIND_TUPLE => self.tuple(inside as *const PyTuple) as u64,
            KIND_FROZENSET => self.set(inside as *const PySet) as u64,
            _ => {
                retain_values(kind, [&value]);
                return convert(kind, value, self.kind, 0);
            }
        };
        convert(actual, new, self.kind, 0)
    }

    unsafe fn tuple(&self, tuple: *const PyTuple) -> *mut PyTuple {
        let items = tuple_items(tuple);
        let known = self.tuples.iter().find(|(len, ..)| len.is_none_or(|len| len == items.len()));
        let (len, kinds, shapes) = known.expect("the compiler knows all of them");
        let kinds = if len.is_some() { kinds.as_ptr() } else { same_kinds(kinds[0] as i64, items.len()) };
        let result = new_tuple(kinds, items.len() as i64);
        for (i, item) in items.iter().enumerate() {
            let shape = &shapes[if len.is_some() { i } else { 0 }];
            (result.add(1) as *mut u64).add(i).write(shape.give(tuple_kind(tuple, i), *item));
        }
        result
    }

    /// The items stay in their places, so nothing has to be compared.
    unsafe fn set(&self, other: *const PySet) -> *mut PySet {
        let item = self.frozenset.as_ref().expect("the compiler knows all of them");
        let old = set(other);
        if old.kind & 255 == item.kind && item.is_simple() {
            retain_values(KIND_FROZENSET, [&(other as u64)]);
            return other as *mut PySet;
        }
        let result = new_set(item.kind);
        let new = set_mut(result);
        (new.len, new.fill) = (old.len, old.fill);
        new.table = old.table.clone();
        for place in new.table.iter_mut().filter(|place| !matches!(place.hash, FREE | REMOVED)) {
            place.key = item.give(old.kind, place.key);
        }
        result
    }
}

/// The kind that the arguments of all exceptions have, or 0 for none.
unsafe fn args_kind() -> i64 {
    class_data(find_class("BaseException")).fields[ARGS] >> 8
}

/// Whether a class is one of those that the compiler adds to programs.
unsafe fn special_name(id: i64, name: &str) -> Special {
    if id == 0 {
        // If the program has the builtin exceptions, this is the first class.
        return if matches!(name, "BaseException" | "@BaseException") { Special::Plain } else { Special::No };
    }
    let classes = &*CLASSES.0.get();
    if classes[0].special == Special::No || classes.iter().any(|class| class.special == Special::Type) {
        return Special::No;
    }
    match name.trim_start_matches('@') {
        "type" => Special::Type,
        "KeyError" => Special::KeyError,
        "OSError" => Special::OsError,
        _ => Special::No,
    }
}

unsafe fn special(object: *const PyObject) -> Special {
    if object.is_null() { Special::No } else { class_data((*object).class).special }
}

/// Finds a builtin class. If the program uses its name for something else, the
/// name of the class starts with `@`.
unsafe fn find_class(name: &str) -> usize {
    let classes = &*CLASSES.0.get();
    // Such as `io.UnsupportedOperation`.
    let name = name.replace('.', "¦");
    classes.iter().position(|class| class.name.trim_start_matches('@') == name).expect("the class exists")
}

unsafe fn exception_args<'a>(exception: *mut PyObject) -> (*const PyTuple, &'a [u64]) {
    let args = *attributes(exception).add(ARGS) as *const PyTuple;
    (args, tuple_items(args))
}

// ---- Making them ----

/// Gives an argument the kind that `args` has. Takes ownership of it.
unsafe fn argument(origin: Origin, kind: i64, value: u64) -> (i64, u64) {
    let Some(fitting) = (*FITTING.0.get())[origin as usize] else { return (kind, value) };
    let (wanted, (actual, inside)) = (args_kind(), resolve(kind, value));
    let shape = (*SHAPE.0.get()).as_ref().filter(|_| matches!(actual, KIND_TUPLE | KIND_FROZENSET));
    let result = if let (Some(shape), true) = (shape, fitting >> actual & 1 != 0) {
        shape.give(actual, inside)
    } else if fitting >> actual & 1 != 0 && actual == KIND_TUPLE {
        convert(actual, shaped_tuple(inside as *const PyTuple), wanted, 0)
    } else if fitting >> actual & 1 != 0 {
        retain_values(actual, [&inside]);
        convert(actual, inside, wanted, 0)
    } else {
        let mut shown = String::new();
        value_repr(actual, inside, &mut shown);
        text_argument(&shown).1
    };
    release_values(kind, [&value]);
    (wanted, result)
}

unsafe fn text_argument(text: &str) -> (i64, u64) {
    let (wanted, value) = (args_kind(), new_str(text) as u64);
    if wanted == KIND_MIXED { (KIND_MIXED, py_mixed_new(KIND_STR, value) as u64) } else { (KIND_STR, value) }
}

unsafe fn one_argument((kind, value): (i64, u64)) -> *mut PyTuple {
    tuple_of(kind, &[value])
}

/// Creates and raises an exception. Takes ownership of the arguments, which can
/// be null for none.
unsafe fn throw(class: usize, args: *mut PyTuple, line: i64) {
    let exception = py_object_new(class as i64);
    set_args(exception, args);
    py_raise(exception, line);
}

/// Reports an error such as `KeyError: 'x'` without unwinding, for functions
/// that compiled code calls directly. The result has no meaning.
#[cold]
fn raise<T>(line: i64, message: &str) -> T {
    unsafe {
        if !*CATCHING.0.get() {
            fatal(&located(real_line(line), message));
        }
        let (name, text) = message.split_once(": ").unwrap_or((message, ""));
        let args = match name {
            _ if text.is_empty() => std::ptr::null_mut(),
            "KeyError" => one_argument(shown_key(text)),
            _ => one_argument(text_argument(text)),
        };
        throw(find_class(name), args, line);
        std::mem::zeroed()
    }
}

/// The key of a KeyError whose message is known when the program is compiled.
unsafe fn shown_key(text: &str) -> (i64, u64) {
    if let Some(inside) = text.strip_prefix('\'').and_then(|text| text.strip_suffix('\'')) {
        return text_argument(inside);
    }
    match text.parse::<i64>() {
        Ok(number) => argument(Origin::Key, KIND_INT, number as u64),
        // Such as a slice.
        Err(_) if (*FITTING.0.get())[Origin::Key as usize].is_none() => (KIND_SHOWN, new_str(text) as u64),
        Err(_) => text_argument(text),
    }
}

/// Fails because of a key that is missing.
unsafe fn key_error(kind: i64, key: u64, line: i64) -> ! {
    if !*CATCHING.0.get() {
        let mut message = "KeyError: ".to_string();
        value_repr(kind, key, &mut message);
        fail(line, &message)
    }
    retain_values(kind, [&key]);
    throw(find_class("KeyError"), one_argument(argument(Origin::Key, kind, key)), line);
    resume_unwind(Raised)
}

fn missing_key(key: &str, line: i64) -> ! {
    unsafe {
        if !*CATCHING.0.get() {
            fail(line, &format!("KeyError: {}", quoted(key)));
        }
        throw(find_class("KeyError"), one_argument(text_argument(key)), line);
    }
    resume_unwind(Raised)
}

/// The same for bytes. Takes ownership of the key.
fn missing_bytes(key: *const PyStr, line: i64) -> ! {
    unsafe {
        if !*CATCHING.0.get() {
            let mut shown = String::new();
            value_repr(KIND_BYTES, key as u64, &mut shown);
            fail(line, &format!("KeyError: {shown}"));
        }
        throw(find_class("KeyError"), one_argument(argument(Origin::Key, KIND_BYTES, key as u64)), line);
    }
    resume_unwind(Raised)
}

/// Raises StopIteration with what a generator returned, unless that is None.
/// Takes ownership of the value.
unsafe fn raise_stop(kind: i64, value: u64, line: i64) {
    if !*CATCHING.0.get() || resolve(kind, value).0 == KIND_NONE {
        release_values(kind, [&value]);
        return raise(line, "StopIteration");
    }
    throw(find_class("StopIteration"), one_argument(argument(Origin::Result, kind, value)), line);
}

/// An error of the system: its number, the number that Windows has for it, what
/// went wrong, and up to two files.
struct SystemError<'a> {
    class: &'a str,
    number: i64,
    windows: Option<i64>,
    reason: &'a str,
    files: &'a [&'a str],
}

impl SystemError<'_> {
    fn raise(&self, line: i64) {
        unsafe {
            if !*CATCHING.0.get() {
                let (kind, number) = self.windows.map_or(("Errno", self.number), |number| ("WinError", number));
                let files: Vec<String> = self.files.iter().map(|name| quoted(name)).collect();
                let files = if files.is_empty() { String::new() } else { format!(": {}", files.join(" -> ")) };
                fatal(&located(real_line(line), &format!("{}: [{kind} {number}] {}{files}", self.class, self.reason)));
            }
            let exception = py_object_new(find_class(self.class) as i64);
            let number = argument(Origin::System, KIND_INT, self.number as u64);
            let reason = text_argument(self.reason);
            // The number can have its own kind while the text does not.
            let kinds: &'static [u8; 2] = match (number.0, reason.0) {
                (KIND_MIXED, _) => &[KIND_MIXED as u8; 2],
                (_, KIND_MIXED) => &[KIND_INT as u8, KIND_MIXED as u8],
                _ => &[KIND_INT as u8, KIND_STR as u8],
            };
            let args = new_tuple(kinds.as_ptr(), 2);
            for (i, (_, value)) in [number, reason].into_iter().enumerate() {
                (args.add(1) as *mut u64).add(i).write(value);
            }
            *attributes(exception).add(ARGS) = args as u64;
            let file = |i: usize| self.files.get(i).map_or(0, |name| new_str(name) as u64);
            let windows = self.windows.map_or(NONE_INT, |number| number as u64);
            set_system(exception, [self.number as u64, new_str(self.reason) as u64, file(0), file(1), windows]);
            py_raise(exception, line);
        }
    }

    fn fail(&self, line: i64) -> ! {
        self.raise(line);
        resume_unwind(Raised)
    }
}

/// Stores what is special about an OSError. Takes ownership of the values.
unsafe fn set_system(exception: *mut PyObject, values: [u64; 5]) {
    let fields = &class_data((*exception).class).fields;
    for (place, value) in (ERRNO..=WINERROR).zip(values) {
        let old = std::mem::replace(&mut *attributes(exception).add(place), value);
        release_values(fields[place], [&old]);
    }
}

/// The subclass of OSError that Python has for an error number.
fn system_class(number: i64) -> &'static str {
    fn system<'a>(windows: &'a [i64], linux: &'a [i64], mac: &'a [i64]) -> &'a [i64] {
        if cfg!(windows) { windows } else if cfg!(target_os = "macos") { mac } else { linux }
    }
    let codes: &[(&str, &[i64])] = &[
        ("PermissionError", &[1, 13]),
        ("FileNotFoundError", &[2]),
        ("ProcessLookupError", &[3]),
        ("InterruptedError", system(&[4, 10004], &[4], &[4])),
        ("ChildProcessError", &[10]),
        ("BlockingIOError", system(&[11, 10035, 10036, 10037], &[11, 114, 115], &[35, 36, 37])),
        ("FileExistsError", &[17]),
        ("NotADirectoryError", &[20]),
        ("IsADirectoryError", &[21]),
        ("BrokenPipeError", system(&[32, 10058], &[32, 108], &[32, 58])),
        ("ConnectionAbortedError", system(&[10053], &[103], &[53])),
        ("ConnectionResetError", system(&[10054], &[104], &[54])),
        ("ConnectionRefusedError", system(&[10061], &[111], &[61])),
        ("TimeoutError", system(&[10060], &[110], &[60])),
    ];
    codes.iter().find(|(_, numbers)| numbers.contains(&number)).map_or("OSError", |(name, _)| name)
}

/// Finds the parts of an OSError in its arguments.
unsafe fn init_system(exception: *mut PyObject) {
    let (args, items) = exception_args(exception);
    let nothing = [NONE_INT, 0, 0, 0, NONE_INT];
    if !(2..=5).contains(&items.len()) {
        return set_system(exception, nothing);
    }
    let items: Vec<(i64, u64)> = items.iter().enumerate().map(|(i, item)| resolve(tuple_kind(args, i), *item)).collect();
    let number = |at: usize| match items.get(at) {
        Some((KIND_INT | KIND_BOOL, number)) => *number,
        None | Some((KIND_NONE, _)) => NONE_INT,
        Some(_) => fail(0, "TypeError: the numbers of an OSError must be integers here"),
    };
    let name = |at: usize| match items.get(at) {
        Some((KIND_STR, value)) => *value,
        None | Some((KIND_NONE, _)) => 0,
        Some(_) => fail(0, "TypeError: the texts and file names of an OSError must be strings here"),
    };
    let values = [number(0), name(1), name(2), name(4), if cfg!(windows) { number(3) } else { NONE_INT }];
    values[1..4].iter().filter(|value| **value != 0).for_each(|value| py_retain(*value as *mut PyStr));
    set_system(exception, values);
    if values[2] != 0 {
        // The file is not one of the arguments.
        let kinds = (*args).kinds;
        let first = &tuple_items(args)[..2];
        (0..2).for_each(|i| retain_values(tuple_kind(args, i), [&first[i]]));
        let short = new_tuple(kinds, 2);
        std::ptr::copy_nonoverlapping(first.as_ptr(), short.add(1) as *mut u64, 2);
        *attributes(exception).add(ARGS) = short as u64;
        py_tuple_release(args as *mut PyTuple);
    }
    if class_data((*exception).class).name.trim_start_matches('@') == "OSError" && values[0] != NONE_INT {
        let class = find_class(system_class(values[0] as i64));
        if class_data(class).fields.len() == class_data((*exception).class).fields.len() {
            (*exception).class = class;
        }
    }
}

/// Stores the arguments of an exception. Takes ownership of them.
unsafe fn set_args(exception: *mut PyObject, args: *mut PyTuple) {
    let args = if args.is_null() { tuple_of(KIND_STR, &[]) } else { args };
    let old = std::mem::replace(&mut *attributes(exception).add(ARGS), args as u64);
    py_tuple_release(old as *mut PyTuple);
    if special(exception) == Special::OsError {
        init_system(exception);
    }
}

#[no_mangle]
pub unsafe extern "C" fn py_exception_init(exception: *mut PyObject, args: *mut PyTuple) {
    guard(|| set_args(exception, args))
}

/// Sets `__cause__`. Takes ownership of the cause, which can be null.
#[no_mangle]
pub unsafe extern "C" fn py_exception_cause(exception: *mut PyObject, cause: *mut PyObject) {
    if exception.is_null() {
        return py_object_release(cause);
    }
    *attributes(exception).add(SUPPRESS) = 1;
    let old = std::mem::replace(&mut *attributes(exception).add(CAUSE), cause as u64);
    py_object_release(old as *mut PyObject);
}

// ---- Handling them ----

/// The exceptions that `except` and `finally` blocks and the like are dealing
/// with, the innermost last. Only programs that need to know them keep them here;
/// the blocks own them.
static HANDLED: Single<Vec<*mut PyObject>> = Single(std::cell::UnsafeCell::new(Vec::new()));
/// The same for blocks in which a generator has stopped for now.
static SUSPENDED: Single<Vec<(*mut PyGenerator, Vec<*mut PyObject>)>> = Single(std::cell::UnsafeCell::new(Vec::new()));

#[no_mangle]
pub unsafe extern "C" fn py_handle(exception: *mut PyObject) {
    (*HANDLED.0.get()).push(exception);
}

#[no_mangle]
pub unsafe extern "C" fn py_handled() {
    (*HANDLED.0.get()).pop();
}

/// `raise` in a function that an `except` block calls.
#[no_mangle]
pub unsafe extern "C" fn py_raise_again(line: i64) {
    match (*HANDLED.0.get()).last() {
        Some(exception) => {
            py_object_retain(*exception);
            py_raise(*exception, line);
        }
        None => raise(line, "RuntimeError: No active exception to reraise"),
    }
}

/// Goes on in the blocks that a generator was in.
#[inline(always)]
unsafe fn enter_blocks(this: *mut PyGenerator) -> usize {
    let depth = (*HANDLED.0.get()).len();
    if !(*SUSPENDED.0.get()).is_empty() {
        restore_blocks(this);
    }
    depth
}

#[inline(never)]
unsafe fn restore_blocks(this: *mut PyGenerator) {
    let suspended = &mut *SUSPENDED.0.get();
    if let Some(at) = suspended.iter().position(|(generator, _)| *generator == this) {
        (*HANDLED.0.get()).extend(suspended.swap_remove(at).1);
    }
}

#[inline(always)]
unsafe fn leave_blocks(this: *mut PyGenerator, depth: usize) {
    if (*HANDLED.0.get()).len() > depth {
        suspend_blocks(this, depth);
    }
}

#[inline(never)]
unsafe fn suspend_blocks(this: *mut PyGenerator, depth: usize) {
    (*SUSPENDED.0.get()).push((this, (*HANDLED.0.get()).split_off(depth)));
}

/// Notes which exception was being handled when another one was raised.
unsafe fn set_context(exception: *mut PyObject) {
    let Some(context) = (*HANDLED.0.get()).last().copied() else { return };
    if context == exception {
        return;
    }
    // As in Python, this must not make a circle.
    let next = |object: *mut PyObject| attributes(object).add(CONTEXT) as *mut *mut PyObject;
    let mut at = context;
    while !(*next(at)).is_null() {
        if *next(at) == exception {
            py_object_release(std::mem::replace(&mut *next(at), std::ptr::null_mut()));
            break;
        }
        at = *next(at);
    }
    py_object_retain(context);
    let old = std::mem::replace(&mut *next(exception), context);
    py_object_release(old);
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
        *place = real_line(line) as u64;
    }
    if !*CATCHING.0.get() {
        let code = report(exception);
        close_files();
        system::exit(code);
    }
    set_context(exception);
    (*PASSED.0.get()).clear();
    py_raised = exception;
}

/// The functions that the pending exception went through since it was raised, the
/// innermost first: the name, which is a literal, and the line.
static PASSED: Single<Vec<(*const PyStr, i64)>> = Single(std::cell::UnsafeCell::new(Vec::new()));
/// The files that functions can be in: the number, the path, and a hash of the text.
static SOURCES: Single<Vec<(i64, &'static str, i64)>> = Single(std::cell::UnsafeCell::new(Vec::new()));

/// Notes that the pending exception comes from a line of a function.
#[no_mangle]
pub unsafe extern "C" fn py_trace(name: *const PyStr, line: i64) {
    (*PASSED.0.get()).push((name, line));
}

#[no_mangle]
pub unsafe extern "C" fn py_trace_file(number: i64, path: *const PyStr, hash: i64) {
    (*SOURCES.0.get()).push((number, text(path), hash));
}

/// Passes on the pending exception, so that there is none any more.
#[no_mangle]
pub unsafe extern "C" fn py_take_raised() -> *mut PyObject {
    let raised = std::mem::replace(&mut *std::ptr::addr_of_mut!(py_raised), std::ptr::null_mut());
    let passed = &mut *PASSED.0.get();
    if !raised.is_null() && !passed.is_empty() {
        let trace = &mut *attributes(raised).add(TRACE);
        let old = *trace as *const PyStr;
        // The outermost function is the first one.
        let mut data = Vec::with_capacity(passed.len() * 16);
        for (name, line) in passed.drain(..).rev() {
            data.extend((name as u64).to_le_bytes());
            data.extend(line.to_le_bytes());
        }
        if !old.is_null() {
            data.extend(raw(old));
        }
        *trace = new_bytes(&data) as u64;
        py_release(old as *mut PyStr);
    }
    raised
}

#[no_mangle]
pub unsafe extern "C" fn py_exception_matches(exception: *const PyObject, class: i64) -> u8 {
    is_subclass((*exception).class, class as usize) as u8
}

// ---- Showing them ----

/// What `str` gives for an exception or type that has no method for it.
unsafe fn exception_text(object: *mut PyObject) -> String {
    if special(object) == Special::Type {
        return text(*attributes(object).add(TYPE_TEXT) as *const PyStr).to_string();
    }
    let field = |place: usize| *attributes(object).add(place);
    if special(object) == Special::OsError && field(STRERROR) != 0 {
        let number = match (field(WINERROR), field(ERRNO)) {
            (NONE_INT, NONE_INT) => None,
            (NONE_INT, number) => Some(format!("Errno {}", number as i64)),
            (number, _) => Some(format!("WinError {}", number as i64)),
        };
        if let Some(number) = number {
            let mut out = format!("[{number}] {}", text(field(STRERROR) as *const PyStr));
            for (before, place) in [(": ", FILENAME), (" -> ", FILENAME2)] {
                if field(place) != 0 {
                    out.push_str(before);
                    str_repr(text(field(place) as *const PyStr), &mut out);
                }
            }
            return out;
        }
    }
    let mut out = String::new();
    let (args, items) = exception_args(object);
    match items {
        [] => {}
        [item] if special(object) != Special::KeyError => value_text(tuple_kind(args, 0), *item, &mut out),
        [item] => value_repr(tuple_kind(args, 0), *item, &mut out),
        _ => tuple_repr(args, &mut out),
    }
    out
}

/// What `repr` gives for the same.
unsafe fn exception_repr(object: *mut PyObject) -> String {
    if special(object) == Special::Type {
        return exception_text(object);
    }
    let mut out = format!("{}(", class_name(object));
    let (args, items) = exception_args(object);
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        value_repr(tuple_kind(args, i), *item, &mut out);
    }
    out.push(')');
    out
}

/// The exit code for a SystemExit, or `None` if its text must be printed.
unsafe fn exit_code(exception: *mut PyObject) -> Option<i32> {
    let (args, items) = exception_args(exception);
    match items {
        [] => Some(0),
        [item] => match resolve(tuple_kind(args, 0), *item) {
            (KIND_NONE, _) => Some(0),
            (KIND_INT | KIND_BOOL, code) => Some(code as i32),
            _ => None,
        },
        _ => None,
    }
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
        return exit_code(exception).unwrap_or_else(|| {
            print_error(format!("{message}\n").as_bytes());
            1
        });
    }
    let traced = *attributes(exception).add(TRACE) != 0;
    if traced {
        let mut parts = Vec::new();
        Shown::default().describe(exception, true, i64::MAX, &mut parts);
        print_error(parts.concat().as_bytes());
        return 1;
    }
    let separator = if message.is_empty() { "" } else { ": " };
    let line = *attributes(exception).add(LINE) as i64;
    print_error(format!("{}\n", located(line, &format!("{}{separator}{message}", qualified_name(exception)))).as_bytes());
    1
}

/// A function in a traceback.
struct Passed {
    name: &'static str,
    path: &'static str,
    line: i64,
    /// The line itself, if the file is still there.
    source: String,
}

/// What a trace says.
unsafe fn read_trace(trace: *const PyStr) -> Vec<Passed> {
    let mut files: Vec<(i64, Vec<String>)> = Vec::new();
    let number = |part: &[u8]| u64::from_le_bytes(part.try_into().expect("8 bytes"));
    let read = |part: &[u8]| {
        let (name, line) = (number(&part[..8]) as *const PyStr, number(&part[8..]) as i64);
        let (file, line) = (line >> LINE_BITS, line & ((1 << LINE_BITS) - 1));
        let (_, path, hash) = (*SOURCES.0.get()).iter().find(|(known, ..)| *known == file).copied().unwrap_or((file, "", 0));
        if !files.iter().any(|(known, _)| *known == file) {
            // Another file can have the same name by now.
            let text = if path.is_empty() { None } else { std::fs::read_to_string(path).ok() };
            let text = text.filter(|text| text_hash(text) == hash).unwrap_or_default();
            files.push((file, text.lines().map(str::to_string).collect()));
        }
        let (_, lines) = files.iter().find(|(known, _)| *known == file).expect("added above");
        let source = lines.get(line as usize - 1).map(|line| line.trim().to_string()).unwrap_or_default();
        Passed { name: text(name), path: if path.is_empty() { "<string>" } else { path }, line, source }
    };
    if trace.is_null() { Vec::new() } else { raw(trace).chunks(16).map(read).collect() }
}

/// Must match the function of the compiler.
fn text_hash(text: &str) -> i64 {
    text.bytes().fold(0xCBF2_9CE4_8422_2325u64, |hash, byte| (hash ^ byte as u64).wrapping_mul(0x100_0000_01B3)) as i64
}

/// Writes functions as tracebacks show them. At most `limit` of them: the first ones,
/// or the last ones if it is negative.
fn show_trace(all: &[Passed], limit: i64, out: &mut Vec<String>) {
    let count = (limit.unsigned_abs() as usize).min(all.len());
    let shown = if limit < 0 { &all[all.len() - count..] } else { &all[..count] };
    let same = |a: &Passed, b: &Passed| (a.name, a.path, a.line) == (b.name, b.path, b.line);
    let mut at = 0;
    while at < shown.len() {
        let one = &shown[at];
        let times = shown[at..].iter().take_while(|other| same(one, other)).count();
        let mut text = format!("  File \"{}\", line {}, in {}\n", one.path, one.line, one.name);
        if !one.source.is_empty() {
            text.push_str(&format!("    {}\n", one.source));
        }
        (0..times.min(3)).for_each(|_| out.push(text.clone()));
        if times > 3 {
            let ending = if times == 4 { "" } else { "s" };
            out.push(format!("  [Previous line repeated {} more time{ending}]\n", times - 3));
        }
        at += times;
    }
}

/// The last lines of a traceback: the class, the message and the notes.
unsafe fn show_error(exception: *mut PyObject, out: &mut Vec<String>) {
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
    let separator = if message.is_empty() { "" } else { ": " };
    out.push(format!("{}{separator}{message}\n", qualified_name(exception)));
    let notes = *attributes(exception).add(NOTES) as *const PyList;
    if !notes.is_null() {
        for note in items(notes) {
            out.extend(text(*note as *const PyStr).split('\n').map(|line| format!("{line}\n")));
        }
    }
}

/// How many groups of exceptions are shown in each other, and how many exceptions of each.
const GROUP_DEPTH: usize = 10;
const GROUP_WIDTH: usize = 15;

/// What a traceback has shown so far.
#[derive(Default)]
struct Shown {
    seen: Vec<*mut PyObject>,
    /// In how many groups this is.
    depth: usize,
    /// Whether the last group still needs a line at its end.
    open: bool,
}

impl Shown {
    /// Adds text with the margin of the group that it is in.
    fn add(&self, parts: Vec<String>, first: char, out: &mut Vec<String>) {
        if self.depth == 0 {
            return out.extend(parts);
        }
        let space = "  ".repeat(self.depth);
        for (i, part) in parts.into_iter().enumerate() {
            let lines = part.split_inclusive('\n').enumerate();
            out.push(lines.map(|(j, line)| format!("{space}{} {line}", if i + j == 0 { first } else { '|' })).collect());
        }
    }

    /// What a traceback for an exception shows, also for those that led to it.
    unsafe fn describe(&mut self, exception: *mut PyObject, chain: bool, limit: i64, out: &mut Vec<String>) {
        let field = |place: usize| *attributes(exception).add(place);
        self.seen.push(exception);
        if chain {
            let (cause, context) = (field(CAUSE) as *mut PyObject, field(CONTEXT) as *mut PyObject);
            let (led, text) = if !cause.is_null() {
                (cause, "\nThe above exception was the direct cause of the following exception:\n\n")
            } else if field(SUPPRESS) == 0 {
                (context, "\nDuring handling of the above exception, another exception occurred:\n\n")
            } else {
                (std::ptr::null_mut(), "")
            };
            if !led.is_null() && !self.seen.contains(&led) {
                self.describe(led, chain, limit, out);
                self.add(vec![text.into()], '|', out);
            }
        }
        let group = field(GROUP) as *const PyList;
        if !group.is_null() && self.depth > GROUP_DEPTH {
            return self.add(vec![format!("... (max_group_depth is {GROUP_DEPTH})\n")], '|', out);
        }
        let outermost = !group.is_null() && self.depth == 0;
        self.depth += outermost as usize;
        if field(TRACE) != 0 {
            let title = if group.is_null() { "Traceback" } else { "Exception Group Traceback" };
            let mut parts = vec![format!("{title} (most recent call last):\n")];
            show_trace(&read_trace(field(TRACE) as *const PyStr), limit, &mut parts);
            self.add(parts, if outermost { '+' } else { '|' }, out);
        }
        let mut parts = Vec::new();
        show_error(exception, &mut parts);
        self.add(parts, '|', out);
        if !group.is_null() {
            self.describe_group(items(group), chain, limit, out);
        }
        self.depth -= outermost as usize;
    }

    unsafe fn describe_group(&mut self, group: &[u64], chain: bool, limit: i64, out: &mut Vec<String>) {
        self.open = false;
        let shown = if group.len() <= GROUP_WIDTH { group.len() } else { GROUP_WIDTH + 1 };
        for i in 0..shown {
            self.open |= i == shown - 1;
            let rest = i >= GROUP_WIDTH;
            let title = if rest { "...".into() } else { (i + 1).to_string() };
            let start = if i == 0 { "+-" } else { "  " };
            out.push(format!("{}{start}+---------------- {title} ----------------\n", "  ".repeat(self.depth)));
            self.depth += 1;
            if rest {
                let count = group.len() - GROUP_WIDTH;
                self.add(vec![format!("and {count} more exception{}\n", if count > 1 { "s" } else { "" })], '|', out);
            } else {
                self.describe(group[i] as *mut PyObject, chain, limit, out);
            }
            if i == shown - 1 && self.open {
                out.push(format!("{}+------------------------------------\n", "  ".repeat(self.depth)));
                self.open = false;
            }
            self.depth -= 1;
        }
    }
}

// ---- For library modules ----

/// The exception that is being handled, or null.
#[no_mangle]
pub unsafe extern "C" fn py_error_current(_line: i64) -> *mut PyObject {
    let Some(exception) = (*HANDLED.0.get()).last().copied() else { return std::ptr::null_mut() };
    py_object_retain(exception);
    exception
}

/// The parts of a traceback with its exception.
#[no_mangle]
pub unsafe extern "C" fn py_error_lines(exception: *mut PyObject, chain: u8, limit: i64, _line: i64) -> *mut PyList {
    let mut out = Vec::new();
    Shown::default().describe(exception, chain != 0, limit, &mut out);
    str_list(out.iter().map(String::as_str))
}

/// Only the class, the message and the notes.
#[no_mangle]
pub unsafe extern "C" fn py_error_text(exception: *mut PyObject, _line: i64) -> *mut PyList {
    let mut out = Vec::new();
    show_error(exception, &mut out);
    str_list(out.iter().map(String::as_str))
}

#[no_mangle]
pub unsafe extern "C" fn py_error_trace(exception: *mut PyObject, _line: i64) -> *const PyStr {
    new_bytes(match *attributes(exception).add(TRACE) as *const PyStr {
        trace if trace.is_null() => &[],
        trace => raw(trace),
    })
}

#[no_mangle]
pub unsafe extern "C" fn py_error_set_trace(exception: *mut PyObject, trace: *const PyStr, _line: i64) {
    let new = if raw(trace).is_empty() { std::ptr::null() } else { new_bytes(raw(trace)) };
    py_release(std::mem::replace(&mut *attributes(exception).add(TRACE), new as u64) as *mut PyStr);
}

/// The name, the path, the line and its text for every function in a trace.
#[no_mangle]
pub unsafe extern "C" fn py_trace_parts(trace: *const PyStr, _line: i64) -> *mut PyList {
    let parts = read_trace(trace).into_iter().flat_map(|one| [one.name.to_string(), one.path.to_string(), one.line.to_string(), one.source]);
    let parts: Vec<String> = parts.collect();
    str_list(parts.iter().map(String::as_str))
}

/// The line of the program that called the library, without its file.
#[no_mangle]
pub unsafe extern "C" fn py_call_line(_line: i64) -> i64 {
    *LIBRARY_CALL.0.get() & ((1 << LINE_BITS) - 1)
}

/// The path of the file with that line.
#[no_mangle]
pub unsafe extern "C" fn py_call_path(_line: i64) -> *const PyStr {
    let file = *LIBRARY_CALL.0.get() >> LINE_BITS;
    new_str((*SOURCES.0.get()).iter().find(|(known, ..)| *known == file).map_or("", |(_, path, _)| path))
}

/// The name of its module.
#[no_mangle]
pub unsafe extern "C" fn py_call_module(_line: i64) -> *const PyStr {
    if *LIBRARY_CALL.0.get() >> LINE_BITS == 0 {
        return new_str("__main__");
    }
    let path = py_call_path(0);
    let name = text(path).rsplit(['/', '\\']).next().unwrap_or_default().trim_end_matches(".py").to_string();
    py_release(path as *mut PyStr);
    new_str(&name)
}

/// A line of a file without the space around it, or nothing. For files of the program,
/// it has to be the same file as before.
#[no_mangle]
pub unsafe extern "C" fn py_source_line(path: *const PyStr, number: i64, _line: i64) -> *const PyStr {
    let hash = (*SOURCES.0.get()).iter().find(|(_, known, _)| *known == text(path)).map(|(.., hash)| *hash);
    let found = if number > 0 { std::fs::read_to_string(text(path)).ok() } else { None };
    let found = found.filter(|all| hash.is_none_or(|hash| text_hash(all) == hash));
    new_str(found.as_deref().and_then(|all| all.lines().nth(number as usize - 1)).unwrap_or_default().trim())
}

/// The functions of the program: a line for each with its first and last line, and its
/// name.
static PLACES: Single<&'static str> = Single(std::cell::UnsafeCell::new(""));

#[no_mangle]
pub unsafe extern "C" fn py_places(places: *const PyStr) {
    *PLACES.0.get() = text(places);
}

/// The name of the function with the line that called the library.
#[no_mangle]
pub unsafe extern "C" fn py_call_function(_line: i64) -> *const PyStr {
    let line = *LIBRARY_CALL.0.get();
    let parts = (*PLACES.0.get()).lines().filter_map(|place| {
        let mut parts = place.splitn(3, ' ');
        let mut number = || parts.next()?.parse::<i64>().ok();
        let (first, last) = (number()?, number()?);
        Some((first, last, parts.next()?))
    });
    // The innermost one starts last.
    let found = parts.filter(|(first, last, _)| (*first..=*last).contains(&line)).max_by_key(|(first, ..)| *first);
    new_str(found.map_or("<module>", |(.., name)| name))
}
