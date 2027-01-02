//! The names that `dir` gives for values of builtin types, from CPython 3.13.

/// What every object has.
pub(super) const COMMON: &str = "__class__ __delattr__ __dir__ __doc__ __eq__ __format__ __ge__ __getattribute__ __getstate__ __gt__ \
        __hash__ __init__ __init_subclass__ __le__ __lt__ __ne__ __new__ __reduce__ __reduce_ex__ __repr__ \
        __setattr__ __sizeof__ __str__ __subclasshook__";
/// What objects of every class written in Python have besides.
pub(super) const OF_OBJECTS: &str = "__dict__ __firstlineno__ __module__ __static_attributes__ __weakref__";
/// What values of builtin types have besides.
pub(super) const OF_BUILTINS: &[(&str, &str)] = &[
    ("int", "__abs__ __add__ __and__ __bool__ __ceil__ __divmod__ __float__ __floor__ __floordiv__ __getnewargs__ \
        __index__ __int__ __invert__ __lshift__ __mod__ __mul__ __neg__ __or__ __pos__ __pow__ __radd__ \
        __rand__ __rdivmod__ __rfloordiv__ __rlshift__ __rmod__ __rmul__ __ror__ __round__ __rpow__ \
        __rrshift__ __rshift__ __rsub__ __rtruediv__ __rxor__ __sub__ __truediv__ __trunc__ __xor__ \
        as_integer_ratio bit_count bit_length conjugate denominator from_bytes imag is_integer numerator \
        real to_bytes"),
    ("float", "__abs__ __add__ __bool__ __ceil__ __divmod__ __float__ __floor__ __floordiv__ __getformat__ \
        __getnewargs__ __int__ __mod__ __mul__ __neg__ __pos__ __pow__ __radd__ __rdivmod__ __rfloordiv__ \
        __rmod__ __rmul__ __round__ __rpow__ __rsub__ __rtruediv__ __sub__ __truediv__ __trunc__ \
        as_integer_ratio conjugate fromhex hex imag is_integer real"),
    ("complex", "__abs__ __add__ __bool__ __complex__ __getnewargs__ __mul__ __neg__ __pos__ __pow__ __radd__ \
        __rmul__ __rpow__ __rsub__ __rtruediv__ __sub__ __truediv__ conjugate imag real"),
    ("str", "__add__ __contains__ __getitem__ __getnewargs__ __iter__ __len__ __mod__ __mul__ __rmod__ __rmul__ \
        capitalize casefold center count encode endswith expandtabs find format format_map index isalnum \
        isalpha isascii isdecimal isdigit isidentifier islower isnumeric isprintable isspace istitle isupper \
        join ljust lower lstrip maketrans partition removeprefix removesuffix replace rfind rindex rjust \
        rpartition rsplit rstrip split splitlines startswith strip swapcase title translate upper zfill"),
    ("bytes", "__add__ __buffer__ __bytes__ __contains__ __getitem__ __getnewargs__ __iter__ __len__ __mod__ \
        __mul__ __rmod__ __rmul__ capitalize center count decode endswith expandtabs find fromhex hex index \
        isalnum isalpha isascii isdigit islower isspace istitle isupper join ljust lower lstrip maketrans \
        partition removeprefix removesuffix replace rfind rindex rjust rpartition rsplit rstrip split \
        splitlines startswith strip swapcase title translate upper zfill"),
    ("list", "__add__ __class_getitem__ __contains__ __delitem__ __getitem__ __iadd__ __imul__ __iter__ __len__ \
        __mul__ __reversed__ __rmul__ __setitem__ append clear copy count extend index insert pop remove \
        reverse sort"),
    ("tuple", "__add__ __class_getitem__ __contains__ __getitem__ __getnewargs__ __iter__ __len__ __mul__ __rmul__ \
        count index"),
    ("dict", "__class_getitem__ __contains__ __delitem__ __getitem__ __ior__ __iter__ __len__ __or__ __reversed__ \
        __ror__ __setitem__ clear copy fromkeys get items keys pop popitem setdefault update values"),
    ("set", "__and__ __class_getitem__ __contains__ __iand__ __ior__ __isub__ __iter__ __ixor__ __len__ __or__ \
        __rand__ __ror__ __rsub__ __rxor__ __sub__ __xor__ add clear copy difference difference_update \
        discard intersection intersection_update isdisjoint issubset issuperset pop remove \
        symmetric_difference symmetric_difference_update union update"),
    ("frozenset", "__and__ __class_getitem__ __contains__ __iter__ __len__ __or__ __rand__ __ror__ __rsub__ __rxor__ \
        __sub__ __xor__ copy difference intersection isdisjoint issubset issuperset symmetric_difference \
        union"),
    ("NoneType", "__bool__"),
    ("function", "__annotations__ __builtins__ __call__ __closure__ __code__ __defaults__ __dict__ __get__ __globals__ \
        __kwdefaults__ __module__ __name__ __qualname__ __type_params__"),
    ("generator", "__class_getitem__ __del__ __iter__ __name__ __next__ __qualname__ close gi_code gi_frame gi_running \
        gi_suspended gi_yieldfrom send throw"),
];
/// What exceptions have besides.
pub(super) const OF_EXCEPTIONS: &str = "__cause__ __context__ __dict__ __setstate__ __suppress_context__ __traceback__ add_note args with_traceback";
