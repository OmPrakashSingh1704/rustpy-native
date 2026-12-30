fn main() {
    // Syntax trees are walked recursively, so allow for deep ones.
    if std::env::var("CARGO_CFG_TARGET_FAMILY").as_deref() == Ok("wasm") {
        println!("cargo:rustc-link-arg=-zstack-size=16777216");
    }
}
