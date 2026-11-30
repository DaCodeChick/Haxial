# S3.1 — Foundation & resource compatibility: status and evidence

> **Superseded in part (2026-11-29, S3.1.1).** The crate split (3 crates,
> `haxial-font`), `ByteReader`, the core-side `BitmapImage` pixel model,
> `fit_width`, edition 2021, and the `rust-version = "1.88"` API floor
> were all corrected or removed in S3.1.1. Current facts: two crates
> (`haxial-core`, `haxial-compat` — legacy `.fnt` decoding lives in
> `haxial-compat::fnt`), edition 2024 / resolver 3 / `rust-version 1.100`,
> single `thiserror`-derived error type, `Rgb8` (no alpha). See
> `s3-1-1-correction-status.md` for the full change list and re-verification
> results. Sections below describe the pre-correction state where not
> otherwise marked.

Status: **implemented and verified; owner decisions recorded (§4); S3.1
closed with the S3.1 commit** (2026-11-29). Scope: `haxial-core`,
`haxial-compat`, `haxial-font`
only. No platform/rendering/widget code, per roadmap S3.1 boundaries.

Verification contract (handoff §16): every claim below lists criterion →
verification → evidence. All corpus comparisons were done against the
Python reference tools (independent implementations), not against the
Rust parsers.

## 1. Deliverables

| Crate | Contents |
|-------|----------|
| `haxial-core` | `ByteReader` (bounds-checked BE reader), geometry (`Rect`/`Size`/`Quad`/`Insets`/`ClipStack`/`scale_i32`), FNV-1a32 + ASCII case-fold + path normalization, `BitmapImage` pixel model (1/2/4/8 bpp, tiled/packed stride rules, transparency model), `slice_nine` 9-slice geometry |
| `haxial-compat` | HAP v1/v2 container (`HapFile`), A-block, C-section (512-slot directory + exact pool tiling + ext blocks + secondary planes), D-section, E-section (v1 192-row table, v2 `%IKN` direct), F/G `%IKN`/`%MSI` records |
| `haxial-font` | `.fnt` v2 parser (64B header + 84B face slot + 24B face blocks + 16B row records + 1bpp packed pool), legacy row/glyph selection (incl. row-26 fallback), `text_width`/`fit_width` |

Dependency graph: `core ← compat`, `core ← font` (no compat→font edge,
no platform deps, acyclic). `compat→core` is justified by demonstrated
use (ByteReader, Bitmap9 model, stride rules, slice_nine).

*(S3.1.1 update: `haxial-font` was deleted — legacy `.fnt` parsing is a
compat concern and moved to `haxial-compat::fnt`. The live graph is
`haxial-core ← haxial-compat` only, still acyclic and justified by
shared `Rgb8`/geometry/nine-slice representations.)*

Workspace policy: edition 2021; `rust-version = 1.88` declared as the
**API floor** (requires `slice::as_chunks` 1.88 / `usize::is_multiple_of`
1.87) — developed and verified on 1.100.0; no CI build below 1.88 has
been run yet (open item §4.2). Workspace lints: `unsafe_code = forbid`,
`clippy::all = warn`; tree is at **0 warnings**.

## 2. Completion criteria → verification → evidence

**C1. All 111 corpus `.hap` parse with zero unconsumed/trailing bytes.**
`HapFile::parse` enforces exact region tiling (gap/trailing ⇒ typed
error). Evidence: `crates/haxial-compat/tests/corpus.rs` (recursive
walk of `refs/appearances/`, all 111 files parsed OK).

**C2. Section boundaries + part-directory contents match the reference
tools.** Evidence (run 2026-11-29):
- `hap_inspect.py --corpus` full output vs Rust
  (`cargo run -p haxial-compat --example corpus_stats`):
  **111/111 files, 38 C-section files, 4101 parts — 0 mismatches** on
  slot counts, pool size, and first-blob header tuple
  (W,H,bpp,palette,total,flags).
- `cstat.py` aggregate: 4243 parts total incl. built-in = 4101 corpus +
  142 built-in ✓; flags/pool distributions agree; 0 overlaps, 0 shared
  slots both sides.
- `fnt_inspect.py --corpus refs/fonts` vs
  `haxial-font` example `fnt_stats`: **11/11 files, 19 face blocks,
  8530 glyph rows — 0 mismatches** (face count, ascent, row count per
  face).

**C3. Truncated/malformed inputs fail with typed errors, no panics.**
Corpus tests byte-bisect-truncate every corpus file and assert
`parse ⇒ Ok or Err`, never panic.

**C4. Geometry property tests.** Hand-written invariants + a
deterministic 500-pair differential PRNG sweep of `intersection` against
a pointwise point-set oracle (commutativity, exactness, degenerate and
inverted operands). No external property-test dependency.

