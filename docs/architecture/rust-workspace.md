# Rust Workspace Architecture — Approved Design Decisions

Status: **owner-approved architectural decisions** (2026-11-21). These are
design choices for the planned Rust reimplementation. They are **not**
findings derived from the original executable and must not be cited as RE
evidence. No crate scaffolding, Cargo manifests, or Rust code exist yet —
this is a planning record only. Trait signatures are deliberately **not**
finalized; the `haxial-core` contents are to be informed by completed
research (stages S1/S2) rather than designed in advance.

## Crate map and dependency direction

```text
haxial-ui
├── haxial-core
├── haxial-wgpu (optional)
│   └── haxial-core
├── haxial-sdl (optional)
│   └── haxial-core
└── haxial-win32 (optional)
    └── haxial-core

haxial-compat   (standalone; no dependency on haxial-core at present)
```

All dependency relationships must remain **acyclic**.

## Decisions

### D1 — `haxial-core` (new)

Defines backend-independent contracts, traits, and any supporting types
**genuinely required by those contracts**. It must not become a miscellaneous
collection of shared utilities. Its precise contents are to be informed by
the completed research (widget model, resource model, rendering/ink abstractions
recovered in S1/S2) rather than prematurely designed.

### D2 — Backend crates implement the contracts

`haxial-wgpu`, `haxial-sdl`, `haxial-win32` (and any future third-party
backend) implement the `haxial-core` contracts. They **depend on
`haxial-core`** and **must not depend on `haxial-ui`**. Backend
implementations should not require knowledge of the concrete high-level
widgets implemented by `haxial-ui`.

Do **not** assume that rendering, window management, input handling, and
platform integration must all be represented by a single backend trait —
the contract surface is to be shaped by what the recovered architecture
actually separates (see S2 dispatch findings: paint, key/pointer events,
and message bubbling are distinct paths).

### D3 — `haxial-ui` is the public UI framework

Primary public-facing UI framework and integration crate. Depends directly
on `haxial-core`; integrates concrete backend crates through **optional
Cargo dependencies and feature gates**. The **wgpu backend is the intended
primary backend**.

### D4 — `haxial-import` renamed to `haxial-compat`

The planned compatibility crate is now **`haxial-compat`**. It is
responsible for compatibility with legacy Haxial formats (`.hap` v1/v2,
`.fnt`, built-in resource records) and associated **conversion**
requirements — not limited to one-way importing.

**Dependency constraint:** do **not** introduce a dependency from
`haxial-compat` to `haxial-core` without a demonstrated technical
requirement. At present, legacy format parsing has no inherent dependency
on rendering contracts; keep `haxial-compat` independently usable. If
future shared representations justify a dependency, evaluate it at that
time.

### D5 — Architectural constraints (standing rules)

- Dependencies must reflect actual technical requirements, not merely
  conceptual relationships.
- Legacy binary layouts must **not** dictate modern Rust runtime object
  layouts (keep on-disk serialization and runtime objects separate —
  consistent with the S1/S2 finding that on-disk and in-memory
  representations differ systematically).
- Preserve verified Haxial behavior without unnecessarily reproducing
  historical platform restrictions (e.g., GDI-specific paths are not
  binding on a wgpu backend).
- Keep compatibility functionality separate from modern rendering
  infrastructure.
- Preserve the ability to support third-party backend implementations.
- Do **not** finalize trait signatures during the research sessions;
  do **not** create Cargo manifests, crate scaffolding, or Rust
  implementations until S2 is complete (S3 scope).

### D6 — `haxial-win32` is the first backend implemented in S3

(Owner-approved design decision, 2026-11-24. Not a reverse-engineering
finding.)

- **Implementation order:** `haxial-win32` is the **first** backend
  implemented during S3, ahead of `haxial-wgpu` and `haxial-sdl`.
