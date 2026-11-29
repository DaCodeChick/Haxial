//! Built-in v2 object validation (S3.1 feasibility probe).
//!
//! The built-in Evil Chiaroscuro v2 container (the `%HAP\x00\x02` object
//! embedded at VA 0x4683D4 of the original AppearanceEdit binary) cannot be
//! committed here (asset redistribution rights unresolved). Set
//! `HAXIAL_BUILTIN_V2=/path/to/blob.bin` to run the checks against a local
//! extract; unset, this test passes vacuously.
//!
//! Expected shape (documented in research doc 22 / S1 evidence):
//! A@0x88(0xbc) C@0x144(0x7838) D@0x797c(0xd8) E@0x7a54(0x233c)
//! F@0x9d90(0x6b20) G@0x108b0(0x9f0); flags `01 01 02 02 01 01`;
//! C: 142 parts, 18 with the ext block (flags & 0x10);
//! E: v2, 36 %IKN entries; F: 25 %IKN records, 2 sub-records each;
//! G: 20-entry dir (dir[0]=0 dummy), 19 %MSI cursor records (doc 20 §11.3).

use haxial_compat::*;

fn builtin() -> Option<Vec<u8>> {
    std::env::var("HAXIAL_BUILTIN_V2")
        .ok()
        .map(|p| std::fs::read(p).expect("read built-in dump"))
}

#[test]
fn builtin_v2_container_parses() {
    let Some(data) = builtin() else {
        eprintln!("HAXIAL_BUILTIN_V2 unset — built-in probe skipped");
        return;
    };
    let hap = HapFile::parse(&data).expect("built-in v2 blob must parse");
    assert_eq!(hap.version, HapVersion::V2);
    let c = hap.c.as_ref().expect("C present");
    let parts: Vec<usize> = c.populated_slots().map(|(s, _)| s).collect();
    assert_eq!(parts.len(), 142, "built-in C part count");
    // Every populated slot decodes, and pool tiles exactly (as elsewhere).
    let mut pos = 0usize;
    let mut entries: Vec<(usize, u32)> = c.populated_slots().collect();
    entries.sort_by_key(|&(_, o)| o);
    let mut ext_count = 0;
    for (slot, off) in &entries {
        assert_eq!(*off as usize - haxial_compat::appearance::POOL_OFFSET, pos);
        let p = c.part(*slot).unwrap().unwrap();
        if p.ext.is_some() {
            ext_count += 1;
        }
        pos += p.record_len;
    }
    assert_eq!(ext_count, 18, "ext-block parts (flags & 0x10)");
    let e = hap.e.as_ref().expect("E present (v2)");
    match &e.encoding {
        EEncoding::V2(recs) => {
            assert_eq!(recs.len(), 36 - 1, "36 dir entries, 1 stale offset skipped")
        }
        other => panic!(
            "expected v2 E encoding, got {other:?}",
            other = format!("{other:?}")
        ),
    }
    assert_eq!(hap.f.len(), 25, "F %IKN records");
    assert!(
        hap.f.iter().all(|r| r.subs.len() == 2),
        "F records have 2 sub-records"
    );
    assert_eq!(
        hap.g.len(),
        19,
        "G %MSI cursor records (20-entry dir, [0]=dummy)"
    );
}