**C5. FNT parser: all 11 corpus files parse; counts/metrics match
`fnt_inspect.py`.** See C2 (0 mismatches) + `tests/corpus.rs`: lookup
totality (no panic for any cp probe), truncation fuzz.

## 3. Built-in feasibility assessments (S3.1 scope: assess + document)

**3.1 Built-in appearance (Evil Chiaroscuro v2 blob @ VA 0x4683D4).**
Feasibility: **CONFIRMED executable, not just documented.** The v2
container (A+C+D+E+F+G, flags `01 01 02 02 01 01`) parses end-to-end
with the S3.1 parser against a live extract: 142 C parts (18 with ext
blocks — the only ext-block specimens anywhere; corpus has 0), E v2 =
36 dir entries (35 resolved + 1 stale offset skipped per oracle parity),
F = 25 `%IKN` records × 2 sub-records, G = 19 `%MSI` cursor records
(20-entry dir, [0] dummy — doc 20 §11.3). Reprised as
`crates/haxial-compat/tests/builtin_v2.rs`, gated on
`HAXIAL_BUILTIN_V2=/path/to/blob.bin` (no asset committed; extraction
is a documented offset read from the local research binary). Run with
the extract present: PASS.
Residual for S3.3: the *modern appearance definition* (haxial-ui) and
ext-block gradient/insets *semantics* (layout decoded; meaning pending
widget consumers).

**3.2 Built-in font construction feasibility (D11/D14).** Four embedded
font blobs located in the binary (`%FNT\x00\x02`, sizes
0x3c30/0x4d18/0x25ec/0x2868; 1+2+1+1 face blocks). All four parse with
`FontFile::parse` and every glyph reference over a 0x4000-cp sweep
resolves or yields `None` with exact pixel extents. Reprised as
`crates/haxial-font/tests/builtin_fonts.rs`, gated on
`HAXIAL_BUILTIN_FONTS=/dir`.

> *S3.1.1/S3.1.2 update:* that probe and its crate were removed in
> S3.1.1; the gate was **restored** in S3.1.2 as
> `crates/haxial-compat/tests/builtin_fonts.rs` under the same
> `HAXIAL_BUILTIN_FONTS=/dir` convention. See
> `s3-1-1-correction-status.md` §6.

Conclusion: compile-time construction
(embedded extract → parse at startup into the borrowed model) is
**feasible with zero parser work**; the open question is asset
provenance/redistribution (owner gate), not format.

**3.3 Deferred by design** (no premature contracts, D5/D13/D14):
backend trait surface; modern `FontDef`-style font definition type
(current font API is a borrowed resource-data view — D14: legacy fonts
are data, not the definition); appearance definition (`haxial-ui`,
S3.3). Each has at least one known consumer in S3.2/S3.3 where the
contract can be grown from real needs. See open items §4.

## 4. Owner decisions (2026-11-29)

1. **Modern immutable font definitions (D11/D14)**: **deferred until a
   consumer exists** (text rendering, S3.2/S3.3). The borrowed-view
   parser + selection semantics is accepted as the S3.1 deliverable;
   a `FontDef`-owning definition type will be grown from real consumer
   needs (D5/D13 no-premature-freezing).
2. **MSRV**: `rust-version = 1.88` accepted as a declared API floor
   (derived from required APIs; no CI verification below 1.100
   required at this time).
3. **Commit**: authorized as a single S3.1 commit (workspace + three
   crates + tests + this status doc + roadmap status line).

## 5. Reproducing verification

> **Historical — commands below are the S3.1-era set and no longer
> run as written** (the `haxial-font` crate and its `fnt_stats`
> example were removed in S3.1.1; "56 tests" predates both corrections).
> Current reproduction commands: `s3-1-1-correction-status.md` §7.

```sh
cargo test --workspace                      # 56 tests, all default-on
cargo run -p haxial-compat --example corpus_stats  # vs hap_inspect.py
cargo run -p haxial-font --example fnt_stats       # vs fnt_inspect.py
# built-in probes (local extracts only; nothing committed):
HAXIAL_BUILTIN_V2=/tmp/haxial_builtin/builtin_v2.hap \
  cargo test -p haxial-compat --test builtin_v2
HAXIAL_BUILTIN_FONTS=/tmp/haxial_builtin/fonts \
  cargo test -p haxial-font --test builtin_fonts
cargo clippy --workspace --all-targets      # 0 warnings
cargo fmt --all -- --check                  # clean
```

Corpus tests skip gracefully when `refs/` is absent (path resolved via
`CARGO_MANIFEST_DIR`); built-in probes skip when env gate unset.
