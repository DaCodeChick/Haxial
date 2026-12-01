# Haxial Bitmap Font Format — Version 3

**Status:** Draft for owner review · S3.1D (reconciled with the S3.1E authoring consolidation, 2026-11-30: migration tool name §13, authoring architecture pointer §14)  
**Container:** Haxial Container Format (HCF) v1  
**Extension:** `.fnt` · **Magic:** `%FNT`  
**Implementation:** `haxial-font`, using `haxial-resource`

## 1. Scope and decision status

FNT v3 is a native bitmap font format, not a replacement for OpenType. Scalable fonts remain separate font sources behind the common runtime abstraction. Legacy FNT parsing remains in `haxial-compat`.

Approved architecture: UTF-8 strings with u32 byte lengths; one family with multiple faces and strikes; face-level glyph identities and Unicode mappings; strike-level metrics, bitmaps and kerning; signed 26.6 metrics; per-glyph Mask1/2/4/8 and RGBA8; straight alpha, linear coverage, sRGB color; bitmap sharing; explicit optional missing glyph; runtime fallback; independent strike selection and scaling; optional typographic metrics; separate shaping and layout.

The exact wire layouts, numeric discriminants, table ordering, presence flags, reference constraints and canonicalization rules below are **new proposals requiring owner review**. Runtime selection tie-breaks are also proposed. No dependency, license or implementation work is authorized by this document. The HCF baseline is the supplied HCF v1 specification; its repository revision has not been independently verified.

## 2. Container and conventions

Use HCF v1 with magic `%FNT`, marker `HCF\0`, container version 1 and resource version 3. HCF defines the 64-byte header, 48-byte directory entries, 8-byte section alignment, lexicographical FourCC order, compression, checksums and unknown-section handling. Do not duplicate those structures inside FNT.

All integers are little-endian; signed integers use two's complement. Offsets in this document refer to decoded section bytes unless explicitly stated otherwise. All ranges are half-open. No implicit native struct padding is serialized. Reserved bytes MUST be zero. MUST/SHOULD/MAY describe requirements of this draft.

| FourCC | Section version | Required | Contents |
|---|---:|---|---|
| META | 1 | Yes | Family metadata |
| FACE | 1 | Yes | Face attributes and fallback IDs |
| STRK | 1 | Yes | Strike attributes and line metrics |
| CMAP | 1 | Yes | Unicode scalar mappings |
| GLYP | 1 | Yes | Strike-specific glyph records |
| KERN | 1 | No | Strike-specific pair kerning |
| DATA | 1 | Yes | Raw bitmap byte pool |

Required sections MUST carry the HCF required flag when written. Unsupported versions of schema-required sections cannot satisfy the schema, regardless of directory flags. DATA may be empty; all other required sections contain at least their defined header. KERN is omitted when empty. Unknown optional sections follow HCF preservation rules.

### 2.1 Strings

A string is `[u32 byte_length][byte_length UTF-8 bytes]`, with no terminator or padding. Zero length represents an empty string. Reject invalid UTF-8, truncated lengths and payloads. No BOM is inserted or stripped; a U+FEFF inside a string is ordinary content. Embedded U+0000 is representable and is not a delimiter. No normalization is performed. Family and face names MUST be nonempty; other metadata may be empty. The common string primitive is intended for `haxial-resource` and other modern resource schemas.

Examples: `Haxial` = `06 00 00 00 48 61 78 69 61 6C`; `é` = `02 00 00 00 C3 A9`; empty = `00 00 00 00`.

### 2.2 Fixed-point metrics

All metric fields marked F26.6 are signed i32 values representing pixels divided by 64. For example, 12 px = 768, -0.5 px = -32. Use widened checked arithmetic for accumulation and scaling. Bitmap dimensions and PPEM are integral, not fixed-point. Screen coordinates increase rightward and downward; metric bearings use positive rightward X and positive upward Y. The bitmap top-left is `(pen_x + bearing_x, baseline_y - bearing_y)`. Advance changes the pen X position. Rounding and filtering are runtime policies, not storage transformations.

