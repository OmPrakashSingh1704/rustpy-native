// ---- Modules for CPython ----

// With `natrix build --module`, the program becomes an extension module. It finds
// the functions of CPython when it is loaded, so that it needs nothing of it to be
// built, and only uses those of the stable ABI, so that it works with many versions.
//
// The compiled code sees Python's objects as numbers, their addresses. See
// `src/python.rs` in the compiler for the other side.

pub mod python {
    use super::*;
    use std::ffi::{c_char, c_int, c_long, c_longlong, c_void, CStr, CString};

    type Object = *mut c_void;

    extern "C" {
        /// Calls the function with a number. 0 does nothing. Takes the address of
        /// the arguments and gives a new reference to the result.
        fn py_call(number: i64, arguments: i64) -> i64;
        /// Defined by the code generator, see `py_main`.
        static mut stack_limit: usize;
    }

    pub struct Parameter {
        pub name: &'static str,
        /// Whether it can be given by position, and by name.
        pub by_position: bool,
        pub by_name: bool,
        pub is_required: bool,
    }

    pub struct Function {
        pub name: &'static str,
        pub parameters: &'static [Parameter],
        /// The signature and the docstring.
        pub text: &'static CStr,
        pub call: unsafe extern "C" fn(Object, *const Object, isize, Object) -> Object,
    }

