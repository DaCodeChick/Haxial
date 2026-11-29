# S3 Implementation Roadmap

Status: planning record created in **S3.0** (2026-11-28, documentation-only
architecture reconciliation). S3 implementation is **not authorized** until
the owner approves. Companion documents: `rust-workspace.md` (decisions),
`s3-handoff.md` (implementation handoff).

Authoritative evidence for everything below is the S2 research record
(`research/appearance-edit/`, closure matrix in doc 23). This roadmap
summarizes constraints; it does not duplicate research specifications.

## Milestone sequence

### S3.0 — Architecture reconciliation (this session) — COMPLETE (2026-11-28)

Documentation-only checkpoint before implementation.

Completion criteria (met):
- [x] Architectural decisions correctly recorded (D1–D6 preserved; owner
      directions restored as D7–D11; researcher drafts renumbered D12–D16).
- [x] Dependency constraints reconciled (acyclic; `haxial-wgpu` →
      `haxial-winit`; compat constraint preserved).
- [x] Research limitations carried forward (doc 23 §2/§3; SLDR
      discrepancy preserved unresolved).
- [x] Implementation milestones documented (this file).
- [x] No implementation begun (no Cargo manifests, Rust sources, or
      scaffolding).

### S3.1 — Foundation and resource compatibility

**Initial crates:** `haxial-core`, `haxial-compat`, `haxial-font`.

Establish:
- Rust workspace foundations (edition, lints, MSRV confirmed at kickoff —
  not guessed).
- Shared geometry in `haxial-core` (D7): foundational types
  (`Point`/`Rect`/`Size`/`Insets` where justified) + common operations
  implemented once; representation decisions (integer vs float, rect
  conventions, coordinate system) informed by recovered behavior (integer
  geometry + scale numerator/denominator, doc 19) and practical needs.
- Minimal justified backend contracts (no premature trait surface — D5,
  D13: freeze nothing before practical validation).
- Legacy HAP v1/v2 parsing in `haxial-compat` (docs 04/20: section map
  A–G, BE structural / LE pixel endianness, colour encoding
  `[00][RR][GG][BB]`, 512-slot part directory, part blob formats
  bpp ∈ {1,2,4,8}, tiled flag, 12B ext block, 32B partRecord32).
- Legacy `.fnt` parsing (doc 21: 64B v2 header, 24B face blocks, 16B row
  records, per-face pixel pools, UTF-8 face metadata; 1/2bpp glyph
  storage).
- Resource validation (malformed/truncated handling; validation corpus
  below).
- Modern immutable font definitions in `haxial-font` (D11/D14): faces,
  glyph lookup, metrics, bitmap glyph data, measurement — the model, not
  the legacy format.
- **Built-in resource construction feasibility** (D11): prove the
  compile-time instantiation approach for the four built-in fonts
  (Myoklonika, GrandMal, Panitaka, TonikKlonik) and the two built-in
  appearances — `include_bytes!` + `const`/`static` typed definitions, or
  a documented alternative (build-time generated typed data) if const
  evaluation proves impractical after evaluating the simpler approach
  first. A byte slice exposed as an API is not an acceptable
  "definition."
- Corpus-driven regression tests.

Objective completion criteria (proposed; finalize at kickoff):
- HAP parser: all 111 corpus `.hap` files (40 themed + 71 color-only)
  parse to typed structures with zero unconsumed trailing bytes; section
  boundaries and part-directory contents match the reference dumps from
  `tools/research/hap_inspect.py` / `cstat.py` / `part_map.py` output.
  Truncated/malformed inputs fail with typed errors (no panics).
- FNT parser: all 11 corpus `.fnt` files parse; face/row/glyph counts and
  metrics match `tools/research/fnt_inspect.py` reference output.
- Geometry: property tests for operations (e.g. intersection symmetry,
  clip∘translate commute cases, inflate/deflate inverses) plus
  recovered-behavior checks (scale numerator/denominator semantics, doc
  19).
- Built-in fonts: const-instantiated (or documented alternative) with
  allocation-free glyph access; metrics match the recovered font data
  (doc 21 face block values) without runtime re-parsing.
- Built-in appearances: both recovered built-ins (Haxial default +
  Evil Chiaroscuro) load to the modern immutable appearance definition;
  part counts/slots match doc 20/24 (built-in 142 populated slots).
- No `haxial-compat` → `haxial-core` dependency introduced without a
  demonstrated requirement (D4).

### S3.2 — Win32 rendering reference

**Crate:** `haxial-win32` (first backend, D6/D9; Microsoft `windows`
crate; platform details encapsulated).

Establish the behavioral and rendering reference:
- Window and application lifecycle (recovered pipeline, doc 20/25:
  windowless message dispatch model, SetTimer semantics).