## 3. META — family metadata

Exactly one family per file. Fixed prefix followed by six consecutive strings in the listed order; no trailing bytes.

| Offset | Type | Field |
|---|---|---|
| 0x00 | u32 | Default face ID |
| 0x04 | u32 | Reserved |
| 0x08 | string | Family name |
| variable | string | Author |
| variable | string | Copyright notice |
| variable | string | License text or identifier |
| variable | string | Description |
| variable | string | Font revision label |

Default face MUST exist. License metadata describes the font asset, not the toolkit license, and does not grant redistribution rights by itself. Empty optional metadata means unspecified.

## 4. FACE — face definitions

Header: u32 face count, followed by that many variable-length records sorted by face ID. Count MUST be at least one. Each record consists of the following 16-byte prefix and one string; records are contiguous without padding.

| Offset | Type | Field |
|---|---|---|
| 0x00 | u32 | Face ID |
| 0x04 | u16 | Weight (1–1000) |
| 0x06 | u16 | Width percentage (1–65535; 100 normal) |
| 0x08 | u8 | Slant: 0 normal, 1 italic, 2 oblique |
| 0x09 | u8 | Flags: bit 0 fallback present |
| 0x0A | u16 | Reserved |
| 0x0C | u32 | Fallback glyph ID (zero if absent) |
| 0x10 | string | Face name |

Face IDs are unique within the file, including zero. Unknown slants or flag bits are invalid. Names need not be unique. Each face MUST own at least one strike. Glyph IDs are local to a face; fallback ID zero is valid when the presence bit is set. A declared fallback MUST have a glyph record in every strike of its face (proposed consistency rule).

## 5. STRK — bitmap strikes

Header: u32 record count, followed by fixed 56-byte records sorted by strike ID. Strike IDs are globally unique within the file; zero is valid. Each face's (horizontal PPEM, vertical PPEM) pair MUST be unique.

| Offset | Type | Field |
|---|---|---|
| 0x00 | u32 | Strike ID |
| 0x04 | u32 | Owning face ID |
| 0x08 | u32 | Horizontal PPEM |
| 0x0C | u32 | Vertical PPEM |
| 0x10 | F26.6 | Ascent |
| 0x14 | F26.6 | Descent (positive magnitude) |
| 0x18 | F26.6 | Line gap |
| 0x1C | u32 | Optional metric flags |
| 0x20 | F26.6 | Cap height |
| 0x24 | F26.6 | X-height |
| 0x28 | F26.6 | Underline position (upward positive) |
| 0x2C | F26.6 | Underline thickness |
| 0x30 | F26.6 | Strikethrough position (upward positive) |
| 0x34 | F26.6 | Strikethrough thickness |

Flags: bit 0 cap height; bit 1 x-height; bit 2 underline pair; bit 3 strikethrough pair. All other bits zero. Absent fields MUST be zero. Present heights and thicknesses MUST be nonnegative; positions may be negative. PPEM MUST be nonzero. Ascent and descent MUST be nonnegative; line gap may be signed provided ascent + descent + line gap is positive. No requirement that every glyph fits inside the nominal line box. Exact section size is `4 + 56*count`.

## 6. CMAP — Unicode mapping

Header: u32 count; fixed 12-byte records sorted by (face ID, Unicode scalar value).

| Offset | Type | Field |
|---|---|---|
| 0x00 | u32 | Face ID |
| 0x04 | u32 | Unicode scalar value |
| 0x08 | u32 | Glyph ID |

Exact size `4 + 12*count`. Duplicate keys forbidden. Unicode scalars are 0 through 0x10FFFF excluding 0xD800–0xDFFF. No normalization, variation-sequence interpretation or multi-scalar mapping is implied. Multiple scalars may reference one glyph. Unmapped glyphs are valid. Every mapping MUST resolve to a glyph in at least one strike of the owning face; absence in a particular strike is permitted. Zero mappings are valid for a symbol-only resource. Runtime UTF-8 input is decoded into scalars before lookup; the table is not encoded as UTF-8 strings.

## 7. GLYP — glyph descriptors

