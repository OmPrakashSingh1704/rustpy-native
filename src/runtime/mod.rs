//! What compiled code can call.
//!
//! `rt.rs` is not part of the compiler: its source is embedded here and
//! compiled into every executable by [`crate::driver`]. The table below must
//! match the signatures in that file.

use crate::ir::instruction::Ty::{self, *};

pub const SOURCE: &str = include_str!("rt.rs");

#[derive(Debug, PartialEq)]
pub struct RuntimeFn {
    pub name: &'static str,
    pub params: &'static [Ty],
    pub ret: Option<Ty>,
    /// Whether there can be a pending exception after a call.
    pub raises: bool,
}

macro_rules! runtime {
    ($($id:ident = $name:literal ($($param:ident),*) $(-> $ret:ident)? $(or $error:ident)?;)*) => {
        $(pub static $id: RuntimeFn = RuntimeFn {
            name: $name,
            params: &[$($param),*],
            ret: runtime!(@ret $($ret)?),
            raises: runtime!(@raises $($error)?),
        };)*
    };
    (@raises) => { false };
    (@raises error) => { true };
    (@ret) => { None };
    (@ret $ret:ident) => { Some($ret) };
}

// A trailing I64 is a source line number unless noted otherwise. Functions that
// can fail, or call methods of the program, are marked with `or error`.
runtime! {
    PRINT_INT = "py_print_int"(I64);
    PRINT_FLOAT = "py_print_float"(F64);
    PRINT_BOOL = "py_print_bool"(Bool);
    PRINT_STR = "py_print_str"(Ptr);
    INT_TO_STR = "py_int_to_str"(I64) -> Ptr;
    FLOAT_TO_STR = "py_float_to_str"(F64) -> Ptr;
    BOOL_TO_STR = "py_bool_to_str"(Bool) -> Ptr;
    RETAIN = "py_retain"(Ptr);
    RELEASE = "py_release"(Ptr);
    // Takes ownership of its first argument. All others borrow theirs.
    STR_APPEND = "py_str_append"(Ptr, Ptr) -> Ptr;
    // Only for strings that have one owner.
    STR_APPEND_INT = "py_str_append_int"(Ptr, I64) -> Ptr;
    // An empty string that can grow in place. The argument is a size hint.
    STR_BUFFER = "py_str_buffer"(I64) -> Ptr;
    STR_REPR = "py_str_repr"(Ptr) -> Ptr;
    // The second argument is the format.
    FORMAT_INT = "py_format_int"(I64, Ptr, I64) -> Ptr or error;
    FORMAT_FLOAT = "py_format_float"(F64, Ptr, I64) -> Ptr or error;
    FORMAT_BOOL = "py_format_bool"(Bool, Ptr, I64) -> Ptr or error;
    FORMAT_STR = "py_format_str"(Ptr, Ptr, I64) -> Ptr or error;
    STR_REPEAT = "py_str_repeat"(Ptr, I64) -> Ptr;
    STR_LEN = "py_str_len"(Ptr) -> I64;
    STR_TRUTHY = "py_str_truthy"(Ptr) -> Bool;
    // Returns -1, 0 or 1.
    STR_COMPARE = "py_str_compare"(Ptr, Ptr) -> I64;
    // The last argument is a `CompareOp` as an integer.
    INT_FLOAT_COMPARE = "py_int_float_compare"(I64, F64, I64) -> Bool;
    INT_DIV = "py_int_div"(I64, I64, I64) -> F64 or error;
    INT_FLOOR_DIV = "py_int_floor_div"(I64, I64, I64) -> I64 or error;
    INT_MOD = "py_int_mod"(I64, I64, I64) -> I64 or error;
    INT_POW = "py_int_pow"(I64, I64, I64) -> I64 or error;
    INT_SHL = "py_int_shl"(I64, I64, I64) -> I64 or error;
    INT_SHR = "py_int_shr"(I64, I64, I64) -> I64 or error;
    // (base, exponent, modulus)
    POW_MOD = "py_pow_mod"(I64, I64, I64, I64) -> I64 or error;
    ROUND_FLOAT = "py_round_float"(F64, I64) -> I64 or error;
    // The second argument is the number of digits.
    ROUND_FLOAT_TO = "py_round_float_to"(F64, I64, I64) -> F64 or error;
    ROUND_INT = "py_round_int"(I64, I64, I64) -> I64 or error;
    // The second argument is the base.
    STR_TO_INT = "py_str_to_int"(Ptr, I64, I64) -> I64 or error;
    STR_TO_FLOAT = "py_str_to_float"(Ptr, I64) -> F64 or error;
    ORD = "py_ord"(Ptr, I64) -> I64 or error;
    CHR = "py_chr"(I64, I64) -> Ptr or error;
    INPUT = "py_input"(Ptr, I64) -> Ptr or error;
    FLOAT_DIV = "py_float_div"(F64, F64, I64) -> F64 or error;
    FLOAT_FLOOR_DIV = "py_float_floor_div"(F64, F64, I64) -> F64 or error;
    FLOAT_MOD = "py_float_mod"(F64, F64, I64) -> F64 or error;
    FLOAT_POW = "py_float_pow"(F64, F64, I64) -> F64 or error;
    FLOAT_TO_INT = "py_float_to_int"(F64, I64) -> I64 or error;
    RANGE_LEN = "py_range_len"(I64, I64, I64, I64) -> I64 or error;
    // The last value of a range, given its start, step and length.
    RANGE_LAST = "py_range_last"(I64, I64, I64) -> I64;
    // List items are passed as 64 bits. The first argument is the kind of the
    // items, see `Lowering::kind`; the second is the expected length.
    LIST_NEW = "py_list_new"(I64, I64) -> Ptr;
    LIST_RELEASE = "py_list_release"(Ptr);
    // Takes ownership of the item.
    LIST_APPEND = "py_list_append"(Ptr, I64);
    LIST_POP = "py_list_pop"(Ptr, I64, I64) -> I64 or error;
    LIST_EXTEND = "py_list_extend"(Ptr, Ptr);
    LIST_CONCAT = "py_list_concat"(Ptr, Ptr) -> Ptr;
    LIST_REPEAT = "py_list_repeat"(Ptr, I64) -> Ptr;
    LIST_SLICE = "py_list_slice"(Ptr, I64, I64) -> Ptr;
    // The bounds, the step, and which bounds were omitted: 1 for the lower one
    // plus 2 for the upper one.
    LIST_SLICE_STEP = "py_list_slice_step"(Ptr, I64, I64, I64, I64, I64) -> Ptr or error;
    STR_SLICE_STEP = "py_str_slice_step"(Ptr, I64, I64, I64, I64, I64) -> Ptr or error;
    LIST_ANY = "py_list_any"(Ptr, I64) -> Bool or error;
    LIST_ALL = "py_list_all"(Ptr, I64) -> Bool or error;
    LIST_REVERSED = "py_list_reversed"(Ptr) -> Ptr;
    LIST_EQUAL = "py_list_equal"(Ptr, Ptr) -> Bool or error;
    // The third argument is a `CompareOp`, as above.
    LIST_COMPARE = "py_list_compare"(Ptr, Ptr, I64, I64) -> Bool or error;
    // Checks that a list has as many items as there are targets.
    LIST_UNPACK = "py_list_unpack"(Ptr, I64, I64) or error;
    // Checks that a list has at least so many items.
    LIST_UNPACK_REST = "py_list_unpack_rest"(Ptr, I64, I64) or error;
    LIST_CONTAINS = "py_list_contains"(Ptr, I64) -> Bool or error;
    LIST_TO_STR = "py_list_to_str"(Ptr) -> Ptr or error;
    LIST_PRINT = "py_list_print"(Ptr) or error;
    STR_CONTAINS = "py_str_contains"(Ptr, Ptr) -> Bool;
    STR_CHAR = "py_str_char"(Ptr, I64) -> Ptr;
    STR_INDEX = "py_str_index"(Ptr, I64, I64) -> Ptr or error;
    STR_SLICE = "py_str_slice"(Ptr, I64, I64) -> Ptr;
    STR_UPPER = "py_str_upper"(Ptr) -> Ptr;
    STR_LOWER = "py_str_lower"(Ptr) -> Ptr;
    STR_STRIP = "py_str_strip"(Ptr, I64) -> Ptr;
    // See the functions for what the numbers mean.
    STR_CASE = "py_str_case"(Ptr, I64) -> Ptr;
    STR_IS = "py_str_is"(Ptr, I64) -> Bool;
    STR_STRIP_OF = "py_str_strip_of"(Ptr, Ptr, I64) -> Ptr;
    STR_SPLIT = "py_str_split"(Ptr, I64, Bool) -> Ptr;
    STR_SPLIT_ON = "py_str_split_on"(Ptr, Ptr, I64, Bool, I64) -> Ptr or error;
    STR_LINES = "py_str_lines"(Ptr, Bool) -> Ptr;
    STR_PARTITION = "py_str_partition"(Ptr, Ptr, Bool, I64) -> Ptr or error;
    STR_JOIN = "py_str_join"(Ptr, Ptr) -> Ptr;
    STR_REPLACE = "py_str_replace"(Ptr, Ptr, Ptr, I64) -> Ptr;
    STR_REMOVE = "py_str_remove"(Ptr, Ptr, Bool) -> Ptr;
    STR_STARTS_WITH = "py_str_starts_with"(Ptr, Ptr) -> Bool;
    STR_ENDS_WITH = "py_str_ends_with"(Ptr, Ptr) -> Bool;
    STR_FIND = "py_str_find"(Ptr, Ptr, I64, I64, I64, I64) -> I64 or error;
    STR_COUNT = "py_str_count"(Ptr, Ptr, I64, I64) -> I64;
    STR_PAD = "py_str_pad"(Ptr, I64, Ptr, I64, I64) -> Ptr or error;
    STR_ZEROS = "py_str_zeros"(Ptr, I64) -> Ptr;
    // The second argument is a tuple with the values.
    STR_PERCENT = "py_str_percent"(Ptr, Ptr, I64) -> Ptr or error;
    STR_CHARS = "py_str_chars"(Ptr) -> Ptr;
    LIST_SORT = "py_list_sort"(Ptr, Bool, I64) or error;
    LIST_SORTED = "py_list_sorted"(Ptr, Bool, I64) -> Ptr or error;
    // The second argument holds the keys to sort by or to compare.
    LIST_SORT_BY = "py_list_sort_by"(Ptr, Ptr, Bool, I64) or error;
    LIST_SORTED_BY = "py_list_sorted_by"(Ptr, Ptr, Bool, I64) -> Ptr or error;
    LIST_EXTREME_BY = "py_list_extreme_by"(Ptr, Ptr, Bool, I64) -> I64 or error;
    LIST_REVERSE = "py_list_reverse"(Ptr);
    LIST_INSERT = "py_list_insert"(Ptr, I64, I64);
    LIST_REMOVE = "py_list_remove"(Ptr, I64, I64) or error;
    LIST_INDEX = "py_list_index"(Ptr, I64, I64) -> I64 or error;
    LIST_COUNT = "py_list_count"(Ptr, I64) -> I64 or error;
    LIST_CLEAR = "py_list_clear"(Ptr);
    LIST_COPY = "py_list_copy"(Ptr) -> Ptr;
    LIST_DELETE = "py_list_delete"(Ptr, I64, I64) or error;
    LIST_SUM_INT = "py_list_sum_int"(Ptr, I64) -> I64 or error;
    LIST_SUM_FLOAT = "py_list_sum_float"(Ptr) -> F64;
    LIST_EXTREME = "py_list_extreme"(Ptr, Bool, I64) -> I64 or error;
    // Dict keys and values are passed like list items. The first argument
    // holds the kinds of both, see `dict_kind` in the lowering.
    DICT_NEW = "py_dict_new"(I64, I64) -> Ptr;
    DICT_RELEASE = "py_dict_release"(Ptr);
    // These two return the address of a value.
    DICT_ITEM = "py_dict_item"(Ptr, I64, I64) -> Ptr or error;
    DICT_SLOT = "py_dict_slot"(Ptr, I64) -> Ptr;
    DICT_NEXT = "py_dict_next"(Ptr, I64, I64, I64) -> I64 or error;
    // These two return borrowed values.
    DICT_ENTRY_KEY = "py_dict_entry_key"(Ptr, I64) -> I64;
    DICT_ENTRY_VALUE = "py_dict_entry_value"(Ptr, I64) -> I64;
    DICT_CONTAINS = "py_dict_contains"(Ptr, I64) -> Bool;
    DICT_EQUAL = "py_dict_equal"(Ptr, Ptr) -> Bool or error;
    DICT_GET = "py_dict_get"(Ptr, I64, I64) -> I64;
    DICT_POP = "py_dict_pop"(Ptr, I64, I64) -> I64 or error;
    DICT_POP_OR = "py_dict_pop_or"(Ptr, I64, I64) -> I64;
    DICT_SET_DEFAULT = "py_dict_set_default"(Ptr, I64, I64) -> I64;
    DICT_UPDATE = "py_dict_update"(Ptr, Ptr);
    DICT_CLEAR = "py_dict_clear"(Ptr);
    DICT_COPY = "py_dict_copy"(Ptr) -> Ptr;
    DICT_KEYS = "py_dict_keys"(Ptr) -> Ptr;
    DICT_VALUES = "py_dict_values"(Ptr) -> Ptr;
    DICT_TO_STR = "py_dict_to_str"(Ptr) -> Ptr or error;
    DICT_PRINT = "py_dict_print"(Ptr) or error;
    // The first argument holds the kinds of the items, see `tuple_kind` in the
    // lowering; the second is their number. The items must be stored at once.
    TUPLE_NEW = "py_tuple_new"(I64, I64) -> Ptr;
    TUPLE_RELEASE = "py_tuple_release"(Ptr);
    TUPLE_EQUAL = "py_tuple_equal"(Ptr, Ptr) -> Bool or error;
    TUPLE_COMPARE = "py_tuple_compare"(Ptr, Ptr, I64, I64) -> Bool or error;
    TUPLE_INDEX = "py_tuple_index"(Ptr, I64, I64) -> I64 or error;
    TUPLE_TO_LIST = "py_tuple_to_list"(Ptr) -> Ptr;
    TUPLE_TO_STR = "py_tuple_to_str"(Ptr) -> Ptr or error;
    TUPLE_PRINT = "py_tuple_print"(Ptr) or error;
    // Describe a class: number, name, number of the base class or -1. Then the
    // kind of each attribute, and the methods of `HOOKS` with the class
    // that a second operand must have. This happens before anything else runs.
    CLASS_DEFINE = "py_class_define"(I64, Ptr, I64);
    CLASS_FIELD = "py_class_field"(I64, I64);
    CLASS_HOOK = "py_class_hook"(I64, I64, Ptr, I64);
    // Functions that are used as values are described like classes, with
    // numbers after those of the classes: number, name, how to print it. Their
    // attributes are what they capture.
    FUNCTION_DEFINE = "py_function_define"(I64, Ptr, Ptr);
    // The only value of a function that captures nothing.
    FUNCTION_STATIC = "py_function_static"(I64) -> Ptr;
    FUNCTION_NAME = "py_function_name"(Ptr, I64) -> Ptr or error;
    // Objects can be null, which stands for None, unless noted otherwise.
    OBJECT_NEW = "py_object_new"(I64) -> Ptr;
    OBJECT_RETAIN = "py_object_retain"(Ptr);
    OBJECT_RELEASE = "py_object_release"(Ptr);
    // Whether an attribute has been assigned. The object must not be null.
    OBJECT_HAS = "py_object_has"(Ptr, I64) -> Bool;
    OBJECT_MARK = "py_object_mark"(Ptr, I64);
    // The third argument is a `CompareOp`, as above.
    OBJECT_COMPARE = "py_object_compare"(Ptr, Ptr, I64, I64) -> Bool or error;
    OBJECT_TRUTHY = "py_object_truthy"(Ptr, I64) -> Bool or error;
    OBJECT_LEN = "py_object_len"(Ptr, I64) -> I64 or error;
    OBJECT_REPR = "py_object_repr"(Ptr) -> Ptr or error;
    OBJECT_TO_STR = "py_object_to_str"(Ptr) -> Ptr or error;
    OBJECT_PRINT = "py_object_print"(Ptr) or error;
    OBJECT_TYPE_NAME = "py_object_type_name"(Ptr) -> Ptr;
    // The second argument is a rule, see the functions.
    CHECK_ITEMS = "py_check_items"(Ptr, Ptr, I64) or error;
    CHECK_OPTIONS = "py_check_options"(Ptr, Ptr, I64) or error;
    // Adds the items of a dict with other keys than those in the string.
    DICT_ADD_REST = "py_dict_add_rest"(Ptr, Ptr, Ptr);
    // Must come first in programs that can catch errors.
    CATCH_ERRORS = "py_catch_errors"();
    // These two take ownership: of the texts for `str` and of the arguments,
    // and of an exception, which becomes the pending one.
    EXCEPTION_INIT = "py_exception_init"(Ptr, Ptr, Ptr);
    RAISE = "py_raise"(Ptr, I64);
    // Passes on the pending exception.
    TAKE_RAISED = "py_take_raised"() -> Ptr;
    // The second argument is the number of a class.
    EXCEPTION_MATCHES = "py_exception_matches"(Ptr, I64) -> Bool;
    // The second argument is the number of the class for types.
    EXCEPTION_TYPE = "py_exception_type"(Ptr, I64) -> Ptr;
    // These six always fail.
    NOT_CALLABLE = "py_not_callable"(I64) or error;
    NO_ATTRIBUTE = "py_no_attribute"(Ptr, Ptr, I64);
    INDEX_ERROR = "py_index_error"(Bool, I64);
    OVERFLOW = "py_overflow"(I64);
    UNBOUND = "py_unbound"(Ptr, Bool, I64);
    RECURSION = "py_recursion"();
}
