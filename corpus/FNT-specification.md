# Haxial Font File Format (.fnt)

**Status:** Recovered legacy specification  
**Verified format version:** 2  
**Reference date:** 2026-11-29

This document describes the historical Haxial bitmap font format, not a proposed modern format. It distinguishes observed corpus properties, recovered runtime behavior, and current compatibility-reader decisions.

## 1. Version history

| Version | Evidence | Status |
|---|---|---|
| 1 | No verified sample or recovered specification | Unknown; existence not established |
| 2 | 11 external fonts and four embedded fonts; AppearanceEdit 1.400 analysis | Recovered |

No v1-to-v2 changes can be established from the available evidence. Research labels such as “V1” and “V1.4” refer to research revisions, not FNT file versions.

## 2. FNT v1

No reliable binary layout, magic/version combination, or behavioral specification is available. A reader must not assume that v1 shares the v2 layout.

## 3. FNT v2

### 3.1 Conventions

- All multibyte integers described below are big-endian.
- Offsets are hexadecimal unless otherwise stated; file-relative offsets are measured from the start of `%FNT`.
- `u8`, `u16`, and `u32` denote unsigned integers of the indicated width.
- Pascal strings consist of a one-byte length followed by that many bytes. Metadata encoding is not conclusively established; preserve raw bytes. The research tool uses Latin-1 for display, not as proof of encoding.
- Glyph images are packed monochrome ink masks, not palette-indexed color images.

### 3.2 Overall layout

```text
0x000  Fixed header and metadata region (184 bytes)
0x0B8  Face slot (84 bytes; one in every verified sample)
0x10C  Face-block table (24 bytes per size variant)
       Glyph row table for first size variant (16 bytes per row)
       Packed glyph pixel pool
       Alignment padding, if needed
       Glyph row table for next size variant
       Packed glyph pixel pool
       ...
```

The research sometimes calls the initial 64 bytes the header. The compatibility parser uses `HEADER_LEN = 0xB8` for the entire prefix preceding the face slot. These are different boundary conventions, not different file versions.

### 3.3 Header and metadata

| Offset | Size | Type | Meaning |
|---|---:|---|---|
| 0x00 | 4 | bytes | Magic `25 46 4E 54` (`%FNT`) |
| 0x04 | 2 | u16 | Version = 2 |
| 0x06 | 1 | u8 | Unidentified flag; zero in all verified samples |
| 0x07 | 1 | u8 | Face-slot count; 1 in all verified samples |
| 0x08 | 4 | u32 | Total file length in bytes |
| 0x0C | 12 | bytes | Zero in verified samples; semantics unknown |
| 0x18 | variable | Pascal string | Font name |
| 0x58 | variable | Pascal string | Author |
| through 0xB7 | variable | bytes | Remaining metadata/padding; no additional verified fields |

The author offset is 0x58, not 0x38. Exact maximum string lengths and the meaning of unused metadata bytes are not established. Do not interpret zero-filled areas as available extension space without further evidence. The current reader requires the declared size to equal the actual blob length.

### 3.4 Face slot

The verified single slot starts at file offset 0xB8 and occupies 0x54 (84) bytes. Offsets in this table are relative to the slot.

| Offset | Size | Type | Meaning |
|---|---:|---|---|
| +0x00 | 11 | bytes | Zero/empty in samples; unknown |
| +0x0B | 1 | u8 | Number of size-specific face blocks |
| +0x0C | 4 | u32 | File-relative face-block table offset (0x10C in samples) |
| +0x10 | 4 | bytes | Zero in samples; unknown |
| +0x14 | variable | Pascal string | Face name; empty in samples |
| remaining | variable | bytes | Unidentified/padding |

A face slot and a face block are distinct. A slot may contain multiple size variants. Multiple top-level slots are not verified by the corpus and are rejected by the current compatibility reader.

### 3.5 Face block (size variant)

Each block occupies 0x18 (24) bytes. Block `k` starts at `table_offset + k * 24`.

| Offset | Size | Type | Meaning |
|---|---:|---|---|
| +0x00 | 1 | u8 | Ascent in pixels |
| +0x01 | 1 | u8 | Descent in pixels (1 in observed samples) |
| +0x02 | 1 | u8 | Unknown (1 in samples) |
| +0x03 | 1 | u8 | Unknown (0 in samples) |
| +0x04 | 12 | bytes | Three zero u32 fields in samples; unknown |
| +0x10 | 4 | u32 | Glyph row count D |
| +0x14 | 4 | u32 | File-relative glyph row table offset E |

The observed first row table begins immediately after the face-block table. Subsequent row tables begin at the preceding pixel-pool end rounded up to four-byte alignment. Use the stored offsets when reading; do not assume a fixed 0x1000 distance between tables.

### 3.6 Glyph row (16 bytes)

Row `i` starts at `E + i * 16`.

| Offset | Size | Type | Meaning |
|---|---:|---|---|
| +0x00 | 4 | u32 | Character key |
| +0x04 | 4 | u32 | Absolute file-relative pixel offset; 0 means no bitmap |
| +0x08 | 1 | u8 | Bitmap width |
| +0x09 | 1 | u8 | Bitmap height |
| +0x0A | 1 | byte | Horizontal draw offset |
| +0x0B | 1 | byte | Vertical draw offset |
| +0x0C | 1 | u8 | Pen advance in pixels |
| +0x0D | 3 | bytes | Zero in samples; unknown/padding |

