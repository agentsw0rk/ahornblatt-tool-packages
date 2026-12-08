//! Prepares the sources for the tests: `src/shared.rs` is copied as it is (the tests include it at
//! the top of the file), every tool body is wrapped in a block, so that the tests can `include!`
//! it as the body of a function - the way ahornblatt embeds it.

fn main() {
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=src");
    for entry in std::fs::read_dir("src").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            let body = std::fs::read_to_string(&path).unwrap();
            let name = path.file_name().unwrap();
            let content = if name == "shared.rs" { body } else { format!("{{\n{body}\n}}\n") };
            std::fs::write(out.join(name), content).unwrap();
        }
    }
}