- Rendering surfaces (32bpp top-down DIB model — doc 11/22).
- Clipping; bitmap rendering; palette decoding (1/2/4/8bpp part blobs).
- Appearance part rendering + nine-slice composition (doc 22 §9.6:
  corners 1:1 + alpha, edges repeat/stretch, center stretch/solid-fill;
  stretch helper semantics — doc 27 §3).
- Gradients (ext-block H/V fills, corrected offsets — doc 22).
- Font rendering (ink blitting model — doc 21/22; `bmpInkBlit`
  semantics).
- Recovered blending behavior (legacy alpha compositing conventions —
  doc 22; **no** pixel-perfect claims without measured evidence).
- Relevant timer and event integration.

Completion criteria (proposed):
- Reference targets render from S3.1 appearance/font definitions:
  representative part blits (9-slice, tiled, gradient, fallback fill),
  text lines at the built-in fonts' metrics, one scrollbar-geometry
  target, one menu-bar title target.
- Tests runnable independently of a graphical Windows session where
  practical (headless rasterization to a buffer where the `windows`
  crate permits; otherwise off-screen DIB paths).
- Win32-specific types do not appear in `haxial-core`/`haxial-ui` APIs
  (D6/D9).
- **SLDR thumb-position formula: not implemented as a behavioral claim
  until the discrepancy (doc 23 §2.15) is resolved** — the slider track
  and parts may render; the thumb-position mapping is explicitly deferred
  behind the documented blocker.

### S3.3 — UI framework and initial widgets

**Crate:** `haxial-ui`.

Establish:
- Modern appearance definitions (D11/D12): semantic resource identities,
  state-dependent resource selection, orientation variants, fallback —
  **not** hardcoded historical 512-slot indices in widget code (D12).
- Built-in appearance integration (D11: both built-ins, compile-time
  instantiated; all recovered built-ins preserved).
- Appearance selection and invalidation (D15: resource replacement,
  metrics invalidation, layout invalidation where required, cursor cache
  invalidation, rendering cache invalidation, widget repaint; UI-owned,
  no process globals).
- Widget hierarchy and ownership (safe tree, D16).
- Widget state (D16: bitflags/structured/interaction-vs-presentation as
  the state demands; preserve enabled/visible/focused/hovered/pressed/
  selected/checked distinctions).
- Event routing, focus, pointer interaction (recovered dispatch model —
  docs 18/25: paint path, key/pointer events, message bubbling are
  distinct).
- Layout and geometry (recovered window/widget geometry — docs 17/19;
  scale numerator/denominator).
- Initial widget families — order chosen by recovered evidence and
  dependency relationships (suggested evidence-based order: static
  surfaces (box/separator/progress) → tick buttons (TIKB state table,
  doc 24 §8.2) → buttons → labels/text → menus (doc 17 §8) → scrollbars
  (doc 19/20) → slider (all except thumb mapping, S3.2 note) → list).
- Menu and scrollbar behavior (recovered %MNU lifecycle; sbar bound
  object + geometry — docs 19/20; 165-check reference model).
- Font and text integration (D14 layering via `haxial-font`).

Completion criteria (proposed):
- Each implemented widget family: renders its state-dependent resources
  on the Win32 backend, responds to the recovered interaction behavior
  (hover/press/select/focus), and passes a unit/integration test written
  against recovered semantics (not against "it draws").
- **Do not claim complete widget compatibility because a widget can be
  drawn** — interaction and state behavior are separate acceptance items.
- Appearance swap between both built-ins invalidates and repaints
  without process-global state (D15).

### S3.4 — AppearanceEdit preview validation application

**Crate:** `haxial-appearanceedit` (application crate; the recovered
**preview window** as a functional validation target — not yet the
complete AppearanceEdit application).

Use the recovered:
- Window hierarchy + widget records (prvw payload: 86-record tree,
  doc 17 §1/18; vuu_walk reference).
- Geometry (doc 19; geo_check reference model).
- Appearance resources + fonts (S3.1/S3.2 definitions).
- State-dependent rendering + interaction behavior (S3.3).

Validation:
- Reproducible comparisons against `refs/screenshots/appearance-edit/`
  (doc 26 claim matrix as the baseline; include **both** recovered
  built-in appearances where asset availability permits — see asset
  constraint, D11).
- Representative external appearance (e.g. BeOS.hap) and a color-only
  resource (71-file class) to validate fallback behavior (absent-part →
  colour fill; color-only files exercise the D-section path only).
- **No pixel-perfect equivalence claims without measured evidence**
  (per-pixel/diff statistics on matched regions, documented tolerance).

Completion criteria (proposed):
- Preview window runs under the Win32 backend with both built-ins + one
  external + one color-only appearance.
- Screenshot comparison harness produces documented match statistics
  per region; divergences are either explained (with research-reference
  or modern-design-choice label) or logged as open items.
