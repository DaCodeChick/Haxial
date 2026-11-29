//! One-off evidence tool: dump per-file C-section statistics in the same
//! fields as `tools/research/hap_inspect.py --corpus`, for zero-mismatch
//! comparison. Run: `cargo run -p haxial-compat --example corpus_stats`.

use haxial_compat::appearance::POOL_OFFSET;
use haxial_compat::HapFile;
use std::fs;
use std::path::{Path, PathBuf};

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "hap") {
            out.push(p);
        }
    }
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../refs/appearances");
    let mut files = Vec::new();
    walk(&root, &mut files);
    files.sort();
    for path in files {
        let rel = path.strip_prefix(&root).unwrap().display();
        let data = fs::read(&path).unwrap();
        let hap = match HapFile::parse(&data) {
            Ok(h) => h,
            Err(e) => {
                println!("STAT {rel} PARSE-ERR {e}");
                continue;
            }
        };
        let Some(c) = &hap.c else {
            println!("STAT {rel} noc");
            continue;
        };
        let slots: Vec<(usize, u32)> = c.populated_slots().collect();
        // first blob = lowest pool offset (tool reports "first" by walk)
        let mut sorted = slots.clone();
        sorted.sort_by_key(|&(_, o)| o);
        let head = if let Some((slot, _)) = sorted.first() {
            let p = c.part(*slot).unwrap().unwrap();
            format!(
                "w={} h={} bpp={} pal={} total={} flags={}",
                p.header.width,
                p.header.height,
                p.header.format.bits_per_pixel(),
                p.header.palette_count,
                p.record_len,
                p.header.flags
            )
        } else {
            "noblob".into()
        };
        println!(
            "STAT {rel} slots={} pool={} {head}",
            slots.len(),
            c.data().len() - POOL_OFFSET
        );
    }
}
