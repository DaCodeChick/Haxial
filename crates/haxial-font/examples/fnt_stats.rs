//! One-off evidence tool: dump per-font face statistics comparable with
//! `tools/research/fnt_inspect.py --corpus refs/fonts` output.

use haxial_font::FontFile;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../refs/fonts");
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "fnt"))
        .collect();
    files.sort();
    for path in files {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let data = fs::read(&path).unwrap();
        match FontFile::parse(&data) {
            Ok(f) => {
                let faces: Vec<String> = f
                    .faces()
                    .iter()
                    .map(|fa| format!("a={} d={} rows={}", fa.ascent, fa.descent, fa.rows))
                    .collect();
                println!(
                    "STAT {name} faces={} [{}]",
                    f.faces().len(),
                    faces.join(" | ")
                );
            }
            Err(e) => println!("STAT {name} PARSE-ERR {e}"),
        }
    }
}
