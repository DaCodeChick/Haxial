# S3 Implementation Handoff

Created: **S3.0** (2026-11-28, documentation-only architecture
reconciliation). Updated: **S3.0a.1** (2026-11-28) — S3.0a/S3.0a.1
checkpoints added (§3), reference index extended (doc 28 +
`data/win32/`, §4), S3.1 built-in-appearance feasibility wording
corrected (§10), S3.0a.1 correction record noted (§12), platform-service
exclusions added (§13). This document allows a separate implementation
effort to begin S3 without the researcher's conversational context. It
references authoritative research sections and summarizes
implementation constraints; it does **not** duplicate research
specifications.

Research documents remain the **authoritative historical evidence**.
Implementation decisions that intentionally differ from the original must
be identified as modern design choices (standing rule, D5).

---

## 1. Project objective

Reimplement the Haxial skinnable UI toolkit in Rust: a backend-neutral UI
framework (widgets, appearance/skin resource model, fonts/text, event
routing) with pluggable backends, plus compatibility with the legacy
Haxial resource formats (`.hap` v1/v2 appearances, `.fnt` bitmap fonts)
recovered from the original AppearanceEdit 1.400 executable. The initial
vertical slice ends with a functional reproduction of the recovered
AppearanceEdit **preview window** used as the validation target (milestone
S3.4).

## 2. Final S2 verdict

**S2 COMPLETE — READY FOR BOUNDED S3 WITH DOCUMENTED LIMITATIONS**
(authoritative: `research/appearance-edit/23-s2-evidence-closure-and-readiness.md`).

Evidence closure: 25 questions CLOSED, 4 PARTIAL (nonblocking,
evidence-recorded), 2 PRESERVED OPEN per owner directive (SLDR render
term; +0x34 pointer/count), 1 OPEN explicitly out of initial scope
(editor document-model internals). All validation tooling passes; corpus
(111 `.hap` + 11 `.fnt`) fully parsed and cross-checked. The single
implementation-blocking item is the **SLDR thumb-position formula** (§12).

[S3.0a.1: the S2 verdict is unchanged. The subsequent S3.0a Win32
platform-integration audit (doc 28) and its S3.0a.1 correction pass
(corrected in place; doc 28 §16.1) add the platform-layer evidence base
for S3.2 and correct several S3.0a audit records (DDE semantics, COM
identity at 0x418AC0, cursor mask labels, clipboard format set, thread-
bridge status, class names/position). None of these corrections touches
the S2 record or the SLDR item.]

## 3. Current repository state

- Repository: this workspace; git branch `main`.
- At S3.0 completion: HEAD carried the S2 final commit
  (`bb5f1cc`, "S2 CLOSED") plus the S3.0 documentation commit (this
  handoff, the roadmap, and the reconciled `rust-workspace.md`).
- At S3.0a completion: `9525ff4` ("S3.0a: Win32 platform integration
  audit (documentation + data only)") — doc 28, `data/win32/` (4
  inventories), doc 06 S3.0a ledger section, `tools/research/` additions
  (`pe_imports.py`, `build_imports.py`).
- At S3.0a.1 completion: the S3.0a.1 correction commit (this handoff,
  roadmap, doc 28 corrected in place with [S3.0a.1] markers, docs
  00/06/07, `s30a-worklist.md`, and the four `data/win32/*.json`
  inventories updated + validated). Working tree clean; no Rust code, no
  Cargo manifests, no crate scaffolding exist anywhere in the tree.
- Research: `research/appearance-edit/` (docs 00–27 + worklists),
  `research/fonts/`, `research/cross-reference/` (openkdx/kdx —
  read-only secondary evidence).
- Reference corpus: `refs/appearances/` (111 `.hap`: 40 themed top-level
  — 38 with C section, 2 E-only — + 71 color-only in
  `Color-only Appearances/`), `refs/fonts/` (11 `.fnt`),
  `refs/screenshots/appearance-edit/` (validation baseline screenshots).