    macro_rules! api {
        ($($name:ident($($param:ty),*) $(-> $ret:ty)?;)*) => {
            #[allow(non_snake_case)]
            struct Api {
                $($name: unsafe extern "C" fn($($param),*) $(-> $ret)?,)*
                none: Object,
                bool_type: Object,
                float_type: Object,
                set_type: Object,
                frozenset_type: Object,
            }

            impl Api {
                /// The name of what is missing if this is not a suitable CPython.
                unsafe fn find() -> Result<Api, &'static str> {
                    Ok(Api {
                        $($name: {
                            let function = symbol(concat!(stringify!($name), "\0"))?;
                            std::mem::transmute::<Object, unsafe extern "C" fn($($param),*) $(-> $ret)?>(function)
                        },)*
                        none: symbol("_Py_NoneStruct\0")?,
                        bool_type: symbol("PyBool_Type\0")?,
                        float_type: symbol("PyFloat_Type\0")?,
                        set_type: symbol("PySet_Type\0")?,
                        frozenset_type: symbol("PyFrozenSet_Type\0")?,
                    })
                }
            }
        };
    }

    api! {
        Py_IncRef(Object);
        Py_DecRef(Object);
        Py_GetVersion() -> *const c_char;
        Py_AtExit(extern "C" fn()) -> c_int;
        PyType_GetFlags(Object) -> std::ffi::c_ulong;
        PyType_IsSubtype(Object, Object) -> c_int;
        PyObject_GetAttrString(Object, *const c_char) -> Object;
        PyObject_SetAttrString(Object, *const c_char, Object) -> c_int;
        PyObject_CallObject(Object, Object) -> Object;
        PyObject_Str(Object) -> Object;
        PyImport_ImportModule(*const c_char) -> Object;
        PySys_GetObject(*const c_char) -> Object;
        PyModule_Create2(*mut ModuleDefinition, c_int) -> Object;
        PyErr_SetString(Object, *const c_char);
        PyErr_SetObject(Object, Object);
        PyErr_Clear();
        PyErr_Occurred() -> Object;
        PyErr_Fetch(*mut Object, *mut Object, *mut Object);
        PyErr_NewException(*const c_char, Object, Object) -> Object;
        PyBool_FromLong(c_long) -> Object;
        PyLong_FromLongLong(c_longlong) -> Object;
        PyLong_AsLongLongAndOverflow(Object, *mut c_int) -> c_longlong;
        PyLong_FromString(*const c_char, *mut *mut c_char, c_int) -> Object;
        PyNumber_Index(Object) -> Object;
        PyNumber_ToBase(Object, c_int) -> Object;
        PyFloat_FromDouble(f64) -> Object;
        PyFloat_AsDouble(Object) -> f64;
        PyUnicode_FromStringAndSize(*const c_char, isize) -> Object;
        PyUnicode_AsUTF8AndSize(Object, *mut isize) -> *const c_char;
        PyBytes_FromStringAndSize(*const c_char, isize) -> Object;
        PyBytes_AsStringAndSize(Object, *mut *mut c_char, *mut isize) -> c_int;
        PyList_New(isize) -> Object;
        PyList_Size(Object) -> isize;
        PyList_GetItem(Object, isize) -> Object;
        PyList_SetItem(Object, isize, Object) -> c_int;
        PyTuple_New(isize) -> Object;
        PyTuple_Size(Object) -> isize;
        PyTuple_GetItem(Object, isize) -> Object;
        PyTuple_SetItem(Object, isize, Object) -> c_int;
        PySequence_List(Object) -> Object;
        PyDict_New() -> Object;
        PyDict_Items(Object) -> Object;
        PyDict_SetItem(Object, Object, Object) -> c_int;
        PySet_New(Object) -> Object;
        PySet_Add(Object, Object) -> c_int;
        PyFrozenSet_New(Object) -> Object;
    }

    /// Finds a function or variable of the running CPython. `name` ends with a zero.
    #[cfg(windows)]
    unsafe fn symbol(name: &'static str) -> Result<Object, &'static str> {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentProcess() -> Object;
            fn K32EnumProcessModules(process: Object, modules: *mut Object, size: u32, needed: *mut u32) -> i32;
            fn GetProcAddress(library: Object, name: *const c_char) -> Object;
        }
        static LIBRARY: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        let library = *LIBRARY.get_or_init(|| {
            let mut modules = vec![std::ptr::null_mut(); 4096];
            let mut needed = 0;
            let size = std::mem::size_of_val(&modules[..]) as u32;
            if K32EnumProcessModules(GetCurrentProcess(), modules.as_mut_ptr(), size, &mut needed) == 0 {
                return 0;
            }
            modules.truncate(needed as usize / size_of::<Object>());
            // Not `python3.dll`, which only passes on calls and lacks some names.
            let has = |module: &Object| !GetProcAddress(*module, c"_PyRuntime".as_ptr()).is_null();
            modules.into_iter().find(has).map_or(0, |module| module as usize)
        });
        let found = if library == 0 { std::ptr::null_mut() } else { GetProcAddress(library as Object, name.as_ptr().cast()) };
        if found.is_null() { Err(name.trim_end_matches('\0')) } else { Ok(found) }
    }

    #[cfg(not(windows))]
    unsafe fn symbol(name: &'static str) -> Result<Object, &'static str> {
        extern "C" {
            fn dlsym(library: Object, name: *const c_char) -> Object;
        }
        // RTLD_DEFAULT
        let everywhere = if cfg!(target_os = "macos") { -2isize as Object } else { std::ptr::null_mut() };
        let found = dlsym(everywhere, name.as_ptr().cast());
        if found.is_null() { Err(name.trim_end_matches('\0')) } else { Ok(found) }
    }

    static API: Single<Option<Api>> = Single(std::cell::UnsafeCell::new(None));

    /// Only the thread that holds the interpreter's lock gets here.
    fn api() -> &'static Api {
        unsafe { &*API.0.get() }.as_ref().expect("the module is loaded")
    }

    /// References that are given up at the end of the call.
    static KEPT: Single<Vec<Object>> = Single(std::cell::UnsafeCell::new(Vec::new()));

    fn kept() -> &'static mut Vec<Object> {
        unsafe { &mut *KEPT.0.get() }
    }

    fn keep(object: Object) -> Object {
        kept().push(object);
        object
    }

    // ---- Loading ----

    #[repr(C)]
    struct ModuleDefinition {
        // The object header, and what CPython fills in.
        references: isize,
        ty: Object,
        init: Object,
        index: isize,
        copy: Object,
        name: *const c_char,
        text: *const c_char,
        size: isize,
        methods: *mut Method,
        rest: [Object; 4],
    }

    #[repr(C)]
    struct Method {
        name: *const c_char,
        call: *const c_void,
        flags: c_int,
        text: *const c_char,
    }

    /// `METH_FASTCALL | METH_KEYWORDS`
    const FAST_WITH_NAMES: c_int = 0x80 | 0x02;

    /// Runs the code at the top level of the file, and makes the module.
    pub unsafe fn load(name: &'static str, functions: &'static [Function]) -> Object {
        if (*API.0.get()).is_none() {
            match Api::find() {
                Ok(found) => *API.0.get() = Some(found),
                Err(missing) => {
                    if let Ok(set) = symbol("PyErr_SetString\0") {
                        let set: unsafe extern "C" fn(Object, *const c_char) = std::mem::transmute(set);
                        let error = symbol("PyExc_ImportError\0").map_or(std::ptr::null_mut(), |error| *(error as *mut Object));
                        set(error, text_for_c(&format!("this version of Python is not supported: {missing} is missing")).as_ptr());
                    }
                    return std::ptr::null_mut();
                }
            }
        }
        let version = CStr::from_ptr((api().Py_GetVersion)()).to_string_lossy();
        if version.contains("free-threading") {
            set_error("ImportError", "modules compiled by natrix need a Python with the global interpreter lock");
            return std::ptr::null_mut();
        }
        static LOADED: Single<bool> = Single(std::cell::UnsafeCell::new(false));
        if std::mem::replace(&mut *LOADED.0.get(), true) {
            set_error("ImportError", &format!("the module '{name}' can only be loaded once per process"));
            return std::ptr::null_mut();
        }
        *CATCHING.0.get() = true;
        py_main(lowest_stack());
        if !finish() {
            return std::ptr::null_mut();
        }
        (api().Py_AtExit)(at_exit);

        let leak = |text: &str| text_for_c(text).into_raw() as *const c_char;
        let mut methods: Vec<Method> = functions
            .iter()
            .map(|function| Method { name: leak(function.name), call: function.call as *const c_void, flags: FAST_WITH_NAMES, text: function.text.as_ptr() })
            .collect();
        methods.push(Method { name: std::ptr::null(), call: std::ptr::null(), flags: 0, text: std::ptr::null() });
        let none = std::ptr::null_mut();
        let definition = Box::leak(Box::new(ModuleDefinition {
            references: 1,
            ty: none,
            init: none,
            index: 0,
            copy: none,
            name: leak(name),
            text: std::ptr::null(),
            size: -1,
            methods: Box::leak(methods.into_boxed_slice()).as_mut_ptr(),
            rest: [none; 4],
        }));
        // The version of the stable ABI is always 3.
        let module = (api().PyModule_Create2)(definition, 3);
        if module.is_null() {
            return module;
        }
        // Python code can catch the exceptions that the module defines.
        for id in 0..(*CLASSES.0.get()).len() {
            let Some((of, class)) = class_data(id).name.split_once(MODULE_MARK) else { continue };
            if of == name && !class.contains('.') && is_exception(id) {
                let class = text_for_c(class);
                (api().PyObject_SetAttrString)(module, class.as_ptr(), python_class(id));
            }
        }
        module
    }

    extern "C" fn at_exit() {
        close_files();
    }

    fn text_for_c(text: &str) -> CString {
        CString::new(text.replace('\0', "")).expect("there are no zeros")
    }

    /// Compiled code stops with a RecursionError when the stack gets this low. Each
    /// thread of Python has its own.
    fn lowest_stack() -> usize {
        thread_local! {
            static LOWEST: usize = {
                let (low, high) = unsafe { stack_bounds() };
                // Some is for the functions of the runtime.
                low + ((high - low) / 4).clamp(128 << 10, STACK_RESERVE)
            };
        }
        LOWEST.with(|lowest| *lowest)
    }

    #[cfg(windows)]
    unsafe fn stack_bounds() -> (usize, usize) {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentThreadStackLimits(low: *mut usize, high: *mut usize);
        }
        let (mut low, mut high) = (0, 0);
        GetCurrentThreadStackLimits(&mut low, &mut high);
        (low, high)
    }

    #[cfg(target_os = "macos")]
    unsafe fn stack_bounds() -> (usize, usize) {
        extern "C" {
            fn pthread_self() -> Object;
            fn pthread_get_stackaddr_np(thread: Object) -> usize;
            fn pthread_get_stacksize_np(thread: Object) -> usize;
        }
        let (high, size) = (pthread_get_stackaddr_np(pthread_self()), pthread_get_stacksize_np(pthread_self()));
        (high - size, high)
    }

    #[cfg(target_os = "linux")]
    unsafe fn stack_bounds() -> (usize, usize) {
        extern "C" {
            fn pthread_self() -> Object;
            fn pthread_getattr_np(thread: Object, attributes: *mut u64) -> c_int;
            fn pthread_attr_getstack(attributes: *const u64, low: *mut usize, size: *mut usize) -> c_int;
            fn pthread_attr_destroy(attributes: *mut u64) -> c_int;
        }
        // More than `pthread_attr_t` needs anywhere.
        let mut attributes = [0u64; 16];
        let (mut low, mut size) = (0, 0);
        if pthread_getattr_np(pthread_self(), attributes.as_mut_ptr()) == 0 {
            pthread_attr_getstack(attributes.as_ptr(), &mut low, &mut size);
            pthread_attr_destroy(attributes.as_mut_ptr());
            return (low, low + size);
        }
        guessed_bounds()
    }

    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    unsafe fn stack_bounds() -> (usize, usize) {
        guessed_bounds()
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn guessed_bounds() -> (usize, usize) {
        let marker = 0u8;
        let here = &marker as *const u8 as usize;
        (here - (512 << 10), here)
    }

    // ---- Output ----

    /// Writes to `sys.stdout`, which can be replaced.
    pub fn print(text: &[u8]) {
        if text.is_empty() {
            return;
        }
        unsafe {
            let file = (api().PySys_GetObject)(c"stdout".as_ptr());
            if file.is_null() || file == api().none {
                return;
            }
            // There can be an exception on its way already.
            let mut pending = [std::ptr::null_mut(); 3];
            let [ty, value, trace] = &mut pending;
            (api().PyErr_Fetch)(ty, value, trace);
            let write = (api().PyObject_GetAttrString)(file, c"write".as_ptr());
            if !write.is_null() {
                let argument = (api().PyUnicode_FromStringAndSize)(text.as_ptr().cast(), text.len() as isize);
                if !argument.is_null() {
                    let result = call(write, vec![argument]);
                    if !result.is_null() {
                        (api().Py_DecRef)(result);
                    }
                }
                (api().Py_DecRef)(write);
            }
            // Such as a closed pipe.
            (api().PyErr_Clear)();
            if !pending[0].is_null() {
                (api().PyErr_SetObject)(pending[0], if pending[1].is_null() { api().none } else { pending[1] });
            }
            for object in pending.into_iter().filter(|object| !object.is_null()) {
                (api().Py_DecRef)(object);
            }
        }
    }

    // ---- Calls ----

    /// Calls the function with a number, counted from 1.
    pub unsafe fn run(number: usize, function: &'static Function, given: *const Object, count: isize, names: Object) -> Object {
        let mut slots = [0i64; 16];
        let mut many = Vec::new();
        let slots = match slots.get_mut(..function.parameters.len()) {
            Some(slots) => slots,
            None => {
                many.resize(function.parameters.len(), 0);
                &mut many[..]
            }
        };
        if let Err(message) = place_arguments(function, given, count, names, slots) {
            set_error("TypeError", &format!("{}() {message}", function.name));
            return std::ptr::null_mut();
        }
        // Converting arguments can run Python code, which can call this again.
        let before = kept().len();
        let limit_before = std::mem::replace(&mut *std::ptr::addr_of_mut!(stack_limit), lowest_stack());
        let result = py_call(number as i64, slots.as_ptr() as i64) as Object;
        let is_fine = finish();
        stack_limit = limit_before;
        for object in kept().drain(before..).collect::<Vec<_>>() {
            (api().Py_DecRef)(object);
        }
        if is_fine { result } else { std::ptr::null_mut() }
    }

    /// Finds the argument for each parameter. 0 stands for none.
    unsafe fn place_arguments(function: &Function, given: *const Object, count: isize, names: Object, slots: &mut [i64]) -> Result<(), String> {
        let parameters = function.parameters;
        let positions = parameters.iter().filter(|parameter| parameter.by_position).count();
        let count = count as usize;
        if count > positions {
            let plural = |count: usize| if count == 1 { "" } else { "s" };
            let were = if count == 1 { "was" } else { "were" };
            return Err(format!("takes {positions} positional argument{} but {count} {were} given", plural(positions)));
        }
        for (i, slot) in slots.iter_mut().enumerate().take(count) {
            *slot = *given.add(i) as i64;
        }
        let named = if names.is_null() { 0 } else { (api().PyTuple_Size)(names) };
        for i in 0..named {
            let name = python_text((api().PyTuple_GetItem)(names, i)).unwrap_or_default();
            let Some(at) = parameters.iter().position(|parameter| parameter.by_name && parameter.name == name) else {
                return Err(format!("got an unexpected keyword argument '{name}'"));
            };
            if slots[at] != 0 {
                return Err(format!("got multiple values for argument '{name}'"));
            }
            slots[at] = *given.add(count + i as usize) as i64;
        }
        let missing = |by_position: bool| -> Vec<String> {
            let is_missing = |(parameter, slot): &(&Parameter, &i64)| **slot == 0 && parameter.is_required && parameter.by_position == by_position;
            parameters.iter().zip(&*slots).filter(is_missing).map(|(parameter, _)| format!("'{}'", parameter.name)).collect()
        };
        for (kind, missing) in [("positional", missing(true)), ("keyword-only", missing(false))] {
            let list = match &missing[..] {
                [] => continue,
                [one] => one.clone(),
                [one, two] => format!("{one} and {two}"),
                [others @ .., last] => format!("{}, and {last}", others.join(", ")),
            };
            let plural = if missing.len() == 1 { "" } else { "s" };
            return Err(format!("missing {} required {kind} argument{plural}: {list}", missing.len()));
        }
        Ok(())
    }

    /// Ends a call. Passes on an exception to Python, and then gives false.
    unsafe fn finish() -> bool {
        release_postponed();
        flush();
        let raised = py_take_raised();
        if raised.is_null() {
            return true;
        }
        pass_on(raised);
        py_object_release(raised);
        false
    }

    // ---- Exceptions ----

    unsafe fn is_exception(id: usize) -> bool {
        let base = |id: usize| matches!(class_data(id).name.as_str(), "BaseException" | "@BaseException");
        base(id) || class_data(id).bases.iter().any(|class| base(*class))
    }

    /// A class of the module `builtins`, if there is one with this name.
    unsafe fn builtin(name: &str) -> Option<Object> {
        let builtins = (api().PyImport_ImportModule)(c"builtins".as_ptr());
        let found = (api().PyObject_GetAttrString)(builtins, text_for_c(name).as_ptr());
        (api().Py_DecRef)(builtins);
        if found.is_null() {
            (api().PyErr_Clear)();
            return None;
        }
        Some(found)
    }

    /// The class in Python for an exception class, which lives forever.
    unsafe fn python_class(id: usize) -> Object {
        static FOUND: Single<Vec<(usize, Object)>> = Single(std::cell::UnsafeCell::new(Vec::new()));
        if let Some((_, class)) = (*FOUND.0.get()).iter().find(|(known, _)| *known == id) {
            return *class;
        }
        let data = class_data(id);
        let name = data.name.trim_start_matches('@');
        let class = match name.split_once(MODULE_MARK) {
            None => builtin(name),
            Some((module, class)) => {
                // The closest one, which has the most base classes itself.
                let base = data.bases.iter().filter(|base| is_exception(**base)).max_by_key(|base| class_data(**base).bases.len());
                let base = base.map_or(std::ptr::null_mut(), |base| python_class(*base));
                let class = class.rsplit('.').next().unwrap_or(class);
                let made = (api().PyErr_NewException)(text_for_c(&format!("{module}.{class}")).as_ptr(), base, std::ptr::null_mut());
                (!made.is_null()).then_some(made)
            }
        };
        let class = class.or_else(|| builtin("RuntimeError")).expect("it is always there");
        (*FOUND.0.get()).push((id, class));
        class
    }

    fn set_error(class: &str, message: &str) {
        unsafe {
            let class = builtin(class).expect("it is always there");
            (api().PyErr_SetString)(class, text_for_c(message).as_ptr());
            (api().Py_DecRef)(class);
        }
    }

    /// Calls an object. Takes over the references to the arguments.
    unsafe fn call(function: Object, arguments: Vec<Object>) -> Object {
        let tuple = (api().PyTuple_New)(arguments.len() as isize);
        for (i, argument) in arguments.into_iter().enumerate() {
            (api().PyTuple_SetItem)(tuple, i as isize, argument);
        }
        let result = (api().PyObject_CallObject)(function, tuple);
        (api().Py_DecRef)(tuple);
        result
    }

    /// An argument of an exception as an object of Python. What has no simple
    /// counterpart becomes a text.
    unsafe fn simple(kind: i64, value: u64) -> Object {
        match resolve(kind, value) {
            (KIND_NONE, _) => new_none(),
            (KIND_INT, value) => (api().PyLong_FromLongLong)(value as i64),
            (KIND_BIG, value) => new_int(value),
            (KIND_BOOL, value) => (api().PyBool_FromLong)(value as c_long),
            (KIND_FLOAT, value) => (api().PyFloat_FromDouble)(f64::from_bits(value)),
            (KIND_STR | KIND_SHOWN, value) => new_text(text(value as *const PyStr)),
            _ => {
                let mut out = String::new();
                value_text(kind, value, &mut out);
                new_text(&out)
            }
        }
    }

    unsafe fn pass_on(exception: *mut PyObject) {
        let id = (*exception).class;
        let shown = catch(|| {
            let shown = object_to_str(exception);
            let message = text(shown).to_string();
            py_release(shown as *mut PyStr);
            message
        });
        let shown = shown.unwrap_or_else(|_| {
            py_object_release(py_take_raised());
            "<exception str() failed>".to_string()
        });
        let class = python_class(id);
        let field = |place: usize| *attributes(exception).add(place);
        let arguments = if special(exception) == Special::OsError && field(STRERROR) != 0 && field(ERRNO) != NONE_INT {
            let mut arguments = vec![(api().PyLong_FromLongLong)(field(ERRNO) as i64), new_text(text(field(STRERROR) as *const PyStr))];
            if field(FILENAME) != 0 {
                arguments.push(new_text(text(field(FILENAME) as *const PyStr)));
            }
            arguments
        } else {
            let (args, items) = exception_args(exception);
            items.iter().enumerate().map(|(i, item)| simple(tuple_kind(args, i), *item)).collect()
        };
        let mut object = call(class, arguments);
        if object.is_null() {
            // Its constructor wants something else, like that of UnicodeDecodeError.
            (api().PyErr_Clear)();
            let close = ["ValueError", "OSError", "ArithmeticError", "LookupError"];
            let is_a = |name: &&str| class_data(id).bases.iter().any(|base| class_data(*base).name.trim_start_matches('@') == *name);
            let class = builtin(close.iter().find(|name| is_a(name)).copied().unwrap_or("RuntimeError")).expect("it is always there");
            object = call(class, vec![new_text(&format!("{}: {shown}", qualified_name(exception)))]);
            (api().Py_DecRef)(class);
            if object.is_null() {
                return;
            }
        }
        // Tracebacks do not show the code in the module, but notes, since Python 3.11.
        let line = field(LINE) as i64;
        if line >> LINE_BITS > 0 && line >> LINE_BITS < LIBRARY_FILES {
            let add = (api().PyObject_GetAttrString)(object, c"add_note".as_ptr());
            if !add.is_null() {
                let place = located(line, "");
                let result = call(add, vec![new_text(&format!("in {}", place.trim_end_matches([':', ' '])))]);
                if !result.is_null() {
                    (api().Py_DecRef)(result);
                }
                (api().Py_DecRef)(add);
            }
            (api().PyErr_Clear)();
        }
        let ty = type_of(object);
        (api().PyErr_SetObject)(ty, object);
        (api().Py_DecRef)(object);
    }

    // ---- Values from Python ----

    unsafe fn type_of(object: Object) -> Object {
        // After the reference count.
        *(object as *const Object).add(1)
    }

    const IS_INT: u32 = 24;
    const IS_LIST: u32 = 25;
    const IS_TUPLE: u32 = 26;
    const IS_BYTES: u32 = 27;
    const IS_TEXT: u32 = 28;
    const IS_DICT: u32 = 29;

    unsafe fn is(object: Object, flag: u32) -> bool {
        (api().PyType_GetFlags)(type_of(object)) as u64 >> flag & 1 != 0
    }

    unsafe fn is_a(object: Object, class: Object) -> bool {
        type_of(object) == class || (api().PyType_IsSubtype)(type_of(object), class) != 0
    }

    unsafe fn python_text(object: Object) -> Option<&'static str> {
        let mut len = 0;
        let start = (api().PyUnicode_AsUTF8AndSize)(object, &mut len);
        if start.is_null() {
            (api().PyErr_Clear)();
            return None;
        }
        Some(std::str::from_utf8_unchecked(std::slice::from_raw_parts(start.cast(), len as usize)))
    }

    unsafe fn type_name(object: Object) -> String {
        let name = (api().PyObject_GetAttrString)(type_of(object), c"__name__".as_ptr());
        if name.is_null() {
            (api().PyErr_Clear)();
            return "object".into();
        }
        let shown = python_text(name).unwrap_or("object").to_string();
        (api().Py_DecRef)(name);
        shown
    }

    /// `what` is the beginning of the message, up to the name of the type.
    unsafe fn wrong<T>(object: i64, what: *const PyStr, line: i64) -> T {
        (api().PyErr_Clear)();
        raise(line, &format!("TypeError: {} {}", text(what), type_name(object as Object)))
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_wrong(object: i64, what: *const PyStr, line: i64) {
        wrong(object, what, line)
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_slot(arguments: i64, place: i64, _line: i64) -> i64 {
        *(arguments as *const i64).add(place as usize)
    }

    /// Which type a value has; the numbers are in `src/python.rs`.
    #[no_mangle]
    pub unsafe extern "C" fn py_python_kind(object: i64, _line: i64) -> i64 {
        let object = object as Object;
        if object == api().none {
            return 1;
        }
        if type_of(object) == api().bool_type {
            return 2;
        }
        let flags = [IS_INT, IS_TEXT, IS_BYTES, IS_LIST, IS_TUPLE, IS_DICT];
        if let Some(at) = flags.iter().position(|flag| is(object, *flag)) {
            return at as i64 + 4;
        }
        match () {
            _ if is_a(object, api().float_type) => 3,
            _ if is_a(object, api().set_type) => 10,
            _ if is_a(object, api().frozenset_type) => 11,
            _ => 0,
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_true(_line: i64) -> i64 {
        let object = (api().PyBool_FromLong)(1);
        // There is only one, which lives forever.
        (api().Py_DecRef)(object);
        object as i64
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_int(object: i64, what: *const PyStr, line: i64) -> u64 {
        let mut number = object as Object;
        if !is(number, IS_INT) {
            // Such as a number of NumPy.
            number = (api().PyNumber_Index)(number);
            if number.is_null() {
                return wrong(object, what, line);
            }
            keep(number);
        }
        let mut overflow = 0;
        let value = (api().PyLong_AsLongLongAndOverflow)(number, &mut overflow);
        if overflow == 0 {
            return small(value).unwrap_or_else(|| new_big(value < 0, vec![value.unsigned_abs()]));
        }
        let digits = (api().PyNumber_ToBase)(number, 16);
        let shown = python_text(digits).unwrap_or("0x0");
        let (sign, shown) = shown.strip_prefix('-').map_or((false, shown), |rest| (true, rest));
        let parts = shown[2..].as_bytes().rchunks(16);
        let parts = parts.map(|part| u64::from_str_radix(std::str::from_utf8_unchecked(part), 16).unwrap_or(0)).collect();
        (api().Py_DecRef)(digits);
        new_big(sign, parts)
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_float(object: i64, what: *const PyStr, line: i64) -> f64 {
        let value = (api().PyFloat_AsDouble)(object as Object);
        if value == -1.0 && !(api().PyErr_Occurred)().is_null() {
            if is(object as Object, IS_INT) {
                (api().PyErr_Clear)();
                return raise(line, "OverflowError: int too large to convert to float");
            }
            return wrong(object, what, line);
        }
        value
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_text(object: i64, what: *const PyStr, line: i64) -> *const PyStr {
        if !is(object as Object, IS_TEXT) {
            return wrong(object, what, line);
        }
        match python_text(object as Object) {
            Some(text) => new_str(text),
            None => raise(line, "ValueError: text with half a surrogate pair is not supported"),
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_data(object: i64, what: *const PyStr, line: i64) -> *const PyStr {
        if !is(object as Object, IS_BYTES) {
            return wrong(object, what, line);
        }
        let (mut start, mut len) = (std::ptr::null_mut(), 0);
        (api().PyBytes_AsStringAndSize)(object as Object, &mut start, &mut len);
        new_bytes(std::slice::from_raw_parts(start.cast(), len as usize))
    }

    /// The items of a list, tuple, set or dict as a list or tuple. `kind` is what it
    /// must be, see `py_python_kind`.
    #[no_mangle]
    pub unsafe extern "C" fn py_python_items(object: i64, kind: i64, what: *const PyStr, line: i64) -> i64 {
        if py_python_kind(object, line) != kind {
            return wrong(object, what, line);
        }
        let items = match kind {
            7 | 8 => return object,
            9 => (api().PyDict_Items)(object as Object),
            _ => (api().PySequence_List)(object as Object),
        };
        if items.is_null() {
            return wrong(object, what, line);
        }
        keep(items) as i64
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_len(items: i64, _line: i64) -> i64 {
        let items = items as Object;
        (if is(items, IS_LIST) { (api().PyList_Size)(items) } else { (api().PyTuple_Size)(items) }) as i64
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_item(items: i64, place: i64, line: i64) -> i64 {
        let items = items as Object;
        let get = if is(items, IS_LIST) { api().PyList_GetItem } else { api().PyTuple_GetItem };
        let item = get(items, place as isize);
        if item.is_null() {
            (api().PyErr_Clear)();
            return raise(line, "RuntimeError: list changed size during conversion");
        }
        item as i64
    }

    // ---- Values for Python ----

    unsafe fn new_none() -> Object {
        (api().Py_IncRef)(api().none);
        api().none
    }

    unsafe fn new_text(text: &str) -> Object {
        (api().PyUnicode_FromStringAndSize)(text.as_ptr().cast(), text.len() as isize)
    }

    unsafe fn new_int(word: u64) -> Object {
        if let Some(value) = big_as_int(word) {
            return (api().PyLong_FromLongLong)(value);
        }
        let Big { negative, digits } = big(word);
        let mut shown = String::from(if negative { "-" } else { "" });
        for (i, digit) in digits.iter().rev().enumerate() {
            shown += &if i == 0 { format!("{digit:x}") } else { format!("{digit:016x}") };
        }
        (api().PyLong_FromString)(text_for_c(&shown).as_ptr(), std::ptr::null_mut(), 16)
    }

    /// Reports that there is no memory, for example.
    unsafe fn made(object: Object, line: i64) -> i64 {
        if object.is_null() {
            (api().PyErr_Clear)();
            return raise(line, "MemoryError: cannot create the result");
        }
        object as i64
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_new_none(_line: i64) -> i64 {
        new_none() as i64
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_new_bool(value: u8, _line: i64) -> i64 {
        (api().PyBool_FromLong)(value as c_long) as i64
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_new_int(value: i64, line: i64) -> i64 {
        made((api().PyLong_FromLongLong)(value), line)
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_new_int_big(value: u64, line: i64) -> i64 {
        made(new_int(value), line)
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_new_float(value: f64, line: i64) -> i64 {
        made((api().PyFloat_FromDouble)(value), line)
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_new_text(value: *const PyStr, line: i64) -> i64 {
        made(new_text(text(value)), line)
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_new_data(value: *const PyStr, line: i64) -> i64 {
        made((api().PyBytes_FromStringAndSize)(bytes(value).cast(), (*value).len as isize), line)
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_new_list(len: i64, line: i64) -> i64 {
        made((api().PyList_New)(len as isize), line)
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_new_tuple(len: i64, line: i64) -> i64 {
        made((api().PyTuple_New)(len as isize), line)
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_new_dict(line: i64) -> i64 {
        made((api().PyDict_New)(), line)
    }

    /// A set of the items of a list, which this takes over.
    #[no_mangle]
    pub unsafe extern "C" fn py_python_new_set(items: i64, frozen: u8, line: i64) -> i64 {
        let new = if frozen != 0 { api().PyFrozenSet_New } else { api().PySet_New };
        let result = new(items as Object);
        (api().Py_DecRef)(items as Object);
        made(result, line)
    }

    /// Puts an item, which this takes over, into a new list or tuple.
    #[no_mangle]
    pub unsafe extern "C" fn py_python_put(items: i64, place: i64, item: i64, _line: i64) {
        let items = items as Object;
        let set = if is(items, IS_LIST) { api().PyList_SetItem } else { api().PyTuple_SetItem };
        set(items, place as isize, item as Object);
    }

    #[no_mangle]
    pub unsafe extern "C" fn py_python_put_pair(dict: i64, key: i64, value: i64, line: i64) {
        let failed = (api().PyDict_SetItem)(dict as Object, key as Object, value as Object) != 0;
        (api().Py_DecRef)(key as Object);
        (api().Py_DecRef)(value as Object);
        if failed {
            (api().PyErr_Clear)();
            raise::<()>(line, "TypeError: unhashable type in a dict")
        }
    }
}
