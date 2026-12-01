# Haxial Container Format — Version 1

**Status:** Draft for owner review  
**Architecture milestone:** S3.1D  
**Implementation:** Proposed `haxial-resource` crate

## 1. Scope and decision status

HCF is a common binary serialization architecture, not a new standalone resource file type. FNT and HAP retain their extensions, magic identifiers and independent resource schemas. Future resource types may adopt HCF without modifying its fundamental structure.

The owner has approved the shared container, dedicated crate, existing extensions and magic, independent versioning, FourCC sections, little-endian encoding, unsigned 64-bit offsets and lengths, consistent alignment, optional compression and checksums, required/optional section handling, deterministic serialization and borrowed access where practical. Legacy readers remain in `haxial-compat`.

The exact layouts, version discriminator, alignment, codec and checksum selections, duplicate policy and resource limits below are **proposed for review**, not previously approved details. No dependency crate is authorized by this specification.

## 2. Conventions

All multibyte integers are unsigned little-endian unless explicitly stated otherwise. Offsets are absolute from the beginning of the container. Sizes are byte counts. FourCC values are four literal ASCII bytes, not endian-dependent integer constants. Ranges are half-open. `align8(n)` rounds up to the next multiple of eight using checked arithmetic.

The terms MUST, SHOULD and MAY describe requirements of this draft. Unknown reserved fields MUST be zero in v1. No native Rust struct layout, pointer, `usize`, enum layout or implicit padding is serialized.

## 3. Identification and versioning

| Extension | Magic bytes | Initial modern resource version |
|---|---|---:|
| `.fnt` | `%FNT` | 3 |
| `.hap` | `%HAP` | 3 |

Legacy FNT and HAP use a big-endian version at offset 4. HCF uses the literal marker `HCF\0` (48 43 46 00 hexadecimal) at offset 4, followed by independent little-endian version fields. This deliberately avoids interpreting legacy version bytes as modern versions.

Dispatch MUST examine magic and marker before choosing a parser. A recognized HCF marker with an unsupported version MUST NOT fall back to a legacy parser. Legacy HAP v1/v2 and FNT v2 are handled by `haxial-compat`. FNT v1 remains unverified.

Three independent version levels exist:

- Container version: structural encoding and generic interpretation.
- Resource version: the resource-specific schema and required section set.
- Section version: the payload schema for a particular FourCC.

An unsupported container or resource version is an error. An unsupported section version is treated as unknown, subject to its required flag. Resource schemas define which combinations of section versions are valid.

## 4. File header

Fixed size: **64 bytes (0x40)**.

| Offset | Size | Type | Field | v1 requirement |
|---|---:|---|---|---|
| 0x00 | 4 | bytes | Magic | Resource-specific |
| 0x04 | 4 | bytes | Marker | `HCF\0` |
| 0x08 | 2 | u16 | Container version | 1 |
| 0x0A | 2 | u16 | Resource version | Nonzero; schema-defined |
| 0x0C | 2 | u16 | Header size | 64 |
| 0x0E | 2 | u16 | Directory entry size | 48 |
| 0x10 | 8 | u64 | File size | Exact physical byte length |
| 0x18 | 8 | u64 | Directory offset | 64 |
| 0x20 | 4 | u32 | Section count | Number of entries |
| 0x24 | 4 | u32 | Header flags | 0 |
| 0x28 | 24 | bytes | Reserved | All zero |

The directory immediately follows the header. Header and entry sizes are explicit to support future container revisions; v1 readers MUST reject other values rather than assume compatibility.

## 5. Section directory

Each entry is **48 bytes (0x30)**. The directory length is `section_count * 48`.

| Offset | Size | Type | Field |
|---|---:|---|---|
| 0x00 | 4 | bytes | Section FourCC |
| 0x04 | 2 | u16 | Section version (nonzero) |
| 0x06 | 2 | u16 | Section flags |
| 0x08 | 2 | u16 | Compression identifier |
| 0x0A | 2 | u16 | Checksum identifier |
| 0x0C | 4 | u32 | Reserved (zero) |
| 0x10 | 8 | u64 | Stored payload offset |
| 0x18 | 8 | u64 | Stored payload length |
| 0x20 | 8 | u64 | Decoded payload length |
| 0x28 | 8 | u64 | Checksum value |

### 5.1 Identifiers and uniqueness

FourCCs consist of four printable ASCII bytes (0x20–0x7E). Standard section identifiers SHOULD use uppercase letters and digits. Identifiers are case-sensitive. Each FourCC MUST occur at most once; repeated objects belong inside a section's own record table. The resource schema determines the meaning of each identifier. No global meaning is implied by a FourCC alone.