- Machine-readable data: `data/parts/part_sets.json` (exact part-index
  sets: 115 code-referenced, 110/142 verified, 32 unverified, 5
  referenced-unpopulated); `data/win32/` [S3.0a.1: as corrected] —
  `imports.json` (113 imports, 7 DLL descriptors, call-site inventory +
  corrections[]), `message-dispatch.json` (loop switch, both WndProc
  matrices, 9 custom messages), `resource-ownership.json` (15 rows +
  qualified verdict + s30a1_corrections[]), `event-translation.json`
  (haxKeyEvent/haxPointerEvent layouts + 116-entry VK→keyCode table).
- Validation tooling: `tools/research/*.py` (Python 3; run via `uv`):
  `hap_inspect.py`, `cstat.py`, `field2.py`, `part_map.py`,
  `part_sets.py`, `fnt_inspect.py`, `geo_check.py`, `sbar_check.py`,
  `mnu_walk.py`, `vuu_walk.py`, `hap_inventory.py`,
  `pe_imports.py`, `build_imports.py` [S3.0a.1: PE import parsing +
  inventory build].
- Ghidra project: `/Users/schala/Documents/haxial.gpr`
  (AppearanceEdit.exe, saved; symbol ledger doc 06; semantic quality
  state doc 27). Not required for S3 implementation; kept as the
  authoritative symbol/annotation record.
- The original executable (`AppearanceEdit.exe` 1.400) must **not** be
  executed during S3; it is referenced only through the research record.

## 4. Authoritative research document index

All in `research/appearance-edit/`. "Authoritative section" = read these
first for the given topic; other docs are supporting detail.

| Topic | Authoritative document(s) |
|---|---|
| Global map / conventions / confidence levels | 00-overview, 02-strings-and-fourcc (FourCC three-representation convention), 06-symbol-ledger |
| HAP v1/v2 file format (sections A–G, endianness, colours, part directory) | 04-hap-format, 20-s2-appearance-lifecycle-and-resources (section map, install sequence, 512-slot capacity) |
| C-blob part model (32B partRecord32, bpp modes, tiled flag, ext block) | 22-s2-c-blob-rendering-pipeline (§9.5 final layout), 24-s2-part-map-and-widget-states |
| Part-index → widget/state map (final statistics) | 24-s2-part-map-and-widget-states §8 (115/110/32/5; TIKB jump table; per-family indices) |
| Rendering model (blits, 9-slice, gradients, alpha, fallback) | 22-s2-c-blob-rendering-pipeline (§9.6 9-slice arithmetic), 11-widget-geometry-and-rendering (DIB model), 27 §3 (stretch/sampling primitives) |
| Widget model (21 classes, registry, dispatch, state words) | 18-s2-object-registry-and-dispatch, 19-s2-widget-geometry (SLDR/sbar/window geometry), 24 (state semantics) |
| Window model (%VUU trees, 6 windows, geometry) | 17-s2-fourcc-records (§1–§3 window payloads), 18, 19 |
| Menus (%MNU format + lifecycle, menu bar) | 17 §8, 18 (mbarSubObj/mbar mechanism) |
| Fonts/text (.fnt v2, built-ins, UTF-8, metrics, ink blitting) | 21-s2-font-and-text-pipeline (fully reconciled; the pre-V1 model is **superseded**; authoritative layout: 64B header + 84B face slot + 24B face blocks + 16B row records + 1bpp pool, §1.1/§1.2) |
| Win32 platform integration (imports, lifecycle, message loop, WndProc, DIB presentation, input model, timers, cursors, clipboard/DDE/OLE/shell, resource ownership, readiness) [S3.0a.1] | 28-win32-platform-integration (as corrected by S3.0a.1; §16.1 lists every correction), + `data/win32/*.json` inventories |
| Lifecycle/ownership (windows, widgets, nodes, appearance) | 25-s2-lifecycle-ownership-framework |
| Behavioral validation baseline (screenshot claims) | 26-s2-screenshot-behavioral-validation (16-claim matrix) |
| Corpus inventory (111/11 file stats) | 08-corpus-inventory |
| Final closure + readiness | 23-s2-evidence-closure-and-readiness (§2 matrix, §3 readiness) |