- **Bindings:** it uses Microsoft's Rust **`windows` crate** for the
  underlying Win32 platform bindings.
- **Purpose:** to establish a **behavioral and rendering reference**
  against the platform facilities used by the original AppearanceEdit
  executable (GDI 32bpp top-down DIB blits, SetTimer, windowless
  message dispatch, and the other platform calls recovered in S1/S2).
  Haxial implements its **own toolkit behavior and custom widget
  rendering**; the `windows` crate supplies only the platform bindings.
- **Encapsulation:** Win32-specific types and implementation details
  remain **encapsulated within `haxial-win32`**. They do not leak into
  `haxial-core` or `haxial-ui`.
- **Primary backend unchanged:** `haxial-wgpu` remains the intended
  **primary cross-platform backend** (D3). The Win32 backend's reference
  role does not change that.
- **Dependency constraints unchanged:** all previously approved crate
  dependency constraints (D1–D5, including the `haxial-compat` ↔
  `haxial-core` constraint) remain unchanged.
- **No premature freezing:** backend-independent contracts evolve through
  practical implementation and validation; platform-specific assumptions
  discovered in `haxial-win32` are **not** prematurely frozen into
  `haxial-core`.
- **Scope boundary:** this decision does **not** authorize
  implementation, scaffolding, execution of the original executable, or
  advancement into S3.

## Runtime validation checklist (future — `haxial-win32`)

Checklist items to validate during S3 Win32-backend implementation
against the original executable's behavior. Derived from documented
research findings; not research findings themselves.

- **SLDR render-vs-press arithmetic discrepancy (S2 D-late, doc 19 §5.5,
  doc 17 §22.4):** the original's slider render/snap term is
  code-CONFIRMED as proportional to **max/value** (byte-verified at
  0x42BA4E–0x42BA77 and the vertical branch; the trailing FPU
  "correction" idiom proven algebraically dead), which places the thumb
  past the track end for any value < max; the press mapping is the normal
  value/max mapping, and screenshots show mid-track thumbs the render
  term cannot produce. **Both the observed arithmetic and the expected
  value/max behavior are preserved in the research record; neither is
  selected as authoritative yet.** A Win32 runtime capture of the original
  (or a second build) is the planned resolution. Until resolved, SLDR
  geometry is not implementation-ready.

## D7–D11 — S2-informed architecture inputs (PROPOSED, 2026-11-28 — pending owner approval)

Status: **proposed** design inputs drafted from completed S2 research (Batch V,
V7). Like D1–D6, these are **not RE findings**; each cites the research
evidence that motivates it, but the design choice itself is modern. They do
not authorize implementation or freeze signatures (D5 stands).

### D7 (proposed) — state→resource resolution should be data-driven in the
### modern model

Evidence: S2 V2.1-rem verified that the original embeds every
state→part-index mapping as **compile-time constants inside painter
functions** (no data-driven part-index storage exists; all 112
code-referenced indices are literal loads — doc 24 §8). This made the
original's mapping recoverable only by per-function reverse engineering.
Design input: the modern runtime should express widget-state→skin-resource
resolution as an explicit per-class **data table** (state enum → resource
descriptor), keeping the legacy 512-slot on-disk directory format purely in
`haxial-compat`. The table content for the initial widget set is available
from doc 24 (110/142 slots with verified consumers).

### D8 (proposed) — named surface operations for the recovered blit model

Evidence: S2 rendering pipeline (doc 22) code-verified the complete
2D blit vocabulary: 1:1 corner blit with alpha; edge **repeat** (tiled flag,
dominant 2250/4243 parts) and edge **single-pixel-source stretch**
(nineSliceStretchH/V: per-row hline / per-col vline fill from a sampled
strip); center stretch or **single-pixel solid fill**; ext-block
H/V **gradient fill**; and a universal **absent-part → colour fill
fallback**. Design input: define these as named operations in the core
surface/skin contract (nine-slice blit with explicit mode flags,
pixel-sample fill, gradient fill, colour fallback) so every backend
implements the same behavior; the fallback is part of the skin contract,
not an implementation detail (the original applies it everywhere,
code-verified).

