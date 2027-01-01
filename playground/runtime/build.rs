fn main() {
    let mut source = String::new();
    // The list of the files is in `SOURCE`.
    let list = "../../src/runtime/mod.rs";
    println!("cargo:rerun-if-changed={list}");
    let list = std::fs::read_to_string(list).unwrap();
    let list = list.lines().find(|line| line.starts_with("pub const SOURCE:")).expect("the list of runtime files");
    let parts: Vec<&str> = list.split("include_str!(\"").skip(1).map(|rest| rest.split('"').next().unwrap()).collect();
    for part in parts {
        let path = format!("../../src/runtime/{part}");
        println!("cargo:rerun-if-changed={path}");
        source.push_str(&std::fs::read_to_string(&path).unwrap());
    }
    for option in ["--allow-undefined", "--export-table", "--growable-table", "-zstack-size=4194304"] {
        println!("cargo:rustc-link-arg={option}");
    }
    std::fs::write(format!("{}/runtime.rs", std::env::var("OUT_DIR").unwrap()), source).unwrap();
}
