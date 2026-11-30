# Rust Workspace Architecture — Design Decisions and Crate Map

Status: planning record for the Rust reimplementation of the Haxial
skinnable UI toolkit. All decisions here are **modern design choices or
proposals — not reverse-engineering findings** and must not be cited as RE
evidence. Updated after S3.1.1 (2026-11-29): a Rust workspace now exists
(`haxial-core`, `haxial-compat`; edition 2024, resolver 3,
`rust-version = "1.100"`, sole external dep `thiserror`). See
`s3-1-1-correction-status.md` for implemented-versus-planned deltas.
Trait signatures are deliberately **not** finalized.

## Decision classification

| Class | Meaning |
|---|---|
| **Owner-approved** | Approved architectural direction (D1–D11). |
| **Researcher proposal** | Drafted from S2 research, pending owner approval (D12–D16). |
| **Initial scope** | Crates for the S3.1–S3.5 implementation milestones. |
| **Planned / future** | Recorded; implementation order subject to owner approval. |
| **Prospective integration** | Possible future integration; no design commitments yet. |

## Complete workspace map

### Foundational and public framework crates (initial scope)

| Crate | Responsibility | Status |
|---|---|---|
| `haxial-core` | Backend-independent contracts, traits, supporting types (incl. shared geometry, D7) | initial (S3.1) |
| `haxial-compat` | Legacy format compatibility and conversion (`.hap` v1/v2, `.fnt`, built-in resource records) | initial (S3.1) |
| `haxial-font` | Modern Haxial font model + built-in fonts (D11). **Not scaffolded as of S3.1.1** — legacy `.fnt` *format decoding* is a `haxial-compat` concern (D4) and lives in `haxial-compat::fnt`; this crate remains reserved for the modern font model when a consumer exists | reserved (not yet created) |
| `haxial-ui` | Public UI framework; widget model; modern appearance model + built-in appearances; runtime appearance management (D11, D15) | initial (S3.3) |

### Backend and input crates

| Crate | Responsibility | Status |
|---|---|---|
| `haxial-win32` | Win32 platform and **reference** rendering backend (D6, D9) | initial — **first backend** (S3.2) |
| `haxial-wgpu` | Primary cross-platform GPU rendering backend (D3, D9) | planned (S3.5) |
| `haxial-winit` | Windowing, event loops, input, IME, application lifecycle (D9) | planned (S3.5) |
| `haxial-sdl` | SDL-based backend | future |
| `haxial-appkit` | macOS platform integration | future |
| `haxial-wayland` | Wayland platform integration (protocol, not a widget toolkit) | future |
| `haxial-x11` | X11 platform integration (protocol, not a widget toolkit) | future |
| `haxial-gilrs` | Gamepad/joystick input adapter (normalized input only) | future |

### Prospective integrations (not required for initial S3)

| Crate | Responsibility | Status |
|---|---|---|
| `haxial-ui-native` | Platform-native appearance/behavior extension (D10) | prospective |
| `haxial-bevy` | Bevy ecosystem integration (D10) | prospective |

### Applications

| Crate | Responsibility | Status |
|---|---|---|
| `haxial-appearanceedit` | Modern AppearanceEdit (recovered appearance editor) | S3.4 preview validation target; full app later |
| `haxial-fontedit` | Modern FontEdit (historical Haxial naming) | later |
| `haxial-uiedit` | **New** UI designer for the modern framework (not a recovered historical app) | later |

Inclusion in this map is **not** a requirement to scaffold every crate
immediately; no empty placeholder crates for deferred functionality.

### Dependency direction (established, conceptual — not a Cargo manifest)

