# Haxial Appearance File Format (`.hap`)

Recovered legacy specification — versions 1 and 2

## 1. Scope and conventions

This document describes the historical Haxial appearance container, not a proposed modern format. Evidence comes from the 111 external v1 appearances, the embedded v2 appearance in AppearanceEdit 1.400, recovered executable behavior, and the current `haxial-compat` implementation. Corpus material is now organized under `corpus/` at repository root. No new binary analysis was performed for this document.

Offsets are hexadecimal and relative to the enclosing structure unless otherwise stated. `u8`, `u16BE`, and `u32BE` denote unsigned integers of the indicated width; BE means big-endian. Byte ranges are half-open. FourCCs are literal ASCII bytes. Unknown fields must not be assigned invented meanings. Observed corpus invariants are distinguished from reader policy.

## 2. HAP version 1

### 2.1 Container header

The header occupies 0x88 (136) bytes.

| Offset | Size | Type | Meaning |
|---|---:|---|---|
| 0x00 | 4 | ASCII | `%HAP` (25 48 41 50) |
| 0x04 | 2 | u16BE | Version = 1 |
| 0x06 | 2 | bytes | Reserved/unknown |
| 0x08 | 4 | u32BE | Opaque value; preserve |
| 0x0C | 1 | u8 | Editor option nibbles; low nibble associated with dark-mode option in tool usage |
| 0x0D | 31 | bytes | Unspecified header fields |
| 0x2C | 4 | u32BE | Metadata (A) offset, 0x88 |
| 0x30 | 4 | u32BE | A length |
| 0x34 | 4 | u32BE | Appearance parts (C) offset |
| 0x38 | 4 | u32BE | C length |
| 0x3C | 4 | u32BE | Colors (D) offset |
| 0x40 | 4 | u32BE | D length |
| 0x44 | 4 | u32BE | Widget images (E) offset |
| 0x48 | 4 | u32BE | E length |
| 0x4C | 4 | u32BE | Icons (F) offset |
| 0x50 | 4 | u32BE | F length |
| 0x54 | 4 | u32BE | System icons (G) offset |
| 0x58 | 4 | u32BE | G length |
| 0x5C | 32 | bytes | Unspecified header fields |
| 0x7C | 1 | u8 | C validity, 1 |
| 0x7D | 1 | u8 | D validity, 1 |
| 0x7E | 1 | u8 | D encoding, 1 for legacy table |
| 0x7F | 1 | u8 | E encoding, 1 for legacy table |
| 0x80 | 1 | u8 | F validity, 0 or 1 |
| 0x81 | 1 | u8 | G validity, 0 or 1 |
| 0x82 | 6 | bytes | Unspecified header fields |

All section offsets in this header are file-relative. A is mandatory in the current parser. Nonempty regions occupy contiguous ranges in order A, C, D, E, F, G, beginning at 0x88 and ending at EOF. No separate B region is identified in this directory. Zero length means absent; its offset is ignored. The current corpus remeasurement found 153 stale absent-section offsets in 82/111 files, superseding an earlier 11-file claim. F and G are absent in observed external v1 files. The reader selects D/E encodings by their individual flag bytes rather than solely by container version.

### 2.2 Metadata (A)

| Offset | Size | Meaning |
|---|---:|---|
| 0x00 | 0x22 | Opaque metadata prefix |
| 0x22 | 4 | Four individual u8 resource lengths |
| 0x26 | 0x0E | Remaining opaque prefix |
| 0x34 | variable | Four consecutive resource byte strings in declared order |
| after strings | variable | Permitted trailing padding/slack |

Resource boundaries are determined by the four lengths, not by searching for terminators. The current parser retains the prefix and raw resource bytes; their complete semantic mapping and text encoding are not established here. Do not assume UTF-8 merely because the legacy UI text pipeline supports it.

### 2.3 Appearance parts (C)

| Offset | Size | Meaning |
|---|---:|---|
| 0x000 | 0x40 | Opaque preamble, observed zero |
| 0x040 | 0x800 | 512 × u32BE part offsets |
| 0x840 | variable | Part record pool |

Offsets are C-section-relative, not pool-relative. Zero denotes an empty slot. The first record begins at 0x840 in the observed corpus. Records tile the pool without gaps in verified samples. Part IDs are historical numeric widget/state bindings; 512 is capacity, not number of used resources. The embedded appearance has 142 populated slots. Missing parts may fall back to the built-in appearance. The complete widget binding ledger is a separate research concern.

#### Part base header (20 bytes)