Header: u32 count; fixed 48-byte records sorted by (strike ID, glyph ID). Exact size `4 + 48*count`. The strike determines the face namespace. A face-level glyph identity exists if any strike of that face contains its ID; there is no separate identity table in v3. Duplicate keys forbidden.

| Offset | Type | Field |
|---|---|---|
| 0x00 | u32 | Strike ID |
| 0x04 | u32 | Glyph ID |
| 0x08 | u32 | Bitmap width |
| 0x0C | u32 | Bitmap height |
| 0x10 | F26.6 | Horizontal bearing |
| 0x14 | F26.6 | Vertical bearing |
| 0x18 | F26.6 | Horizontal advance |
| 0x1C | u8 | Bitmap format |
| 0x1D | 3 bytes | Reserved |
| 0x20 | u64 | Offset into decoded DATA |
| 0x28 | u64 | Bitmap byte length |

| Format ID | Name | Bits/pixel |
|---:|---|---:|
| 0 | None | 0 |
| 1 | Mask1 | 1 |
| 2 | Mask2 | 2 |
| 3 | Mask4 | 4 |
| 4 | Mask8 | 8 |
| 5 | RGBA8 | 32 |

Other format IDs invalid in section version 1. None requires zero dimensions, offset and length; bearings and advance remain independent. Other formats require positive dimensions and exact computed length. Zero or negative advance is legal; it never denotes absence. A missing record is distinct from a record with no bitmap. Vertical advances and vertical writing metrics are not defined by this version.

## 8. DATA — bitmap payloads

DATA is an unstructured byte pool. No count or prefix. Glyph offsets are relative to decoded DATA, not the HCF file. For mask bit depth b, row stride = ceil(width*b/8); RGBA8 stride = width*4. Length = stride*height. All arithmetic checked before slicing or allocating. Rows top-to-bottom, pixels left-to-right, no extra row padding. Packed samples occupy high bits first; unused low bits of each row's final byte MUST be zero.

Coverage = sample/(2^b-1). Zero is transparent, maximum fully covered. Mask values are linear coverage, not sRGB grayscale. Mask rendering uses requested text color and multiplies its alpha by coverage. RGBA8 stores R,G,B,A bytes in that order, straight alpha, sRGB RGB and linear alpha; intrinsic glyph color is preserved by default. Compositing should use linear-light color arithmetic where practical; backend representation and conversion are not serialized. LCD subpixel masks are outside scope.

Example: Mask2 width 3, height 2, rows [0,1,3] and [2,3,0] encode as `1C B0`; length 2. Mask1 width 9, height 1 requires two bytes, with seven unused low bits zero in the second byte. RGBA8 1×1 opaque red = `FF 00 00 FF`.

### 8.1 Sharing and canonical packing

Exact range aliases are permitted only for identical format, dimensions and payload length. Partial overlap is forbidden. Different glyph metrics and identities may share the same range. Proposed canonical writer visits GLYP records in sorted order, appends each distinct (format, width, height, bytes) payload at its first occurrence, and reuses that offset for later identical payloads. No padding between bitmaps. Readers accept non-deduplicated identical payloads and other range orderings provided the union of referenced nonempty ranges covers DATA exactly with no gaps. Writers canonicalize known sections; opaque extension preservation follows HCF rules. Compression is HCF section-level, not per glyph.

## 9. KERN — optional pair kerning

Header: u32 count; fixed 16-byte records sorted by (strike ID, left glyph ID, right glyph ID). Exact size `4 + 16*count`.

| Offset | Type | Field |
|---|---|---|
| 0x00 | u32 | Strike ID |
| 0x04 | u32 | Left glyph ID |
| 0x08 | u32 | Right glyph ID |
| 0x0C | F26.6 | Horizontal adjustment |

Both glyph records MUST exist in that strike. Duplicate pairs invalid. Missing pair means zero adjustment; explicit zero pairs may be read but canonical writers omit them. Apply adjustment between adjacent glyphs in the same strike before positioning the second glyph. Do not apply across font fallback boundaries or double-apply if a shaping engine has already accounted for kerning. Positive and negative adjustments are valid. No class kerning, contextual positioning or substitution tables are defined.

