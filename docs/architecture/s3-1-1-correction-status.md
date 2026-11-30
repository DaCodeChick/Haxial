# S3.1.1 — Correction milestone: status and evidence

Status: **implemented and verified locally on 2026-11-29; NOT committed —
awaiting owner review** (owner directive: review before commit). Supersedes
portions of `s3-1-foundation-status.md` (that file keeps S3.1 history; this
file records what changed and why). Companion: `rust-workspace.md` (crate
map updated in the same pass).

## 1. Why this milestone exists

The owner review of the S3.1 closure (commit `739b501`) identified
architectural, naming, API, dependency, and toolchain defects. S3.1.1
corrects them without adding platform/rendering/widget functionality, and
without introducing a modern font format, Win32 code, editors, or future
crate scaffolding.

## 2. Structural changes vs S3.1

| Area | S3.1 (superseded) | S3.1.1 (current) |
|---|---|---|
| Crates | `haxial-core`, `haxial-compat`, `haxial-font` | `haxial-core`, `haxial-compat` only. Legacy `.fnt` decoding lives in `haxial-compat::fnt` (D4 scope: `.fnt` is a *legacy format*). `haxial-font` remains reserved for the modern font model (D11) and is **not scaffolded**. |
| Toolchain | edition 2021, `rust-version = "1.88"` | **edition 2024, resolver 3, `rust-version = "1.100"`** (owner requirement 2026-11-29), verified on installed toolchain cargo/rustc **1.100.0** (aarch64-apple-darwin). The 1.88 "API floor" was itself an invented constraint; removed. |
| Dependencies | (none external originally, then per-crate) | Single external direct dependency: `thiserror = "2"` (workspace dep; auto-approved class per role spec). `bitflags` deliberately **not** added — no verified independent bit-flag set exists (the encoded secondary-plane/mode fields are mutually-exclusive encodings → enums). |
| Lints | per-crate | Workspace `[workspace.lints]`: `unsafe_code = "forbid"`, `clippy::all = warn`, applied by both members. Zero unsafe, zero clippy warnings. |
| `ByteReader` | `haxial-core::bytes` (zero consumers) | **Deleted**, not moved (decision D-a). |
| Pixel model | core `BitmapImage` + engine-level `Pixel` enum idea | `BitmapData` in `haxial-compat::bitmap` (format decoders live with the format). No engine `Pixel` enum (D-b). |
| Error type | several per-module errors | One `haxial_compat::Error` (thiserror derive, single module tree); core keeps a small `CoordinateOverflow` for geometry `TryFrom`. `#[error(transparent)]` forwarding verified empirically (D-u). |
| Color | `Rgba8` (phantom alpha) | `Rgb8` — the legacy format carries **3-channel colors** `[00][RR][GG][BB]`; the leading 0x00 is a padding byte, not alpha (D-i). |

## 3. Semantic corrections (fidelity fixes)

1. **C-section directory offset `DIR_OFFSET = 0x40`** (was wrongly 0x210
   with an invented "333-bucket hash table" story). Layout: `[0x00,0x40)`
   opaque preamble → `[0x40,0x840)` 512×4-byte part directory →
   `[0x840,end)` pool. Matches the oracle tool `cstat.py`.
2. **Unified stride rule** (D-k): `packed = (w*bpp+7)/8`,
   `aligned4 = (packed+3)&~3`. Verified digit-for-digit against
   `cstat.py`/`hap_inspect.py` per-format formulas over widths 1–64
   (incl. the `%MSI` 2bpp formula `((W+15)&~15)>>2` — equal on corpus
   widths; unit-tested).
3. **Secondary plane is full-height** (stride × H), not one row; mode
   mask 4 bits (`0x0F`) in C parts, 5 bits (`0x1F`) in `%IKN`. Mode 1
   (`Mask1bpp`) carries **no bytes** (D-j).
4. **4bpp = two units per byte** (hi nibble first), not four (D-x).
5. **Measurement semantics** (`text_width`): the pen advances by the
   *selected row's* advance byte unconditionally (doc 21 §7.1 step 6:
   `penX += byte[row+0xC]`), including empty-bitmap rows (spaces) and
   the row-26 fallback for missing glyphs. Selection goes through
   `row_for_render`, **not** `glyph` — S3.1 measured via `glyph()` and
   under-counted (found by the `End 0.9.fnt` corpus differential:
   82 vs 88).
6. **Directory slots**: out-of-range/stale offsets are *skipped* (legacy
   walker parity), not errors; `Err(BlobOffsetInvalid)` only for offsets
   below the pool start. Stale offset values on *absent* sections are
   common: 82/111 corpus files carry at least one zero-size section entry
   with a non-zero offset (re-measured 2026-11-29 by BE scan; the
   S3.1-era "11/111" note used a different, now-lost criterion and did
   not reproduce — the parser behavior is the invariant, not the count).
7. `%MSI` indexed formats require ≥ 2 colors (legacy reader rejects
   1-color); Argb32 has no indexed view.
8. `%IKN` sub-record chain field is a **record-relative offset**, not a
   size (D-s); validation window is the record slice.
9. Face count: every corpus `.fnt` declares **1 face slot**, but slot
   block counts may exceed 1 (Mjolnir has two size-variant blocks).
   Corpus total: **19 face blocks / 8530 rows**, verified by the Rust
   corpus test against oracle numbers.

## 4. Verification (all run 2026-11-29 on the real corpus)

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: **0 warnings**.
- `cargo test --workspace` (debug): **all suites pass** —
  haxial-core lib 23 + doctests 4; haxial-compat lib 40,
  `corpus.rs` 3, `builtin_v2.rs` 1, `fnt_corpus.rs` 2.
- `cargo test --workspace --release`: same suites, all pass.
- Corpus oracle parity: all 111 `.hap` parse; 38 files / **4101 parts** /
  **0 pool gaps** (example `corpus_stats` output equals the
  `tools/research` oracle dump; 0 ext parts in the external corpus —
  the 18 ext parts live only in the built-in blob).
- Fonts: all 11 `.fnt` parse; every row of every face decodes or is
  provably a blank row; truncation sweep (first 0x400 prefixes +
  stride-97 sampling) panics nowhere.
- Built-in v2 blob: extracted locally from the owner-provided
  `AppearanceEdit.exe` (594 432 B, present on this machine) to
  `/tmp/haxial-s311/builtin_v2.bin` (probe only — **not added to the
  repo**; asset redistribution rights remain unresolved). Against it the
  parser confirms the oracle numbers exactly: 142 C parts, 18 ext,
  E v2 (flag 0x7F=2): 36 directory entries → 35 records (1 stale offset
  skipped), F=25 `%IKN` records (2 sub-records
  each), G=19 `%MSI` cursors (20-entry directory, entry 0 = zero dummy). The checked-in `builtin_v2` test runs
  only when `HAXIAL_BUILTIN_V2` points at a blob; in the routine suite
  it self-skips (stated, not silently passed).

## 5. Open items carried forward

- SLDR thumb-position formula — still PRESERVED OPEN (owner directive).
- 32 populated directory slots without verified consumers; 5 referenced
  but unpopulated indices (S3.2/S3.3 territory).
- Modern font model + built-in fonts placement → `haxial-font` when it
  is actually created (D11); S3.1.1 scaffolds nothing speculative.
- Baked-in CI path for the built-in-blob probe (needs a
  redistribution-authorized asset path or a checked-in synthetic fixture
  builder decision).
- S3.2 (Win32 rendering) remains blocked on the Windows-runtime decision.