| Offset | Size | Type | Meaning |
|---|---:|---|---|
| 0x00 | 2 | u16BE | Width W |
| 0x02 | 2 | u16BE | Height H |
| 0x04 | 1 | u8 | Raw flags/mode |
| 0x05 | 1 | u8 | Indexed bits per pixel: 1, 2, 4, 8 |
| 0x06 | 1 | u8 | Palette count minus one |
| 0x07 | 1 | u8 | Transparent palette index when bit 0 active |
| 0x08 | 4 | bytes | Clear/fill color `[00][RR][GG][BB]` |
| 0x0C | 4 | u8[4] | Nine-slice caps L,T,R,B |
| 0x10 | 4 | u8[4] | Margins L,T,R,B |

Payload follows the header: optional extension (see v2), palette, primary pixel plane, optional secondary plane. The extension flag is not observed in external v1 parts; the common reader supports it regardless of container version.

#### Indexed bitmap storage

Palette entries occupy four bytes each, `[00][RR][GG][BB]`. Count = stored count + 1. Pixel indices are packed MSB-first (high nibble first for 4bpp), row-major. The current corpus-tested reader uses:

```
packed = ceil(W * bpp / 8)
stride = (packed + 3) & ~3
primary_bytes = stride * H
palette_bytes = 4 * (palette_count_minus_one + 1)
```

For example, a 9×3 4bpp image has 5 packed bytes per row, 8 aligned bytes per row, and 24 primary bytes. Historical rendering notes also describe byte-rounded stride without four-byte alignment; that description must not replace the current serialized-record formula without reconciliation. Runtime surfaces and file payloads need not have identical stride.

#### Flags and secondary plane

C uses `flags & 0x0F` as an encoded mode: 0 = none, 1 = transparency/tiled marker with no additional plane bytes, 2/4/8 = secondary plane at that bpp. Other mode values are rejected by the current decoder. Bit 4 (0x10) adds a 12-byte extension. Bits 5–7 are unidentified. These are not a uniform set of independent Boolean flags.

For modes 2/4/8 the current reader computes an additional full-height aligned plane. No verified real C record exercises these modes; historical Python oracles disagree (one row versus full height). Treat this as reader policy pending evidence, not a corpus-proven wire invariant.

```
record_bytes = 20 + extension_bytes + palette_bytes
             + primary_bytes + secondary_bytes
```

The current reader rejects unsupported indexed format bytes. Historical 24-bit raw-blit surfaces are not evidence of a supported 24bpp indexed C record.

#### Rendering semantics

Nine-slice caps partition the source into corners, edges and center. Recovered paths copy corners, repeat or stretch edge regions, and fill or stretch the center according to the renderer. Margins are distinct from caps. Bit 0 activates the legacy tiled/transparency path. Legacy blending conventions must not be silently substituted with modern RGBA semantics. Exact widget-specific rendering and degenerate geometry are outside the binary layout specification.

### 2.4 Color table (D), encoding 1

The legacy table contains 204 four-byte color words (816 bytes, 0x330). The runtime uses a permutation/mapping rather than treating all words as the 54 direct v2 semantic roles. The current parser reads little-endian u32 words and retains their raw values; it accepts at least 204 words and decodes additional complete words if present. Do not infer a mapping from array index alone.

**Color-order caveat:** historical notes describe `[00][RR][GG][BB]` color bytes, whereas the current D reader describes LE `0x00BBGGRR` GDI words. These descriptions are not equivalent for the same byte sequence. Preserve raw bytes and consult the color conversion implementation and original consumer before writing a canonical color encoder. C palettes and fill words use their separately documented byte layout.

### 2.5 Widget image table (E), encoding 1

The fixed table is 192 × 16 bytes = 0xC00 bytes, followed by bitmap records.

| Row offset | Size | Meaning |
|---|---:|---|
| 0x00 | 4 | u32BE first (normal) image offset |
| 0x04 | 4 | u32BE second (alternate) image offset |
| 0x08 | 8 | Reserved/unknown |

Offsets are E-section-relative; zero means absent. Nonzero offsets must be at least 0xC00 and resolve to a complete record. The bitmap header is shorter than a C part:

| Offset | Size | Meaning |
|---|---:|---|
| 0x00 | 2 | Width, u16BE |
| 0x02 | 2 | Height, u16BE |
| 0x04 | 1 | Flags; bit 0 enables transparent index |
| 0x05 | 1 | Indexed bpp (1/2/4/8) |
| 0x06 | 1 | Palette count minus one |
| 0x07 | 1 | Transparent index |
| 0x08 | variable | Palette, then aligned primary pixel rows |

Record length = 8 + palette bytes + aligned stride × H. The current E v1 decoder does not consume an extension or secondary plane. It does not interpret other flag bits. Do not reuse the C header layout for E v1 records.

## 3. HAP version 2

### 3.1 Container and shared structures