```text
haxial-ui
├── haxial-core
├── haxial-win32 (optional)
│   └── haxial-core
├── haxial-wgpu (optional)
│   ├── haxial-core
│   └── haxial-winit
│       └── haxial-core
├── haxial-sdl (optional)
│   └── haxial-core
└── haxial-gilrs (optional)
    └── haxial-core

haxial-compat ──► haxial-core   (IMPLEMENTED, S3.1.1: shared Rgb8,
                                 geometry/clip types, nine-slice split —
                                 the D4 "evaluate when justified" clause is
                                 satisfied by working consumers on both
                                 sides; still acyclic)

haxial-font (reserved; NOT scaffolded — legacy .fnt decoding is in
haxial-compat::fnt)

Implemented workspace = { haxial-core, haxial-compat }.
```

All dependency relationships must remain **acyclic**.

## Decisions — owner-approved

### D1 — `haxial-core` (new)

Defines backend-independent contracts, traits, and any supporting types
**genuinely required by those contracts**. It must not become a miscellaneous
collection of shared utilities. Its precise contents are to be informed by
the completed research (widget model, resource model, rendering/ink
abstractions recovered in S1/S2) rather than prematurely designed.

### D2 — Backend crates implement the contracts

Backend crates (`haxial-win32`, `haxial-wgpu`, `haxial-sdl`, and any future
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

### D7 — Shared geometry in `haxial-core`

(Owner direction, recorded 2026-11-28 in S3.0.)

Backend-independent geometry belongs in `haxial-core`:

- Foundational types: `Point`, `Rect`, `Size` (where justified),
  `Insets` (where justified), and other supporting geometry types required
  by actual framework and backend contracts.
- Common geometry operations implemented **once** rather than duplicated
  across backends. Illustrative (not finalized) operations: intersection,
  union, containment, translation, clipping, inflation/deflation,
  coordinate transformations, scaling.
- Platform-specific geometry conversions belong within their respective
  backend crates.

Do **not** prematurely select integer vs floating-point representations,
rectangle conventions, or coordinate-system abstractions without
considering the recovered behavior and practical implementation
requirements (the recovered geometry is integer-based with a scale
numerator/denominator pair — see doc 19; that informs but does not decide
the representation).

The existing `haxial-compat` dependency constraint (D4) is **unchanged**:
shared geometry does not automatically justify making compatibility
parsing depend on `haxial-core`.

> **Implementation note (S3.1.1, 2026-11-29).** The condition D4 defers to
> has now occurred: the implemented `haxial-compat` consumes shared
> representations from `haxial-core` (`Rgb8`, `Rect`/`ClipStack`,
> `NineSliceSides` used by C-section headers and the 9-slice split), so
> `haxial-compat` depends on `haxial-core`. This is that clause being
> applied, not a change to D4; the constraint still forbids dependencies
> without demonstrated requirement.

### D8 — Editor naming and preservation scope

(Owner direction, recorded 2026-11-28 in S3.0.)

Application crate names are established:

| Previous proposed name | Correct name |
|---|---|
| haxial-skin-designer | **`haxial-appearanceedit`** |
| haxial-font-designer | **`haxial-fontedit`** |
| haxial-ui-designer | **`haxial-uiedit`** |

- AppearanceEdit and FontEdit retain the historical Haxial naming
  conventions.
- **UIEdit is a new application** developed for the modern Haxial
  framework. It is **not** a recovered historical Haxial application.

**SoundListEdit (deferred indefinitely):** the original SoundListEdit
application and audible UI feedback are deferred indefinitely and may never
be implemented. They are **not** requirements for S3 or the initial
framework. Do **not** introduce audio dependencies, audio backend
contracts, sound playback infrastructure, sound-list editing
infrastructure, or additional reverse-engineering requirements solely for
SoundListEdit. Preserve the possibility of future support without designing
infrastructure for hypothetical requirements.

### D9 — Backend and input architecture

(Owner direction, recorded 2026-11-28 in S3.0.)

Established and prospective backend/input crates and implementation
status:

| Crate | Responsibility | Status |
|---|---|---|
| `haxial-win32` | Win32 platform and reference rendering backend | **first backend** |
| `haxial-wgpu` | Primary cross-platform GPU backend | planned |
| `haxial-winit` | Windowing, event loops, input, IME, lifecycle integration | planned |
| `haxial-sdl` | SDL-based backend | future |
| `haxial-appkit` | macOS platform integration | future |
| `haxial-wayland` | Wayland platform integration | future |
| `haxial-x11` | X11 platform integration | future |
| `haxial-gilrs` | Gamepad and joystick input adapter | future |

Established dependency direction (conceptual, see workspace map):
`haxial-ui` → optional backends → `haxial-core`; `haxial-wgpu` →
`haxial-winit` → `haxial-core`.

**Mandatory dependency constraints:**

- Backend crates depend on `haxial-core`.
- Backend crates must not depend on `haxial-ui`.
- `haxial-ui` integrates concrete backends through optional dependencies
  and feature gates.
- `haxial-wgpu` depends on `haxial-winit`, **not the reverse**.
- `haxial-winit` must not depend on `haxial-wgpu`.
- `haxial-gilrs` must remain independent of the selected rendering
  backend.
- All dependencies must remain acyclic.

Whether the wgpu→winit dependency is mandatory or feature-gated remains an
implementation decision.

**Responsibility separation:**

- `haxial-winit` owns integration with winit's windowing, event-loop,
  input, IME, and application lifecycle facilities.
- `haxial-wgpu` owns GPU rendering, surface integration, and coordination
  with the windowing adapter.
- `haxial-gilrs` supplies normalized gamepad and joystick input.
- Controller-based focus navigation, widget activation, and other
  high-level UI behavior belong in `haxial-ui`, **not** in individual
  input adapters.

**Backend priority:** `haxial-win32` remains first (D6); Microsoft's
`windows` crate for bindings; Win32 establishes the initial behavioral and
rendering reference; Haxial remains a custom-rendered toolkit, not a
wrapper around standard Windows controls. `haxial-wgpu` remains the
intended primary cross-platform backend (D3). Do **not** introduce
Win32-specific types into public backend-independent contracts.

### D10 — Prospective native UI and Bevy integrations

(Owner direction, recorded 2026-11-28 in S3.0.)

**`haxial-ui-native` (prospective):** extension for platform-native
appearance and behavior. Do **not** prematurely decide whether it uses
native-themed custom rendering, actual native platform controls, or a
combination. AppKit, Wayland, and X11 integrations must **not** be
automatically treated as equivalent native widget systems: Wayland and X11
are platform protocols, not native widget toolkits. Exact dependency
relationships and implementation model remain future design decisions.

**`haxial-bevy` (prospective):** Bevy ecosystem integration comparable in
purpose to `bevy_egui`. Potential responsibilities: Bevy plugin
integration; Haxial rendering within Bevy applications; translation of
Bevy input events; ECS-facing integration; UI overlays; render-to-texture
UI; integration with Bevy-managed windows and rendering resources. Reuse
Bevy's existing facilities where appropriate: GPU device and queue,
rendering infrastructure, window management, keyboard/pointer input,
gamepad input, application lifecycle. Do **not** require standalone
`haxial-wgpu`, `haxial-winit`, or `haxial-gilrs` integrations when Bevy
already provides equivalent functionality. Avoid duplicate GPU devices,
competing event loops, and duplicate gamepad polling. Exact Bevy APIs,
dependency versions, and integration contracts remain future
implementation decisions.

**Neither integration is required for the initial S3 implementation.**

### D11 — Font architecture and compile-time instantiated resources

(Owner direction, recorded 2026-11-28 in S3.0.)

**`haxial-font` (established crate):** a separate workspace crate owning
the modern Haxial font model and associated font functionality, including
where appropriate: immutable font definitions; font faces; glyph lookup;
glyph metrics; bitmap glyph data; font measurement; backend-independent
font operations; built-in fonts. The precise boundary between font
measurement, text layout, and high-level widget text behavior is
established during implementation. Future conversion from modern font
formats (TrueType, OpenType) remains a design consideration; modern font
import is **not** required for the initial S3 vertical slice.

**Built-in appearances:** the built-in Haxial appearances belong in
`haxial-ui`. **Preserve all recovered built-in appearances.** Do **not**
optimize the resource model around a single built-in appearance merely
because one appears to be the historical default.

**Built-in fonts:** the recovered built-in fonts belong in
`haxial-font`: **Myoklonika, GrandMal, Panitaka, TonikKlonik**.
Myoklonika is the recovered historical default (doc 21).

**Compile-time instantiation:** the intended design is **not** merely to
expose embedded serialized resources as byte arrays. The preferred design
embeds resources with `include_bytes!` and instantiates usable immutable
font and appearance definitions **during compilation, where practical**.
Illustrative conceptual usage (**not** a finalized API):

```rust
pub const MYOKLONIKA: Font<'static> =
    Font::from_bytes(include_bytes!("../assets/Myoklonika.fnt"));
```

An analogous approach should be considered for built-in appearances.
Evaluate: compile-time validation; compile-time decoding of resource
metadata; immutable typed resource definitions; borrowed static data;
allocation-free access to embedded glyph and appearance data; canonical
resource identity; `const` vs `static` semantics; runtime construction of
equivalent externally loaded resources. A compile-time instantiated object
may reference immutable embedded data; it must **not** be a publicly
exposed byte slice disguised as a completed resource abstraction. Avoid
repeated runtime parsing of built-in resources where practical. Do **not**
compromise the modern resource representation solely to force constant
evaluation. If complete constant evaluation is impractical, document
alternatives such as build-time generated typed data — and do **not**
select such an alternative without evaluating the simpler approach first.

**Resource ownership boundaries** (preserve these distinctions):

1. Legacy serialized resource formats.
2. Modern immutable resource definitions.
3. Mutable runtime resource state.
4. Backend-specific rendering resources.
5. Rendering caches.

`haxial-compat` remains responsible for legacy compatibility and
conversion. `haxial-font` owns the modern font model. `haxial-ui` owns the
modern appearance model and runtime appearance management. Determine
dependency directions from actual technical requirements; do **not**
introduce dependency cycles or duplicate legacy parsers merely to
accommodate compile-time instantiation. The existing constraint against an
unjustified `haxial-compat` → `haxial-core` dependency (D4) **remains in
force**.

**Asset redistribution:** original resource redistribution rights remain
**unresolved**. Do **not** assume that extraction, possession, or
preservation authorizes public redistribution. Document the distinction
between local development fixtures and publicly distributable assets. Do
**not** add original binary assets to public repository history without
established authorization.

## Decisions — researcher proposals (pending owner approval)

Drafted from completed S2 research (S2 Batch V, V7, 2026-11-28); renumbered
D12–D16 and refined in S3.0 (2026-11-28) after the owner's D7–D11
directions were restored to the D7–D11 range. Like the owner-approved
decisions, these are **not RE findings**; each cites the research evidence
that motivates it, but the design choice itself is modern. They do not
authorize implementation or freeze signatures (D5 stands).

### D12 (proposed) — Data-driven state-to-resource resolution

Evidence: S2 V2.1-rem verified that the original embeds every
state→part-index mapping as **compile-time constants inside painter
functions** (no data-driven part-index storage exists; all code-referenced
part indices are literal loads — doc 24 §8). This made the original's
mapping recoverable only by per-function reverse engineering.

Proposal: represent widget-state→appearance-resource mappings through
explicit **data tables** in the modern model. Do **not** hardcode
historical numeric part indices throughout modern widget painters; legacy
numeric indices belong at the `haxial-compat` boundary. The modern
appearance model should be capable of representing equivalent **semantic
resource identities** without requiring the historical 512-slot directory
as its runtime storage model.

Preserve: state-dependent resource selection; orientation-dependent
variants; resource fallback; distinct rendering modes; verified historical
behavior.

Mapping statistics (final, doc 24 §8 — supersede any intermediate figures):
**115 code-referenced indices; 110/142 built-in slots populated with a
verified consumer (77%); 32 unverified populated indices (classified
nonblocking); 5 referenced-but-unpopulated indices.**

### D13 (proposed) — Backend-neutral rendering operations

Evidence: S2 rendering pipeline (doc 22) code-verified the recovered
rendering vocabulary: clipped bitmap blits; palette-based rendering
(1/2/4/8bpp part blobs); alpha compositing; repeated texture regions (tiled
flag); single-pixel-source stretching (per-row/per-column sample-fill);
nine-slice composition (corners 1:1 + alpha, edges repeat/stretch, center
stretch/solid-fill); sampled-pixel solid fills; H/V gradients (ext block);
and a universal **absent-part → colour fill fallback**.

Proposal: explicit rendering operations representing this vocabulary,
organized in three layers:

1. **Fundamental backend rendering primitives** (blit, fill, clear,
   surface access).
2. **Shared backend-independent composition algorithms** (nine-slice,
   tiling, gradient, fallback logic) — centralized where behavior must
   remain identical across backends.
3. **Optional backend-accelerated operations** — backends may provide
   efficient implementations without duplicating widget or appearance
   semantics.

Do **not** force GPU rendering into a CPU bitmap-surface architecture
merely because the original executable used GDI DIBs. Preserve recovered
arithmetic and behavior where required, including legacy blending
semantics, clipping, rounding, and resource fallback. Do **not** freeze
the complete rendering trait surface before practical validation.

### D14 (proposed) — Unicode-first text architecture

Evidence: S2 Batch F (doc 21, fully reconciled) established the original's
text path as **UTF-8**, with a two-generation font system (legacy 1/2bpp
bitmap `.fnt` glyph pools + v2 face blocks) rendered by a custom ink
blitter with no GDI text APIs.

Proposal: retain Unicode-first text processing. The **modern font model
belongs in `haxial-font`** (D11), not exclusively in `haxial-core` or
`haxial-compat`. Legacy bitmap fonts are compatible resource data, **not**
the sole definition of what a modern font can be. Keep separate: text
encoding; Unicode decoding; glyph selection; font metrics; text
measurement; text layout; glyph rendering; legacy font parsing; future
modern font conversion. Do **not** assume platform text APIs are required
by the core contracts. Do **not** conflate Unicode codepoints with glyph
identities, or assume all future fonts require one-to-one codepoint
mapping. (Any description relying on the superseded pre-V1 Batch F font
model is obsolete — doc 21 as reconciled is authoritative.)

### D15 (proposed) — Appearance invalidation and ownership

Evidence: S2 Batch E + V3 (docs 20, 25) confirmed the original keeps the
active appearance in **process globals** (g_appCurrent/g_appFallback),
with a fixed post-install sequence: section loads (parts, colours, icons,
inks, cursors) → `winMetricsResync` → `cursorCacheReset` → widget repaint.

Proposal: retain the explicit **appearance invalidation protocol**. The
modern runtime **must not** require process-global active appearance
state; appearance management belongs to the UI application or an
appropriate UI-owned context. Appearance changes must support: resource
replacement; metrics invalidation; layout invalidation (where required);
cursor cache invalidation; rendering cache invalidation; widget repaint.

Ownership: compatibility parsing/conversion in `haxial-compat`; runtime
appearance installation, ownership, invalidation, and repaint
orchestration in `haxial-ui`; backend-specific cache and resource
management within the relevant backend. Do **not** move modern runtime
appearance lifecycle management into the compatibility crate.

### D16 (proposed) — Widget state and registry model

Evidence: S2 state audits (docs 18–19, 24) recovered per-class
state-word semantics (SLDR hover bits 0x02/0x04; TIKB 5-bit state masked
0x3B through a jump table; list-row strip bits 0x01/0x02; part-state fills
0x01/0x02/0x08) and the 21-class widget registry (class+0x1C paint
dispatch; KNTR as the only class with a childCountFn; KNTR child array at
widget+0x38/count+0x3C).

Proposal: semantic widget state representations and registry-driven widget
construction. Do **not** assume every widget's state is representable by a
single mutually exclusive enum. Independent state dimensions may require:
bitflags; structured state; separate interaction and presentation states;
enums for mutually exclusive variants; or combinations. Preserve
meaningful distinctions between enabled, visible, focused, hovered,
pressed, selected, checked, and widget-specific state. Do **not**
reproduce historical object layouts, magic values, method tables, or
class-specific memory-management quirks as modern Rust requirements. The
modern widget tree should represent ownership and hierarchy safely. Avoid
unnecessary dynamic dispatch or abstraction where concrete Rust types are
sufficient, while preserving the ability to support custom widgets. The
exact widget registry and extension APIs remain implementation decisions.

## Runtime validation checklist (future — `haxial-win32`)

Checklist items to validate during S3 Win32-backend implementation
against the original executable's behavior. Derived from documented
research findings; not research findings themselves.

- **SLDR render-vs-press arithmetic discrepancy (S2 D-late, doc 19 §5.5,
  doc 17 §22.4; closure doc 23 §2.15):** the original's slider
  render/snap term is code-CONFIRMED as proportional to **max/value**
  (byte-verified at 0x42BA4E–0x42BA77 and the vertical branch; the
  trailing FPU "correction" idiom proven algebraically dead), which places
  the thumb past the track end for any value < max; the press mapping is
  the normal value/max mapping, and screenshots show mid-track thumbs the
  render term cannot produce. **Both the observed arithmetic and the
  expected value/max behavior are preserved in the research record;
  neither is selected as authoritative.** Resolution path: runtime
  capture of the original under separately authorized conditions, or
  comparison with another suitable historical build. Until resolved, the
  SLDR thumb-position formula is not implementation-ready; this must not
  block unrelated framework implementation.

## Naming correspondence to recovered entities (reference, non-normative)

| Recovered Haxial concept (see research/appearance-edit) | Modern home |
|---|---|
| Shared geometry (doc 19 geometry primitives) | `haxial-core` (D7) |
| Widget class registry / node model (doc 17 §6, §15) | `haxial-ui` (widget tree) + `haxial-core` (node/identity contracts) (D16) |
| `%VUU` window records / instance tables | `haxial-compat` (parse) + `haxial-ui` (runtime windows) |
| `%MNU` menus (doc 17 §8) | `haxial-compat` (parse) + `haxial-ui` (menu widgets) |
| HAP v1/v2 resource records, 9-slice, ink objects (docs 04, 14, 22) | `haxial-compat` (parse/convert) |
| 32bpp DIB compositing model (doc 11) | `haxial-core` (surface contracts) + backends (D13) |
| Font pipeline / `.fnt` (doc 21) | `haxial-font` (modern model, built-ins) + `haxial-compat` (legacy format) |
| Part/skin directory + state→part map (doc 24 §8) | `haxial-compat` (on-disk 512-slot format) + `haxial-ui` (semantic resource identities, D12) |
| 9-slice / fill / gradient / fallback blit model (doc 22) | `haxial-core` rendering operations (D13) + backends |
| Appearance install/invalidation protocol (docs 20, 25) | `haxial-ui` lifecycle (D15); section loaders in `haxial-compat` |
| Widget class registry + per-class state (docs 18, 24) | `haxial-ui` widget model (D16) |
| Built-in appearances (docs 04, 20) | `haxial-ui` (D11) |
| Built-in fonts: Myoklonika, GrandMal, Panitaka, TonikKlonik (doc 21) | `haxial-font` (D11) |
