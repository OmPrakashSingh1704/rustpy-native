//! The runtime of compiled programs as WebAssembly. `build.rs` puts it together
//! from `src/runtime`; the page and the program provide the rest.

// `rustc` does not show the warnings of the runtime when it builds a program either.
#![allow(warnings)]

include!(concat!(env!("OUT_DIR"), "/runtime.rs"));

/// The program defines this in an executable.
mod program {
    #[no_mangle]
    static mut py_raised: *mut super::PyObject = std::ptr::null_mut();
}

// The code generator in `../src/wasm.rs` knows these places.
const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(offset_of!(PyStr, len) == 8 && offset_of!(PyStr, chars) == 16 && size_of::<PyStr>() == 24);
    assert!(offset_of!(PyList, len) == 8 && offset_of!(PyList, items) == 16);
    assert!(offset_of!(PyTuple, len) == 8 && size_of::<PyTuple>() == 24);
    assert!(offset_of!(PyMixed, kind) == 8 && offset_of!(PyMixed, value) == 24);
    assert!(offset_of!(PyObject, class) == 8 && size_of::<PyObject>() == 24);
    assert!(offset_of!(PyDict, len) == 8 && offset_of!(PySet, len) == 8);
    assert!(offset_of!(PyGenerator, state) == 24 && offset_of!(PyGenerator, value) == 32);
    assert!(offset_of!(PyGenerator, description) == 64 && size_of::<PyGenerator>() == 24 + 8 * 11);
};