- Interaction smoke tests: menu open/select, tick-button toggle,
  scrollbar drag (track + parts; thumb mapping per SLDR blocker status).

### S3.5 — Cross-platform backend

**Crates:** `haxial-winit`, `haxial-wgpu` (established dependency
direction: `haxial-wgpu` → `haxial-winit` → `haxial-core`; wgpu→winit
mandatory-vs-feature-gated is an implementation decision, D9).

- `haxial-winit`: winit windowing/event-loop/input/IME/lifecycle
  integration (owns these facilities).
- `haxial-wgpu`: GPU rendering + surface integration; **reuses shared
  rendering semantics** from the S3.2 reference (D13 layering:
  primitives in the backend, shared composition algorithms centralized)
  rather than independently recreating the appearance/widget system.
- Validate the cross-platform backend **against the Win32 behavioral and
  rendering reference** (S3.4 comparison harness; same regions, same
  tolerances).

Completion criteria (proposed):
- S3.4 preview target runs under wgpu/winit with equivalent documented
  match statistics to the Win32 reference.
- No duplicate appearance/widget semantics (shared composition layer
  exercised by both backends).
- No new future backends introduced "to complete the map."

### Later milestones (recorded — NOT authorized for implementation)

Full AppearanceEdit functionality (document model and editor tooling
beyond the preview window; doc 23 §2.31 documents the open editor
document-model scope), FontEdit, UIEdit, SDL backend, AppKit backend,
Wayland backend, X11 backend, gamepad integration (`haxial-gilrs` +
`haxial-ui` controller-navigation behavior), native UI integration
(`haxial-ui-native`), Bevy integration (`haxial-bevy`), modern font
conversion (TrueType/OpenType), broader legacy compatibility. Exact
ordering subject to owner approval and practical dependencies.

## Development and validation environment

- Primary development machine: **Apple Silicon Mac**. The first backend
  is nevertheless Win32 (historical behavioral reference, D6) — this is
  a reference target, not a statement about the development platform.
- Document and keep distinct: native macOS development; platform-
  independent Rust tests; Windows-target compilation; **actual Windows
  runtime testing**; screenshot/behavioral comparison.
- Successful Windows-target **compilation** does not establish correct
  runtime behavior. Do not assume a Windows VM, Wine installation,
  remote Windows runner, or physical Windows machine is available —
  treat these as **environment requirements to be confirmed when
  needed** (at S3.2/S3.4 kickoff).
- `uv` for existing Python research/validation tooling
  (`tools/research/*.py`).
- Rust toolchain version, dependency versions, MSRV, and exact Cargo
  feature names: **confirmed at implementation kickoff**, not guessed
  here.

## Implementation discipline (standing expectations)

- Implement in bounded, testable milestones.
- Maintain compiling code throughout implementation checkpoints.
- Prefer small, focused modules over monolithic source files.
- Do not substitute placeholders, unreachable branches, or stubbed
  implementations for completed functionality; do not claim a milestone
  complete when required functionality is stubbed.
- Use corpus-driven regression tests; test malformed and truncated
  legacy resources.
- Separate legacy parsing from modern runtime ownership (D5, D11
  ownership boundaries).
- Avoid unchecked assumptions about historical binary layouts — the
  research record (docs 00–27) is the authoritative evidence; on-disk vs
  in-memory representations stay distinct.
- Avoid unnecessary dependencies.
- Keep unsafe code narrowly scoped and justified.
- Preserve third-party backend support (D2/D5).
- Document deviations from recovered historical behavior and label them
  as **modern design choices**.
- Commit coherent, verified milestones.

## Carried-forward research limitations (from doc 23)

Blocking for exactly one behavior:
- **SLDR thumb-position formula** — render term code-CONFIRMED as
  max/value, contradicting observed mid-track thumbs; neither term
  selected as authoritative. Resolution: runtime capture under
  separately authorized conditions, or another suitable historical
  build. Must not block unrelated framework implementation.

Nonblocking (preserved; do not promote to blockers without new evidence,
do not erase): 32 unverified populated part indices; 5
referenced-but-unpopulated indices; degenerate-size nine-slice geometry
residuals; unknown styleCtx fields (17 offsets, consumer map in doc 27
§4); unresolved font-object field interpretations (doc 21); deferred
semantic Ghidra enrichment (doc 27 §7); AppearanceEdit document-model
internals (doc 23 §2.31, out of initial rendering scope); other items
classified in doc 23 §2.

## Stop and review conditions

- Any milestone whose completion criteria are not met is reported as
  incomplete — no partial claims.
- Environmental blockers (e.g. no Windows runtime available at S3.2)
  are reported with the exact missing requirement, not worked around by
  redefining success.
- Any finding that contradicts the S2 research record pauses the
  affected work for documentation reconciliation before continuing.
- New owner decisions are recorded in `rust-workspace.md` (numbered,
  classified) before being relied upon in code.