## 5. Approved architecture (owner-approved)

Source of truth: `docs/architecture/rust-workspace.md`.

- **D1–D6** (2026-11-21/24): `haxial-core` contracts crate (not a utility
  grab-bag); backends implement core, never depend on `haxial-ui`;
  `haxial-ui` is the public framework (feature-gated backends, wgpu
  intended primary); `haxial-compat` (ex-`haxial-import`) owns legacy
  formats + conversion, **no** `haxial-core` dependency without a
  demonstrated requirement; standing constraints (D5: no legacy-layout
  leakage, no premature trait freezing, third-party backend support);
  `haxial-win32` is the **first** backend (`windows` crate; behavioral
  and rendering reference; custom-rendered toolkit, not a Windows
  controls wrapper).
- **D7** (2026-11-28): shared geometry in `haxial-core` (`Point`,
  `Rect`, `Size`/`Insets` where justified; common operations once;
  platform conversions in backends; representation not prematurely
  fixed; compat constraint unchanged).
- **D8** (2026-11-28): application names fixed —
  `haxial-appearanceedit`, `haxial-fontedit` (historical Haxial
  naming), `haxial-uiedit` (**new** application, not recovered history).
  SoundListEdit + audible UI feedback **deferred indefinitely**: no
  audio dependencies/contracts/infrastructure/re-RE in S3.
- **D9** (2026-11-28): backend/input architecture — crate roster and
  statuses; mandatory dependency rules (backends → core, never →
  `haxial-ui`; `haxial-wgpu` → `haxial-winit`, never the reverse;
  winit never → wgpu; `haxial-gilrs` rendering-independent; acyclic);
  responsibility separation (winit = windowing/events/IME/lifecycle;
  wgpu = GPU rendering/surface; gilrs = normalized gamepad input;
  controller-driven focus/activation = `haxial-ui`).
- **D10** (2026-11-28): `haxial-ui-native` and `haxial-bevy` are
  **prospective**; no design commitments (native rendering approach
  undecided; Wayland/X11 are protocols, not widget toolkits; Bevy
  reuses Bevy facilities — no duplicate GPU devices/event loops/gamepad
  polling). Neither required for initial S3.
- **D11** (2026-11-28): `haxial-font` is a separate crate owning the
  modern font model + the four built-in fonts (**Myoklonika** —
  historical default — **GrandMal, Panitaka, TonikKlonik**). Built-in
  **appearances** belong in `haxial-ui`; all recovered built-ins
  preserved; no single-appearance optimization. Compile-time
  instantiation is the intended design: `include_bytes!` + typed
  immutable `const`/`static` definitions (illustrative
  `Font::from_bytes(include_bytes!(...))` — not a final API); a byte
  slice is not an acceptable resource definition; evaluate const
  evaluation first, document alternatives (e.g. build-time generated
  typed data) only if impractical; avoid repeated runtime parsing of
  built-ins. Five-way resource ownership boundaries (legacy formats /
  modern immutable definitions / mutable runtime state / backend
  rendering resources / caches). **Asset redistribution rights are
  unresolved** — local development fixtures are not authorized public
  redistribution; do not add original binary assets to public
  repository history without established authorization.

## 6. Prospective architecture and unresolved design decisions