The header remains 0x88 bytes with version field 2. The same section directory, region ordering, metadata prefix, C part directory and indexed bitmap base header apply. The embedded v2 sample uses flags `01 01 02 02 01 01` at 0x7C. D and E use encoding 2, and F/G are present. This is the observed profile, not proof that every possible v2 file must have all sections.

### 3.2 Extended appearance parts

When C flags contain 0x10, a 12-byte extension follows the base header, moving the palette start from 0x14 to 0x20.

| Record offset | Size | Current parser interpretation |
|---|---:|---|
| 0x14 | 1 | Extension mode |
| 0x15 | 3 | Gradient A, BGR |
| 0x18 | 1 | Padding/opaque byte |
| 0x19 | 3 | Gradient B, BGR |
| 0x1C | 4 | Content insets L,T,R,B |

**Unresolved discrepancy:** the historical rendering research instead places gradient B at 0x18–0x1A and padding at 0x1B. The current parser reads the table above. Historical research also identifies horizontal/vertical gradient modes, but the parser retains the raw mode and its comments do not establish a complete mode mapping. Eighteen embedded C parts have extensions; no external C parts do. A writer or renderer must reconcile these differences against raw samples and executable consumers before treating the color/mode interpretation as final.

### 3.3 Color table (D), encoding 2

54 direct color words occupy the first 216 bytes (0xD8). Any remaining bytes are retained as an opaque extended color dictionary by the current parser. The embedded sample has 54 roles. The color byte-order caveat in §2.4 applies. Role names and the exact legacy v1 permutation should be recovered from the color-role ledger rather than invented.

### 3.4 Common named-record directory (E/F/G)

| Offset | Size | Meaning |
|---|---:|---|
| 0x00 | 4 | u32BE declared count N |
| 0x04 | 4 × N | u32BE section-relative record offsets |
| following directory | variable | Record payloads |

Current reader clamps count to `min(N, floor(section_length/4)-1)` and skips zero or out-of-range offsets. Resolvable records with malformed content fail decoding. This permissiveness is compatibility behavior, not a recommendation for newly authored files. Record payload bounds are checked against the containing section remainder where exact record extents are unknown.

### 3.5 Widget images (E), encoding 2

E replaces the fixed v1 table with the common directory and `%IKN` records. The embedded directory has 36 entries, of which 35 resolve and one is skipped. The record layout is shared with F.

### 3.6 Icons (F) and `%IKN` version 1

F contains the common directory of named icon records. The embedded probe reports 25 decoded `%IKN` records; earlier research describes a dummy directory entry and 24 named records, so distinguish decoded-record count from named-resource count until reconciled.

| Record offset | Size | Meaning |
|---|---:|---|
| 0x00 | 4 | ASCII `%IKN` |
| 0x04 | 2 | u16BE record version = 1 |
| 0x06 | 1 | Path length N |
| 0x07 | 1 | Image count M |
| 0x08 | N | Raw path bytes, may be empty |
| 0x08 + N | 0–3 | Padding to four-byte boundary |
| 0x08 + align4(N) | 12 × M | Image sub-record headers |
| following table | variable | Payload area |

Each image sub-record:

| Offset | Size | Meaning |
|---|---:|---|
| 0x00 | 2 | Width, u16BE |
| 0x02 | 2 | Height, u16BE |
| 0x04 | 1 | Flags; low five bits select secondary mode |
| 0x05 | 1 | Main indexed bpp |
| 0x06 | 1 | Palette count minus one |
| 0x07 | 1 | Unknown |
| 0x08 | 4 | u32BE payload offset relative to `%IKN` record start |

Payload = palette + aligned primary rows + optional secondary rows. Modes 0/1 carry no extra bytes; 2/4/8 select a full-height secondary plane in the current reader. Other low-five-bit values are invalid. Unlike C, bit 4 is part of the mode field, not an extension indicator. Upper bits remain unidentified. The current reader requires dimensions 1 through 0x3FFF. No real secondary-plane sample establishes all semantics. The payload offset is not a length. One embedded E record reaches into a neighboring record's range, so the reader uses section-remainder bounds rather than assuming the next directory offset is a hard boundary.

### 3.7 System icons/cursors (G) and `%MSI` version 1

G contains the common directory of system icon records. The embedded sample has 20 directory entries, including a zero dummy, yielding 19 records.

| Record offset | Size | Meaning |
|---|---:|---|
| 0x00 | 4 | ASCII `%MSI` |
| 0x04 | 2 | u16BE record version = 1 |
| 0x06 | 1 | Width W |
| 0x07 | 1 | Height H |
| 0x08 | 4 | Reserved, observed zero |
| 0x0C | 1 | Minimum width |
| 0x0D | 1 | Minimum height |
| 0x0E | 1 | Format: 2, 8, or 0x20 |
| 0x0F | 1 | Palette count minus one (indexed only) |
| 0x10 | variable | Palette if indexed, then pixels |