### D9 (proposed) — Unicode-first text contract; bitmap fonts are data, not
### the model

Evidence: S2 Batch F (doc 21) confirmed the original's text path is
**UTF-8**, with a two-generation font system (legacy 1/2bpp bitmap `.fnt`
glyph pools + v2 face blocks) rendered by a custom ink blitter with no GDI
text APIs. Design input: the modern text contract is codepoint/glyph-based
(Unicode-first, backend-neutral per D2); legacy bitmap fonts are a
data/conversion concern of `haxial-compat` (rendered via D8 surface
operations), **not** the model; no platform text API is assumed in
`haxial-core`. Legacy-encoding compatibility and future modern font import
remain separate concerns (D4/D5 boundaries unchanged).

### D10 (proposed) — appearance lifecycle as an explicit invalidation
### protocol (not process globals)

Evidence: S2 Batch E + V3 (docs 20, 25) confirmed the original keeps the
active appearance in **process globals** (g_appCurrent/g_appFallback), and
install runs a fixed post-install sequence: 512-slot part directory +
colours + icons + inks + cursors load, then `winMetricsResync` +
`cursorCacheReset`, after which widgets repaint from the new directory.
Design input (per owner directive: process-global ownership is an
architectural input, **not** a requirement): the modern model should expose
appearance install/reset as an explicit **invalidation/repaint protocol**
(appearance change → metrics resync → cursor cache reset → widget repaint)
with the active appearance held by the UI application object, not process
state. The per-section install mechanics stay in `haxial-compat`.

### D11 (proposed) — per-class state enums + registry-driven widget model

Evidence: S2 state audits (docs 18–19, 24) recovered per-class state-word
semantics (SLDR hover bits 0x02/0x04 written by widgetHoverState; TIKB
5-bit state masked 0x3B through a jump table; list-row strip bits 0x01/0x02;
part-state fills 0x01/0x02/0x08) and the 21-class widget registry
(class+0x1C paint dispatch; KNTR as the only class with a childCountFn;
KNTR child array at widget+0x38/count+0x3C). Design input: model each
widget type with an explicit **state enum** and per-type constructor/painter
in a widget-type registry; child lists are standard tree structure (the
class-specific childCountFn is a legacy quirk, not a requirement per D5).

## Naming correspondence to recovered entities (reference, non-normative)

| Recovered Haxial concept (see research/appearance-edit) | Likely modern home |
|---|---|
| Widget class registry / node model (doc 17 §6, §15) | `haxial-ui` (widget tree) + `haxial-core` (node/identity contracts) |
| `%VUU` window records / instance tables | `haxial-compat` (parse) + `haxial-ui` (runtime windows) |
| `%MNU` menus (doc 17 §8) | `haxial-compat` (parse) + `haxial-ui` (menu widgets) |
| HAP v1/v2 resource records, 9-slice, ink objects (docs 04, 14) | `haxial-compat` (parse/convert) |
| 32bpp DIB compositing model (doc 11) | `haxial-core` (surface/ink contracts) + backends |
| Font pipeline / `.fnt` (docs 03, fonts/) | `haxial-compat` (parse) + `haxial-core` (text contracts) |
| Part/skin directory + state→part map (doc 24 §8) | `haxial-compat` (on-disk 512-slot format) + `haxial-ui` (D7 state tables) |
| 9-slice / fill / gradient / fallback blit model (doc 22) | `haxial-core` surface operations (D8) + backends |
| Appearance install/invalidation protocol (docs 20, 25) | `haxial-ui` lifecycle (D10); section loaders in `haxial-compat` |
| Widget class registry + per-class state (docs 18, 24) | `haxial-ui` widget model (D11) |
