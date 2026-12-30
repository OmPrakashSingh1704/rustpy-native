fn main() {
    let mut source = String::new();
    for part in ["rt", "alloc", "hash", "exceptions", "text", "unicode", "mixed", "codecs", "bytes", "bigint", "complex", "library", "regex", "patterns", "json", "system"] {
        let path = format!("../../src/runtime/{part}.rs");
        println!("cargo:rerun-if-changed={path}");
        source.push_str(&std::fs::read_to_string(&path).unwrap());
    }
    for option in ["--allow-undefined", "--export-table", "--growable-table", "-zstack-size=4194304"] {
        println!("cargo:rustc-link-arg={option}");
    }
    std::fs::write(format!("{}/runtime.rs", std::env::var("OUT_DIR").unwrap()), source).unwrap();
}