The current Rust reader interprets the two draw offsets as `i8`. The recovered research table labels them `u8`; negative-offset behavior is not independently established here. Preserve this signedness discrepancy as an open verification item. The vertical offset is added to the legacy pen Y coordinate; do not assume modern baseline conventions without checking the caller.

### 3.7 Pixel pool

Each nonempty glyph uses a separate packed 1-bit mask. Rows are byte-aligned, with no additional per-row padding. The most significant bit represents the leftmost pixel in each byte.

```text
row_bytes = (width + 7) / 8       # integer division
byte_length = row_bytes * height
byte_offset = pool_offset + y * row_bytes + x / 8
bit_mask = 0x80 >> (x % 8)
ink = (file[byte_offset] & bit_mask) != 0
```

Example: a 5×3 glyph with rows `01110`, `10001`, `11111` is encoded as `70 88 F8` (hexadecimal). Unused trailing bits are not visible pixels.

Observed pools are densely packed in row order. There is no inline glyph bitmap, palette, grayscale coverage, or verified color-glyph encoding. A zero bitmap offset or zero dimension represents no drawable bitmap; an empty bitmap can still have a nonzero advance (e.g. space).

## 4. Legacy text behavior

### 4.1 Character lookup

The UI text pipeline decodes UTF-8 to character keys. For keys below 256, use the row index directly. For keys at or above 256, search the extended rows by their big-endian character key. All sampled row tables have keys equal to their row indices; behavior for gaps in the original search remains unverified.

The missing-glyph row is index 26 (`0x1A`), at byte offset `E + 0x1A0`. Missing characters and selected rows with zero advance fall back to that row, except U+000A (line feed) is exempt from the zero-advance substitution. The compatibility reader uses exact-match search and avoids recursive fallback.

### 4.2 Size selection

The recovered selection model chooses the first size block whose ascent is at least the requested height, otherwise the final block. This is an ascent-based selection, not a modern point-size or DPI contract.

### 4.3 Metrics and drawing

```text
line_height = ascent + descent
 draw_x = pen_x + horizontal_offset
 draw_y = pen_y + vertical_offset
 pen_x += selected_row.advance
```

Advance is independent of whether a bitmap is drawn. Spaces and the selected fallback row contribute their advance. The original text renderer uses a monochrome intermediate mask before compositing onto the destination. The file does not establish modern shaping, kerning, fractional metrics, or bidirectional layout tables.

The original executable also contains a width-fitting routine with a half-advance comparison. Its exact compatibility implementation is deferred; it is not an additional serialized FNT field.

## 5. Validation and compatibility

A safe reader should validate the magic, version, declared length, supported slot count, nonzero block count, table extents and every accessed pixel extent using checked arithmetic. Reject invalid indices and avoid interpreting unchecked offsets as pointers. The current reader validates table bounds at parse time and checks glyph bitmap extents when decoding them; successful parsing alone does not certify every bitmap.

The historical renderer checks `pool_offset + width * height` against the file size. This differs from the actual packed byte extent and may reject otherwise valid packed data. The Rust compatibility implementation uses the actual packed extent and returns no drawable glyph for invalid data rather than reproducing the historical string-abort behavior.

Corpus observations (zero fields, contiguous pools, single face slot, dense character keys) should not automatically be elevated into universal format requirements.

## 6. Verification corpus

| Group | Files | Size blocks | Glyph rows |
|---|---:|---:|---:|
| External corpus | 11 | 19 | 8530 |
| Embedded fonts | 4 | 5 | 2236 |
| Total | 15 | 24 | 10766 |

| Embedded font | File size (bytes) | Blocks | Rows |
|---|---:|---:|---:|
| Myoklonika | 15408 | 1 | 584 |
| Grand Mal | 19736 | 2 | 826 |
| Panitaka | 9708 | 1 | 413 |
| Tonik-klonik | 10344 | 1 | 413 |

These counts are from the project research and reported S3.1.2 verification, not a fresh independent corpus run for this document. The corpus has been consolidated under `corpus/` at repository root. Embedded extracts remain subject to asset-rights restrictions.

## 7. Open questions

- Whether an FNT v1 format ever existed and, if so, its layout and differences.
- Multiple top-level face slots and their exact layout/selection behavior.
- Metadata encoding, field capacities, and unidentified header bytes.
- Signedness of glyph draw offsets and exact vertical coordinate origin.
- Extended character search behavior for sparse keys in the original executable.
- Exact legacy width-fitting behavior.

## 8. Sources

- [Compatibility FNT parser](https://github.com/DaCodeChick/Haxial/blob/main/crates/haxial-compat/src/fnt/blob.rs), inspected directly.
- [Research validator](https://github.com/DaCodeChick/Haxial/blob/main/tools/research/fnt_inspect.py), inspected directly. Its introductory comments contain superseded layout descriptions; the corrected research and implementation take precedence for those points.
- Research document `21-s2-font-and-text-pipeline.md`, inspected before the corpus reorganization; its former repository path no longer resolves. The new location was not independently established for this document.
- S3.1.2 completion report supplied by the project owner.

No new format version is defined by this document.
