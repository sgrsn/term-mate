use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn raw_string_literal(value: &str) -> String {
    for hashes in 0..=10 {
        let delim = "#".repeat(hashes);
        let end = format!("\"{}", delim);
        if !value.contains(&end) {
            return format!("r{delim}\"{value}\"{delim}");
        }
    }

    format!("{value:?}")
}

fn collect_animation_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("toml"))
                .unwrap_or(false)
            {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let animations_dir = manifest_dir.join("assets").join("animations");

    println!("cargo:rerun-if-changed={}", animations_dir.display());

    let files = collect_animation_files(&animations_dir);
    for path in &files {
        println!("cargo:rerun-if-changed={}", path.display());
    }

    let mut output = String::new();
    output.push_str("pub const EMBEDDED_ANIMATIONS: &[(&str, &str)] = &[\n");

    for path in files {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let content = fs::read_to_string(&path).unwrap_or_default();
        let literal = raw_string_literal(&content);
        output.push_str(&format!("    (\"{stem}\", {literal}),\n"));
    }

    output.push_str("];\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let dest = out_dir.join("embedded_animations.rs");
    fs::write(dest, output).expect("Failed to write embedded animations");
}
