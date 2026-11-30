//! Built-in v2 object validation (S3.1/S3.1.1 feasibility probe).
//!
//! The built-in Evil Chiaroscuro v2 container (the `%HAP\x00\x02` object
//! embedded at VA 0x4683D4 of the original AppearanceEdit binary) cannot
//! be committed here (asset redistribution rights unresolved). Set
//! `HAXIAL_BUILTIN_V2=/path/to/blob.bin` to run the checks against a
//! local extract; unset, this test passes vacuously.
//!
//! Expected shape (documented in research docs 20/22 / S1 evidence):
//! A@0x88(0xbc) C@0x144(0x7838) D@0x797c(0xd8) E@0x7a54(0x233c)
//! F@0x9d90(0x6b20) G@0x108b0(0x9f0); flags `01 01 02 02 01 01`;
//! C: 142 records, 18 with the ext block (flags & 0x10), pool tiles
//! exactly; E: v2, 36 directory entries (1 stale offset skipped → 35
//! records); F: 25 %IKN records, 2 sub-images each; G: 20-entry
//! directory (entry 0 = zero dummy) → 19 %MSI cursor records.

use haxial_compat::appearance::POOL_OFFSET;
use haxial_compat::{HapFile, HapVersion, WidgetImageEncoding};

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

    // C: 142 records, exact pool tiling, 18 ext-block records.
    let c = hap.parts.as_ref().expect("C present");
    let mut entries: Vec<(usize, u32)> = c.populated_slots().collect();
    assert_eq!(entries.len(), 142, "built-in C record count");
    entries.sort_by_key(|&(_, o)| o);
    let mut cursor = POOL_OFFSET;
    let mut ext_count = 0;
    for (slot, off) in &entries {
        assert_eq!(*off as usize, cursor, "gap/overlap before slot {slot}");
        let p = c
            .part(*slot)
            .unwrap_or_else(|e| panic!("slot {slot}: {e}"))
            .unwrap_or_else(|| panic!("slot {slot} skipped, expected record"));
        if p.ext.is_some() {
            ext_count += 1;
        }
        cursor += p.record_len;
    }
    assert_eq!(cursor, c.data().len(), "built-in pool not exactly tiled");
    assert_eq!(ext_count, 18, "ext-block records (flags & 0x10)");

    // E: v2 %IKN directory; the one stale (out-of-range) offset is
    // skipped exactly like the legacy walker, leaving 35 records.
    let e = hap.widget_images.as_ref().expect("E present (v2)");
    match &e.encoding {
        WidgetImageEncoding::V2(recs) => {
            assert_eq!(recs.len(), 35, "36 dir entries, 1 stale offset skipped")
        }
        WidgetImageEncoding::V1(_) => panic!("built-in E is v2, not v1"),
    }

    // F: 25 %IKN records, each with exactly 2 sub-images.
    assert_eq!(hap.icons.len(), 25, "F %IKN records");
    assert!(
        hap.icons.iter().all(|r| r.images.len() == 2),
        "F records have 2 sub-images"
    );

    // G: 19 %MSI cursor records (20-entry directory, entry 0 = dummy).
    assert_eq!(hap.system_icons.len(), 19, "G %MSI cursor records");
}