### 5.2 Flags

| Mask | Meaning |
|---|---|
| 0x0001 | Required: reader must understand the section to consume the resource correctly |
| 0xFFFE | Reserved; zero in v1 |

Compression and checksum are encoded selectors, not flag sets. The required bit does not replace schema validation: a schema-required section must exist even if its directory flag is clear; writers MUST set the bit for such sections.

## 6. Physical layout

```
[64-byte header]
[48-byte directory entry × N]
[zero alignment padding, if needed]
[section payload 0]
[zero alignment padding]
[section payload 1]
...
```

Directory entries and physical payloads MUST be ordered lexicographically by the four raw FourCC bytes. First payload begins at `align8(64 + 48*N)`. Each subsequent payload begins at `align8(previous_offset + previous_stored_length)`. Padding MUST be zero. No trailing padding follows the final payload; declared file size equals its end. For zero sections, file size is 64.

Zero-length sections are permitted only where their resource schema permits them. They still have directory entries and canonical offsets; multiple empty ranges may share an offset. Nonempty ranges MUST NOT overlap. No unreferenced gaps, aliases, or payloads inside the header/directory are allowed.

Example: two uncompressed sections `DATA` (13 bytes) and `META` (20 bytes): directory ends at 160; DATA occupies [160,173); three zero padding bytes; META occupies [176,196); file size 196.

## 7. Compression

| Identifier | Algorithm | Status |
|---:|---|---|
| 0 | None | Mandatory reader/writer support |
| 1 | Zstandard, one standard frame | Proposed optional codec |
| 2–65535 | Unassigned | Not supported by v1 baseline |

For identifier 0, stored and decoded lengths MUST match. For identifier 1, the payload is exactly one standard Zstandard frame, with no external dictionary, concatenated frames, skippable frames or trailing bytes. Decoded output MUST equal the declared decoded length. Readers MUST enforce decoded size and decoder window limits before or during decompression. Compression applies to the entire section, not its directory entry or padding.

A baseline writer may emit only uncompressed sections. An unsupported codec on a required section is an error; an optional section may remain opaque. Codec library selection and dependency approval are separate implementation decisions. Compression is not encryption.

## 8. Integrity checks

| Identifier | Algorithm |
|---:|---|
| 0 | None; checksum value MUST be zero |
| 1 | CRC-32C (Castagnoli) |
| 2–65535 | Unassigned |

CRC-32C uses reflected polynomial 0x82F63B78, initial value 0xFFFFFFFF, final XOR 0xFFFFFFFF. Test vector ASCII `123456789` yields 0xE3069283. Store the result in the low 32 bits of the u64 checksum field; high 32 bits MUST be zero.

Coverage is exactly the stored payload bytes, including compressed bytes when applicable, excluding padding and directory fields. Verify before decompression. A known checksum mismatch is an error even for an optional section. An unknown checksum algorithm on a required section is an error; optional sections may be preserved as opaque and reported unverified. CRC is accidental-corruption detection, not authentication; it does not protect header or directory fields.

## 9. Unknown sections and editing

Readers MUST reject unknown required FourCCs, unsupported required section versions, and required sections whose codec or checksum cannot be processed. Unknown optional sections MAY be skipped at runtime. Editors SHOULD preserve their FourCC, version, flags, codec, checksum identifier/value, decoded length and exact stored bytes. Recompute offsets on serialization; do not recompress opaque payloads.

Preservation does not guarantee semantic validity after editing known sections: unknown sections may refer to modified resources. Editors MUST warn when such dependencies cannot be assessed and offer a lossless unchanged save or explicit user-approved removal where appropriate. Never silently discard unknown sections. An unknown required section prevents normal semantic editing; raw archival copying is distinct from editing.

Unknown header flags or reserved section flag bits are structural incompatibilities, not optional payload extensions, and MUST be rejected in v1.

## 10. Validation and resource limits

Validation proceeds in layers:

1. Identify resource magic and HCF marker; check supported versions.
2. Check fixed header, file length, flags and reserved fields.
3. Compute directory extent with checked arithmetic; validate against input length and configured limits before allocating.
4. Validate entry uniqueness, ordering, offsets, lengths, alignment, padding and exact file coverage.
5. Resolve section capabilities and verify supported checksums.
6. Decode supported sections on demand within configured limits.
7. Apply resource-specific required-section, record, reference and semantic validation.

Every u64-to-host-index conversion MUST be checked. No untrusted offset, count or length may cause integer wrap, unchecked indexing, unbounded allocation or panic. A reader may reject a structurally valid resource exceeding its configured limits; report that distinctly from corruption.

