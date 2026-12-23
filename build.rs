//! Embeds `themes/`: every directory in it is a built-in theme, with all of its files. `src/theme.rs` includes the list.

use std::fmt::Write;
use std::path::{Path, PathBuf};

fn entries(dir: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    paths.sort();
    paths
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for path in entries(dir) {
        if path.is_dir() { files(&path, out) } else { out.push(path) }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=themes");
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("themes");
    let mut code = String::from("&[\n");
    for theme in entries(&root).iter().filter(|p| p.is_dir()) {
        let name = theme.file_name().unwrap().to_str().unwrap();
        writeln!(code, "Builtin {{ name: {name:?}, files: &[").unwrap();
        let mut found = Vec::new();
        files(theme, &mut found);
        for file in found {
            let rel = file.strip_prefix(theme).unwrap().to_str().unwrap().replace('\\', "/");
            writeln!(code, "({rel:?}, include_bytes!({:?})),", file.to_str().unwrap()).unwrap();
        }
        code += "] },\n";
    }
    code += "]\n";
    std::fs::write(PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("themes.rs"), code).unwrap();
}