W and H must strictly exceed their respective minimum fields in the current reader. Indexed formats require at least two palette entries. Format 0x20 has no palette and is retained as raw 32-bit pixels (called ARGB32 in the implementation; exact byte/channel and alpha semantics require renderer evidence).

| Format | Row stride in bytes |
|---|---|
| 2bpp | `((W + 15) & ~15) >> 2` |
| 8bpp | `(W + 3) & ~3` |
| 32bpp | `W * 4` |

Record length = 16 + palette bytes + stride × H. Legacy 2bpp cursor masks can encode AND/XOR behavior (black, white, unchanged, invert); they must not be treated as ordinary alpha coverage without considering the cursor renderer. The complete hotspot and platform conversion semantics are not established by the current parser.

## 4. Version changes

| Feature | Version 1 (observed) | Version 2 (observed) |
|---|---|---|
| Magic/header size | `%HAP`, 0x88 | Unchanged |
| Version field | 1 | 2 |
| Metadata | A prefix + four resources | Same reader |
| C directory | 512 slots | Same |
| C base record | 20 bytes | Same |
| C extension | Not observed externally | 18 extended records in embedded sample |
| D encoding | 1: 204-word permutation table | 2: 54 direct words, optional opaque tail |
| E encoding | 1: 192 × 16-byte fixed table | 2: variable directory of `%IKN` records |
| F icons | Absent in observed corpus | Named `%IKN` records |
| G system icons | Absent in observed corpus | `%MSI` records |
| Record versioning | Legacy bitmap records | `%IKN` and `%MSI` independently versioned at 1 |

The evidence establishes differences between observed profiles, not the original release chronology or a formal guarantee that every feature first appeared in v2. The parser supports encoding flags independently of the container version.

## 5. Validation and compatibility

Use checked arithmetic for all offsets, lengths, counts and strides. Reject truncated headers, unsupported container versions, invalid required flags, noncontiguous nonempty top-level regions, and regions beyond EOF. Ignore stale offsets of absent sections. Validate metadata resource lengths, bitmap dimensions, palette extents, pixel extents and record-specific mode values. Preserve unknown bytes when round-tripping. Do not assume that parsing a C section validates every part: the current borrowed view decodes individual parts on demand. C slot lookup distinguishes missing/out-of-window targets from malformed content; consult `AppearanceParts::part` for exact error/skip policy. Corpus tiling checks are separate from basic parsing. For authoring, avoid stale offsets, ambiguous overlaps and invalid directory targets even if historical readers tolerate them.

## 6. Verification record

Reported S3.1.2 verification: 111/111 external files parsed; 38 C-bearing files, 4101 external parts, zero pool gaps, zero external extended parts. The corpus includes 71 color-only appearances and two E-bearing appearances without C. Embedded v2: 142 C parts, 18 extensions, 36 E entries/35 resolved, 25 decoded F records and 19 G records. The embedded probe is gated by `HAXIAL_BUILTIN_V2`; original assets are not redistributed by this specification. These are prior project verification results, not tests independently rerun for this document.

## 7. Sources and outstanding questions

Current repository implementation (inspected for this document):

- [hap.rs](https://github.com/DaCodeChick/Haxial/blob/main/crates/haxial-compat/src/hap.rs)
- [appearance.rs](https://github.com/DaCodeChick/Haxial/blob/main/crates/haxial-compat/src/appearance.rs)
- [bitmap.rs](https://github.com/DaCodeChick/Haxial/blob/main/crates/haxial-compat/src/bitmap.rs)
- [widget_images.rs](https://github.com/DaCodeChick/Haxial/blob/main/crates/haxial-compat/src/widget_images.rs)
- [icons.rs](https://github.com/DaCodeChick/Haxial/blob/main/crates/haxial-compat/src/icons.rs)
- [system_icons.rs](https://github.com/DaCodeChick/Haxial/blob/main/crates/haxial-compat/src/system_icons.rs)

Historical research inspected previously: documents 04 (HAP format), 20 (appearance lifecycle/resources), 22 (C-blob rendering), 24 (part map/widget states), and 28 (Win32 integration). Research paths may have changed during repository reorganization; document numbers identify the original research rather than asserting current paths.

Open items include full metadata/header semantics (including exact scale field offsets), v1 color permutation and D byte-order reconciliation, gradient extension byte ordering and mode mapping, secondary-plane extent/semantics, F directory dummy handling, exact `%MSI` channel/hotspot semantics, and unidentified widget part bindings. The SLDR thumb formula remains a separate unresolved rendering issue. No proposed HAP v3 features are included.