- **D12–D16 (researcher proposals, pending owner approval)** — see
  `rust-workspace.md`: D12 data-driven state→resource tables (semantic
  resource identities; legacy indices at the compat boundary); D13
  backend-neutral rendering operations (three-layer: primitives /
  shared composition / optional acceleration; no forced CPU-bitmap
  architecture for GPU; preserve recovered blending/clipping/rounding/
  fallback arithmetic); D14 Unicode-first text (font model in
  `haxial-font`; nine separated text concerns; codepoints ≠ glyph
  identities); D15 appearance invalidation protocol (UI-owned, no
  process globals; six invalidation kinds; compat/ui/backend split);
  D16 widget state + registry (no single-enum assumption; bitflags /
  structured / interaction-vs-presentation; safe tree; no unnecessary
  dynamic dispatch). **Until approved, treat these as strong design
  guidance, not owner requirements; if a conflict arises, ask the
  owner.**
- Unresolved implementation decisions (roadmap S3.1 kickoff): integer vs
  float geometry; rectangle conventions; coordinate-system abstraction;
  MSRV/toolchain/dependency versions; exact Cargo feature names;
  wgpu→winit mandatory vs feature-gated; const vs static for built-in
  resource definitions; font measurement/layout/widget-text boundary
  (D11).
- Preserved unresolved research items (§12/§13) — do not resolve by
  picking a side silently.

## 7. Initial workspace scope

Initial implementation crates (in order): `haxial-core`,
`haxial-compat`, `haxial-font` (S3.1) → `haxial-win32` (S3.2) →
`haxial-ui` (S3.3) → `haxial-appearanceedit` (S3.4, preview window only)
→ `haxial-winit` + `haxial-wgpu` (S3.5).

**Not** in initial scope (recorded in the architecture map only):
`haxial-sdl`, `haxial-appkit`, `haxial-wayland`, `haxial-x11`,
`haxial-gilrs`, `haxial-ui-native`, `haxial-bevy`, `haxial-fontedit`,
`haxial-uiedit`. No placeholder/empty crates for these.

## 8. Dependency constraints (binding)

- Acyclic overall.
- Backend crates → `haxial-core`; backends never → `haxial-ui`.
- `haxial-ui` → backends only via optional deps + feature gates.
- `haxial-wgpu` → `haxial-winit` (never the reverse).
- `haxial-gilrs` independent of the rendering backend (when implemented).
- `haxial-compat` standalone: no `haxial-core` dependency without a
  demonstrated technical requirement (D4).
- `haxial-font` standalone at present (no `haxial-core` dependency
  assumed).
- No dependency cycles or duplicate legacy parsers introduced for
  compile-time instantiation (D11).
- Win32-specific types must not leak into `haxial-core`/`haxial-ui`
  public contracts (D6/D9).

## 9. Resource ownership boundaries (D11 — binding)

1. **Legacy serialized formats** → `haxial-compat` (`.hap` v1/v2, `.fnt`,
   built-in record formats; parse + validation + conversion).
2. **Modern immutable resource definitions** → fonts in
   `haxial-font`; appearances in `haxial-ui`.
3. **Mutable runtime resource state** → `haxial-ui` (appearance
   installation/invalidation/repaint orchestration — D15; no
   process-globals).
4. **Backend-specific rendering resources** → the backend crate.
5. **Rendering caches** → the backend crate.

On-disk layouts never dictate modern runtime object layouts (D5).
Legacy bitmap fonts are resource data, not the definition of a modern
font (D14).

## 10. Initial implementation milestone

**S3.1 — Foundation and resource compatibility** (`haxial-core`,
`haxial-compat`, `haxial-font`). Full scope and objective completion
criteria: `docs/architecture/s3-implementation-roadmap.md` §S3.1.
Highlights: workspace foundations (versions confirmed at kickoff);
shared geometry (D7); minimal justified backend contracts (freeze
nothing — D5/D13); HAP v1/v2 parsing (111/111 corpus, zero unconsumed
bytes, typed errors on malformed input); FNT parsing (11/11 corpus;
doc 21 authoritative layout incl. the 84B face slot); modern immutable
font definitions (D11/D14); **built-in font construction feasibility**
(compile-time instantiated in `haxial-font`, or documented
alternative) [S3.0a.1: the S3.0 wording implied both built-in
appearances load to modern definitions in S3.1 — corrected: the modern
appearance definition belongs to `haxial-ui` (D11, S3.3), and **S3.1
does not introduce `haxial-ui`**; S3.1 evaluates and documents the
built-in-appearance feasibility of the same approach only];
corpus-driven regression tests.