## 10. Runtime selection and layout (non-wire contract)

A face may be selected by explicit ID or runtime style matching. The family default is used when no style is requested. Style matching algorithms are not part of the file format.

Strike selection policies: Exact requires both PPEM values to match; Nearest minimizes distance; AtLeast prefers strikes meeting or exceeding both requested axes; AtMost prefers strikes not exceeding either axis. Proposed deterministic policy: minimize Manhattan distance in PPEM, using widened arithmetic; break ties by lower strike ID. If no eligible strike exists for AtLeast/AtMost, fall back to Nearest; Exact returns unavailable. This tie-break and fallback policy is proposed, not an approved wire constraint.

Scaling is independent: None uses native metrics and bitmaps; NearestNeighbor and Linear scale metrics and bitmaps to requested PPEM. Preserve authored coverage at native resolution. For nonuniform scaling, horizontal metrics scale by X ratio, vertical metrics by Y ratio. Pixel snapping is a runtime choice. Linear filtering of color glyphs should avoid transparent-color fringes by filtering premultiplied linear values internally.

Lookup distinguishes unmapped scalar, mapped glyph unavailable in selected strike, and present glyph (including empty bitmap). Runtime fallback chain tries other font sources on either unavailable case; after exhaustion use primary face's explicit missing glyph if available, otherwise runtime missing-glyph policy. Do not recursively map fallback glyphs through CMAP. Fallback chains are not stored in FNT. A valid zero-advance glyph does not trigger fallback.

Grapheme segmentation, bidi, line breaking, shaping, alignment and font fallback are runtime responsibilities. Unicode mapping plus pair kerning does not provide complex-script shaping or combining-mark placement by itself. FNT v3 does not promise OpenType-equivalent shaping. Additional shaping sections require a future defined schema and appropriate required flags. Renderers consume resolved glyph positions, metrics and bitmap data, not Unicode mapping logic.

## 11. Validation and limits

1. Validate HCF identification, directory, versions, flags, ranges and checksums; decode known sections within HCF limits.
2. Require all six mandatory sections; validate their supported versions and exact payload extents.
3. Validate META strings and FACE records, counts, ordering, flags and default face.
4. Validate STRK records, metric flags, PPEM, unique sizes and ownership; require a strike for every face.
5. Validate GLYP keys, formats, dimensions, lengths, DATA ranges and padding; verify alias rules and complete pool coverage.
6. Validate CMAP scalar values, keys and face-local references; verify fallback presence in all strikes.
7. Validate optional KERN ordering and same-strike references.
8. Expose immutable validated resource views only after semantic validation succeeds.

Use checked multiplication, addition, ceiling division and host-index conversion. Validate counts against available bytes before allocation; variable FACE records have minimum 20 bytes each. Avoid quadratic overlap checks (sort ranges or use ordered indexing). UTF-8 validation and padding checks must be bounded by decoded payload sizes. Reject malformed input without panics or unchecked indexing. Distinguish unsupported version/codec, malformed data and configured resource-limit failures.

Proposed configurable implementation limits, not wire maxima: 1 MiB per string, 4096 faces, 65536 strikes, 4 million glyph records, 4 million mapping records, 4 million kerning records, 16384 pixels per bitmap axis, plus HCF decoded/file budgets. Limits apply before expensive work; aggregate allocation budgets are needed in addition to per-table limits. No dependency crates are selected here. Diagnostic identifiers follow the approved `FNT` namespace convention (`authoring-architecture-v1.md` §11.1, S3.1E D33).

## 12. Deterministic serialization and editing

Write exact section layouts, sorted records, zero reserved bytes, canonical DATA packing and no empty KERN section. Preserve stable IDs across edits; do not renumber automatically, especially when unknown optional sections may reference them. Preserve UTF-8 bytes without normalization. For a fixed logical resource and fixed HCF codec/checksum settings, canonical uncompressed section bytes MUST be deterministic. Compressed byte determinism additionally depends on the selected encoder and configuration; follow HCF requirements. Unknown optional sections are preserved as opaque stored bytes where possible, with warnings about unassessable dependencies. Never silently discard them. Unknown required sections prevent normal semantic editing.