Proposed configurable implementation defaults (not wire-format limits):

| Limit | Default |
|---|---:|
| File length | 1 GiB |
| Section count | 4096 |
| Decoded length per section | 256 MiB |
| Aggregate declared decoded lengths | 1 GiB |
| Zstandard decoder window | 64 MiB |

Apply aggregate limits with checked arithmetic, including opaque sections. Resource schemas impose additional limits on record counts, dimensions, recursion and reference graphs. No universal compression-ratio limit is needed if absolute output and window limits are enforced. Streaming implementations may choose different explicit limits. Diagnostic identifiers follow the approved `HCF` namespace convention (`authoring-architecture-v1.md` §11.1, S3.1E D33).

## 11. Deterministic serialization

For identical section descriptors and stored payload bytes, serialization MUST produce identical container bytes: canonical FourCC order, fixed header and entry sizes, canonical offsets, zero padding and reserved fields, and exact file size. No implicit timestamps, random identifiers or platform-dependent ordering.

Resource schemas separately define deterministic payload serialization. Compression output can vary across codec versions/settings; byte-for-byte reproducibility from identical decoded resources requires a pinned encoder and settings, or uncompressed output. The baseline deterministic writer SHOULD default to no compression. Checksums are computed from the final stored bytes.

## 12. Rust architecture

`haxial-resource` owns generic container parsing, writing, structural validation, section lookup, integrity and codec dispatch. It MUST NOT depend on font, appearance, widget or platform types. `haxial-font` and the appearance-owning crate depend on it and define their own schemas. `haxial-compat` retains legacy parsing; conversion is a separate semantic operation, not a container rewrite.

Suggested conceptual API (names not frozen):

- `Container<'a>`: validated borrowed directory and stored payload access.
- `Section<'a>`: immutable descriptor and stored byte slice.
- `DecodeLimits`: explicit resource budget.
- `ContainerBuilder`: checked construction and canonical serialization.
- `ContainerError`: structured errors using `thiserror`.

Uncompressed payloads can be borrowed directly; compressed payloads require owned decoded storage (for example `Cow<'a, [u8]>`). Zero-copy does not authorize unsafe struct casts. Use explicit endian conversion. Use `bitflags` for independent flags where appropriate, not codec/version selectors. Rust 1.100+, edition 2024, workspace resolver 3; safe Rust. Any additional direct dependency requires owner approval under the established dependency policy.

## 13. Resource schema boundary

FNT v3 and HAP v3 will each define their own required/optional sections, payload record layouts, string encoding, resource identifiers, cross-reference rules, section-version compatibility and semantic limits. Candidate FourCCs such as `META`, `FACE`, `STRK`, `CMAP`, `GLYP`, `COLR`, `IMAG`, `BRSH` and `STYL` are not assigned by HCF v1. No font or appearance semantics are implied by this container.

In addition to FNT and HAP resource files, the HCF contract is used for the **versioned structured clipboard payload** approved in S3.1E (`haxial_ui::clipboard` — `authoring-architecture-v1.md` §7; D22). That payload follows HCF conventions (FourCC sections, little-endian, versioned sections, canonical ordering, deterministic serialization) and compatibility is additive and versioned. It is not a resource file type: it acquires no file extension, no resource magic, and no section identifiers with global meaning. Its exact container framing is an open encoding detail.

## 14. Conformance tests

Before implementation sign-off, test golden byte fixtures for both resource magics, empty containers, zero-length sections, alignment boundaries, deterministic output, checksum test vectors, supported compression, unknown optional preservation, unknown required rejection, unsupported versions, duplicate FourCCs, noncanonical ordering, overlapping ranges, nonzero padding, truncated headers/directories/payloads, integer overflow, host-index conversion failure, mismatched decoded lengths, resource-budget exhaustion and corrupt compressed streams. Test legacy dispatch separately. Verify round trips and run debug/release tests, formatting, Clippy and rustdoc checks.

## 15. Review checklist

The following details are newly proposed and require owner review before implementation:

- HCF marker and 64-byte header / 48-byte directory entry layouts.
- Eight-byte alignment, sorted unique FourCCs, exact tiling and no final padding.
- Zstandard identifier 1, optional codec support, CRC-32C identifier 1 over stored bytes.
- Unknown optional section preservation and editing safeguards.
- Configurable default limits and deterministic compression qualification.
- Initial resource version 3 for both FNT and HAP.

No implementation, dependency addition, repository mutation or final FNT/HAP schema is authorized by this draft alone.