Do not implement every future API during S3.1; contracts grow through
S3.2–S3.5 practical needs (D5/D6 no-premature-freezing).

## 11. Required validation corpus and tooling

- `refs/appearances/` — 111 `.hap` (40 themed incl. both built-in
  sources' format; 71 color-only). Parse-validation ground truth.
- `refs/fonts/` — 11 `.fnt`. Font parse/metrics ground truth.
- `refs/screenshots/appearance-edit/` — behavioral validation baseline
  (doc 26 claim matrix).
- `data/parts/part_sets.json` — exact part-index reconciliation sets.
- `tools/research/*.py` — existing Python reference tools (via `uv`);
  their current output is the reference for parser equivalence checks
  (re-run after any corpus change). These are **research tools**, not
  the Rust test suite; the Rust milestone tests encode the same
  invariants.
- Built-in resources: two embedded appearance blobs + four embedded fonts
  are documented in the research record (docs 20/21, addresses in doc 27
  data tables); extraction for local development fixtures is permitted,
  public redistribution is **not** authorized (§5 D11 asset rule).

## 12. Known historical discrepancies (binding: do not silently resolve)

- **SLDR thumb-position (the one blocking discrepancy):** render term
  code-CONFIRMED proportional to `max/value` (byte-verified; algebraically
  dead "correction" idiom); press mapping is normal `value/max`;
  screenshots show mid-track thumbs the render term cannot produce for
  any value ≤ max. **Neither term is authoritative.** Slider parts and
  track may be implemented; the thumb-position formula is deferred
  behind this item with a documented resolution path (runtime capture
  under separately authorized conditions, or another suitable historical
  build). Must not block unrelated work. (Docs 17 §22.4, 19 §5.5, 23
  §2.15, 26.)
- **Preserved-open research items (nonblocking):** +0x34
  pointer/count two-object-model discrepancy (owner directive: no
  premature selection); 32 unverified populated part indices + 5
  referenced-unpopulated; degenerate-size nine-slice per-region rects;
  17 unknown styleCtx offsets (consumer map doc 27 §4); unresolved
  font-object field interpretations (doc 21); editor document-model
  internals (doc 23 §2.31).
- **Superseded models to avoid:** pre-V1 Batch F font model (doc 21
  reconciled version is authoritative; 64B header + 84B face slot);
  any intermediate part-coverage figures (final: 115/110/32/5); the
  doc-22 §9.6 note that stretch helper names were "deferred" (superseded
  — doc 27 §3: names kept, mechanism verified); `fontServiceTable`
  (DISPROVEN — doc 21).
- **S3.0a.1 correction record (2026-11-28, doc 28 §16.1):** the S3.0a
  audit contained factual errors, corrected in place with [S3.0a.1]
  markers: DDE "inverted condition/dormant" (retracted — success-gated
  registration, runtime liveness unverified); timer-callback dispatch
  (DispatchMessageW-mediated); cursor per-pixel mask labels (standard
  monochrome semantics); clipboard (CF_UNICODETEXT + CF_BITMAP DIB);
  COM identity at 0x418AC0 (CLSID_ShellLink resolver, renamed
  `shellLinkResolvePath` — not an OLE in-place view); thread bridge
  ("no discovered direct writers; runtime unverified" — not "dormant");
  IAT classification (0x48D30C–0x48D41C are IAT entries per doc 13);
  window class names (fixed literal wide strings `%%stdwintskbclass%%` /
  `%%stdwinclass%%`) and utility-window position ((10000, 10000)). The
  corrected doc 28 is authoritative; the S3.0a originals are preserved
  as marked history.

## 13. Deferred functionality (no infrastructure now)

SoundListEdit + audio (D8, indefinitely); full AppearanceEdit editor
functionality beyond the preview window; FontEdit; UIEdit; SDL/AppKit/
Wayland/X11 backends; gamepad input; `haxial-ui-native`; `haxial-bevy`;
TrueType/OpenType conversion; broader legacy compatibility. Ordering
subject to owner approval (roadmap "Later milestones").

Platform-service exclusions for initial S3 (doc 28 §14, S3.0a.1
dispositions): **DDE server** (out of initial S3 scope — historical
interpretation corrected per doc 28 §11.2; no replacement IPC/KDX
protocol infrastructure); **legacy OLE view functionality** (excluded —
the historical object is a CLSID_ShellLink resolver, doc 28 §11.3; native
Win32 OLE APIs remain available as implementation mechanisms for file
drag-and-drop in haxial-win32); **thread marshalling / completion
service** (deferred until justified — no speculative threading
infrastructure); **system tray** (deferred — not mandatory initial-S3);
**audio/beep** (D8, indefinitely — and absent from the investigated
build: no wave APIs).

## 14. Platform testing requirements

- Development machine: Apple Silicon Mac. Do **not** assume a Windows
  VM, Wine, remote Windows runner, or physical Windows machine exists —
  confirm at S3.2/S3.4 kickoff (report as environment requirement if
  missing; do not redefine success around its absence).
- Keep distinct: native macOS development; platform-independent Rust
  tests; Windows-target compilation; actual Windows runtime testing;
  screenshot/behavioral comparison. Compilation success ≠ runtime
  correctness.
- Prefer tests runnable headlessly (off-screen buffers) where the
  `windows` crate permits.
- Screenshot comparisons require measured evidence (per-region diff
  statistics, documented tolerance) — never "looks the same."
- `uv` for Python tooling. Rust toolchain/dependency/MSRV decisions at
  kickoff.

## 15. Implementation quality expectations

Roadmap "Implementation discipline" (binding): bounded testable
milestones; compiling code at every checkpoint; small focused modules;
no placeholders/stubs/unreachable branches masquerading as completed
functionality; no milestone-complete claims with stubbed requirements;
corpus-driven regression tests including malformed/truncated inputs;
legacy parsing separated from modern runtime ownership; no unchecked
assumptions about historical binary layouts (research docs are
authoritative; on-disk vs in-memory distinct); minimal dependencies;
narrowly scoped justified unsafe; third-party backend support preserved;
deviations from recovered behavior documented and labeled as modern
design choices; coherent verified commits.

## 16. Milestone completion criteria

Objective criteria per milestone are defined in
`s3-implementation-roadmap.md` (proposed at S3.0; finalized at each
milestone kickoff). Non-negotiable meta-criteria:

- Every "complete" claim lists the criterion, the test/verification that
  met it, and the evidence (corpus runs, comparison statistics).
- Widget compatibility claims require interaction/state verification,
  not just rendering.
- Equivalence claims (rendering, screenshots) require measured
  evidence with documented tolerances.
- New owner decisions are recorded in `rust-workspace.md` (numbered +
  classified) before code relies on them.
- Research-record contradictions pause work for documentation
  reconciliation (do not paper over in code comments only).

## 17. Explicit stop and review conditions

Stop and report (do not improvise) when:
- A completion criterion is unmet at a milestone boundary.
- An environment requirement is missing (e.g. no Windows runtime at
  S3.2) — report the exact requirement; do not substitute a weaker
  success definition.
- Evidence contradicts the S2 research record — reconcile the documents
  first; the research record is authoritative until corrected by
  documented evidence.
- The SLDR discrepancy resurfaces in an implementation context — do not
  pick `value/max` or `max/value` silently.
- An asset needs to leave the local repository (redistribution) —
  owner authorization required.
- A D12–D16 proposal conflicts with an approved decision or practical
  implementation needs — owner review required before deviating.
- The original executable would need to be executed — separately
  authorized conditions only.
