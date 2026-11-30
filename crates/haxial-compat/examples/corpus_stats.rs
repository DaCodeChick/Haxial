//! Corpus-wide statistics (S3.1/S3.1.1 feasibility probe): runs the
//! real parsers over every `.hap` under `refs/appearances/` and prints
//! per-file layout stats + corpus aggregates. Output is comparable with
//! `tools/research/hap_inspect.py` / `cstat.py`.

use haxial_compat::appearance::POOL_OFFSET;
use haxial_compat::{HapFile, WidgetImageEncoding};
use std::fs;
use std::path::{Path, PathBuf};

fn collect_haps(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            collect_haps(&p, out);
        } else if p.extension().is_some_and(|x| x == "hap") {
            out.push(p);
        }
    }
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../refs/appearances");
    if !root.is_dir() {
        eprintln!("refs/appearances not found");
        std::process::exit(1);
    }
    let mut files = Vec::new();
    collect_haps(&root, &mut files);
    files.sort();

    let mut versions = std::collections::BTreeMap::new();
    let mut flags_hist = std::collections::BTreeMap::new();
    let mut heads = std::collections::BTreeMap::new();
    let mut ext_count = 0usize;
    let mut parts_total = 0usize;
    let mut files_with_parts = 0usize;
    let mut errors = Vec::new();
    let mut e_entries_min = usize::MAX;
    let mut e_entries_max = 0usize;
    let mut f_records_total = 0usize;
    let mut g_records_total = 0usize;

    for f in &files {
        let data = fs::read(f).unwrap();
        let rel = f.strip_prefix(&root).unwrap().display().to_string();
        match HapFile::parse(&data) {
            Ok(hap) => {
                *versions
                    .entry(format!("{:?}", hap.version))
                    .or_insert(0usize) += 1;
                *flags_hist
                    .entry(format_flags(&data[0x14..0x1A]))
                    .or_insert(0usize) += 1;
                if let Some(c) = &hap.parts {
                    files_with_parts += 1;
                    let mut n = 0;
                    let mut pool_end = POOL_OFFSET;
                    for (slot, off) in c.populated_slots() {
                        if let Ok(Some(p)) = c.part(slot) {
                            n += 1;
                            pool_end = pool_end.max(off as usize + p.record_len);
                            // key = w,h,bpp,pal,total,flags  (bpp shows the
                            // raw byte; unknown encodings keep their byte)
                            let bpp = match p.header.format {
                                Ok(fmt) => fmt.bits_per_pixel().to_string(),
                                Err(b) => format!("{:#04x}", b.0),
                            };
                            let key = format!(
                                "{},{},{},{},{},{:02x}",
                                p.header.width,
                                p.header.height,
                                bpp,
                                p.header.palette_count(),
                                p.record_len,
                                p.header.flags
                            );
                            *heads.entry(key).or_insert(0usize) += 1;
                            if p.ext.is_some() {
                                ext_count += 1;
                            }
                        }
                    }
                    parts_total += n;
                    let pool_len = c.data().len() - POOL_OFFSET;
                    let holes = pool_len.saturating_sub(pool_end - POOL_OFFSET);
                    println!(
                        "{}: %HAP v{:?} parts={} pool={pool_len} holes={holes}",
                        rel, hap.version, n
                    );
                } else {
                    println!("{}: %HAP v{:?} (no parts)", rel, hap.version);
                }
                if let Some(e) = &hap.widget_images {
                    let n = match &e.encoding {
                        WidgetImageEncoding::V1(blobs) => blobs.len(),
                        WidgetImageEncoding::V2(recs) => recs.len(),
                    };
                    e_entries_min = e_entries_min.min(n);
                    e_entries_max = e_entries_max.max(n);
                }
                f_records_total += hap.icons.iter().map(|r| r.images.len()).sum::<usize>();
                g_records_total += hap.system_icons.len();
            }
            Err(err) => errors.push(format!("{rel}: {err}")),
        }
    }
    println!("\n== versions ==");
    for (k, v) in &versions {
        println!("{k}: {v}");
    }
    println!("\n== flag bytes 0x14..0x1A ==");
    for (k, v) in &flags_hist {
        println!("{k}: {v}");
    }
    println!("\n== pool usage: {files_with_parts} files, {parts_total} parts, {ext_count} ext ==");
    println!(
        "== E blob counts: min {} max {} ==",
        e_entries_min, e_entries_max
    );
    println!("== F sub-images: {f_records_total}  G cursors: {g_records_total} ==");
    println!("\n== top 20 (w,h,bpp,pal,total,flags) ==");
    let mut heads: Vec<_> = heads.into_iter().collect();
    heads.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    for (k, n) in heads.iter().take(20) {
        println!("{n:5} {k}");
    }
    println!("\n== errors ({}) ==", errors.len());
    for e in errors.iter().take(20) {
        println!("{e}");
    }
    if let Ok(builtin) = std::env::var("HAXIAL_BUILTIN_V2") {
        let data = fs::read(&builtin).expect("read HAXIAL_BUILTIN_V2");
        match HapFile::parse(&data) {
            Ok(hap) => {
                let n = hap
                    .parts
                    .as_ref()
                    .map(|c| c.populated_slots().count())
                    .unwrap_or(0);
                let ext = hap
                    .parts
                    .as_ref()
                    .map(|c| {
                        c.populated_slots()
                            .filter(|(s, _)| {
                                c.part(*s).is_ok_and(|o| o.is_some_and(|p| p.ext.is_some()))
                            })
                            .count()
                    })
                    .unwrap_or(0);
                let e_count = hap
                    .widget_images
                    .as_ref()
                    .map(|e| match &e.encoding {
                        WidgetImageEncoding::V1(blobs) => blobs.len(),
                        WidgetImageEncoding::V2(recs) => recs.len(),
                    })
                    .unwrap_or(0);
                println!(
                    "\nbuiltin: v{:?} parts={n} ext={ext} E={e_count} IKN={}\
                     IKN-imgs={} cursors={}",
                    hap.version,
                    hap.icons.len(),
                    hap.icons.iter().map(|r| r.images.len()).sum::<usize>(),
                    hap.system_icons.len(),
                );
            }
            Err(err) => println!("\nbuiltin: {err}"),
        }
    }
}

fn format_flags(b: &[u8]) -> String {
    let mut s = String::new();
    for byte in b {
        s.push_str(&format!("{byte:02x} "));
    }
    s
}