## 13. Legacy migration

Legacy readers remain separate. Import FNT v2 into a mutable modern builder, then validate and serialize FNT v3. Do not reinterpret old bytes as HCF. Legacy FNT v1 is unverified. Legacy face/size naming is not assumed equivalent to modern family/style semantics: importer must document its mapping, preserve source distinctions and report ambiguous metadata. Convert legacy strings using an explicitly chosen decoding policy, not silent lossy UTF-8 replacement. Preserve 1-bit masks as Mask1, repack rows as needed, translate bearings to baseline-relative coordinates using verified legacy metrics, and convert advances to F26.6. Legacy fallback row 26 and zero-advance behavior require explicit migration decisions; do not blindly treat all zero-advance rows as missing or all as valid modern glyphs. Do not infer Unicode mappings for unknown legacy keys without evidence. Compare imported rendering and measurement against representative legacy fonts; modern fallback/selection may intentionally differ. Legacy export is not required and may be lossy. The approved one-way conversion tool is `haxial-migrate` (S3.1E, D18/D30: HAP and FNT only, batch conversion, structured reports, headless; %VUU/%MNU UI-resource migration is deferred indefinitely). Asset redistribution remains a separate rights decision.

## 14. Rust architecture

`haxial-resource`: HCF parsing/writing, checked byte access, shared UTF-8 primitive and opaque sections. `haxial-font`: modern FNT schema, validated family/face/strike/glyph views, font source abstraction, selection, fallback and measurement interfaces. `haxial-compat`: legacy format semantics and import-facing data. `haxial-fontedit`: mutable authoring model, validation and serialization through shared font APIs, operating directly on this authoritative model API through a capability-based adapter with transactional editing, session-scoped authoring identities, native bitmap preservation (Mask1/2/4/8, RGBA32 — no normalization), and isolated preview contexts (S3.1E, `authoring-architecture-v1.md` §3, §4, §5, §8, §10; D17–D25). Rendering backends consume resolved bitmap views and positions; no backend-specific types in the file schema.

Borrow validated UTF-8 and uncompressed bitmap bytes when possible; compressed sections require owned decoded storage. Do not cast arbitrary byte slices to native structs. Keep immutable runtime views separate from mutable editor builders. No new dependency or crate implementation is authorized merely by this specification.

## 15. Conformance tests

- Minimal valid family with one face, one strike, one mapped glyph; empty DATA with a valid space glyph.
- Multiple faces sharing numeric glyph IDs without namespace collision; multiple strikes with differing metrics and missing glyphs.
- UTF-8 multibyte names, empty metadata, invalid/truncated strings, embedded NUL; supplementary-plane mapping and invalid surrogate rejection.
- All bitmap formats, odd widths, row padding bits, transparent/full coverage, straight RGBA, exact aliases, partial overlaps and out-of-range offsets.
- Negative bearings/advances, zero-advance combining glyph, blank glyph, fallback ID zero and absent fallback; signed fractional metrics.
- Optional metric flags and absent-field zero rules; duplicate PPEM, dangling references, duplicate keys, wrong sort order and invalid enum values.
- Kerning positive/negative/absent pairs, invalid cross-strike references; fallback and strike selection policy tests.
- HCF unknown sections, unsupported required section version, checksum failures, compressed DATA, truncation, integer overflow and resource budgets.
- Deterministic known-section round trips, unknown optional section preservation, legacy import parity and backend-independent coverage tests.

## 16. Review checklist

Owner review requested for section record layouts and counts; META fields; face/strike ID rules; numeric enum and flag values; fallback availability constraint; fixed-point sign conventions; canonical DATA sharing and coverage rules; optional metric validation; selection tie-breaks; resource limits; migration policy. These are proposed refinements of the approved architecture, not claims of prior approval. No repository changes or implementation tests have been performed for this draft.
