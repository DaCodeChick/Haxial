# Rust Workspace Architecture — Design Decisions and Crate Map

Status: planning record for the Rust reimplementation of the Haxial
skinnable UI toolkit. All decisions here are **modern design choices or
proposals — not reverse-engineering findings** and must not be cited as RE
evidence. Updated after S3.1.1 (2026-11-29): a Rust workspace now exists
(`haxial-core`, `haxial-compat`; edition 2024, resolver 3,
`rust-version = "1.100"`, sole external dep `thiserror`). Updated after the
S3.1E authoring consolidation (2026-11-30): owner decisions D17–D32 recorded.
Updated after the **S3.1E final ratification (2026-11-30)**: decisions
D17–D35; all recommended details [R] ratified to [A]; diagnostic
conventions (D33), architectural dependency auditing (D34), and layered
external-change detection (D35) approved. **S3.1E is CLOSED.** Definitive
authoring architecture in `doc/authoring-architecture-v1.md`. See
`s3-1-1-correction-status.md` for implemented-versus-planned deltas.
Trait signatures are deliberately **not** finalized.

## Decision classification

| Class | Meaning |
|---|---|
| **Owner-approved** | Approved architectural direction (D1–D11, D17–D35). |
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
| `haxial-resource` | HCF v1 container mechanics (parsing, writing, validation, section access); no widget/font/appearance semantics | planned (not yet created) |
| `haxial-ui` | Public UI framework; widget model; modern appearance model + built-in appearances; runtime appearance management (D11, D15); feature-gated authoring infrastructure (D17, D22, D24, D25) | initial (S3.3) |

### Approved tools (executables; headless; no GUI)

| Crate/executable | Responsibility | Status |
|---|---|---|
| `haxial-migrate` (executable `haxial-migrate`) | One-way legacy migration: HAP v1/v2 → HAP v3 and FNT v2 → FNT v3 only; batch conversion; structured reports (D18, D30). %VUU/%MNU UI-resource migration deferred indefinitely (D18) | planned |
| `huic` (executable `huic`; crate name open) | HUI compiler CLI: compile, decompile, validate, inspect, dependency enumeration (D18, D30) | planned |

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
| `haxial-uiedit` | **New** UI designer for the modern framework (not a recovered historical app); executable `haxial-uiedit` | later |

S3.1E (D17–D35): the shared authoring infrastructure is feature-gated
modules inside `haxial-core` (`history`, `edit`, `animation`, `image`;
foundational `PropValue` and structured diagnostics) and `haxial-ui`
(`edit`, `animation`, `clipboard`); no standalone editing/history/
animation/clipboard crates. Ratified gates: core `history`/`edit`/
`animation` off by default, `image` ungated; ui `clipboard`/`animation` on
by default, `edit` off (ui `edit` does **not** imply `clipboard` or
`animation`). The S3.1E proposal's standalone `haxial-editkit` /
`haxial-editkit-ui` crate recommendation is superseded and not adopted.
Authoritative architecture: `doc/authoring-architecture-v1.md`.

Inclusion in this map is **not** a requirement to scaffold every crate
immediately; no empty placeholder crates for deferred functionality.

### Dependency direction (established, conceptual — not a Cargo manifest)

```text
haxial-ui
├── haxial-core (incl. feature-gated history/edit/animation modules, D17)
├── haxial-resource (HCF v1) ──► haxial-core
├── haxial-font (reserved; FNT v3) ──► haxial-core, haxial-resource
├── haxial-win32 (optional) ──► haxial-core
├── haxial-wgpu (optional) ──► haxial-core, haxial-winit ──► haxial-core
├── haxial-sdl (optional) ──► haxial-core
└── haxial-gilrs (optional) ──► haxial-core

haxial-compat ──► haxial-core   (IMPLEMENTED, S3.1.1: shared Rgb8,
                                 geometry/clip types, nine-slice split —
                                 the D4 "evaluate when justified" clause is
                                 satisfied by working consumers on both
                                 sides; still acyclic)

Editors (haxial-uiedit / haxial-appearanceedit / haxial-fontedit)
  ──► haxial-ui (with the `edit` feature), haxial-core, one backend;
      haxial-fontedit additionally ──► haxial-font. No editor depends on
      another editor, and no editor depends on haxial-compat (D31).

Tools: haxial-migrate ──► haxial-compat, haxial-resource, haxial-font,
  haxial-ui (the sole approved modern consumer of haxial-compat, D30/D31).
  huic ──► haxial-ui, haxial-core, haxial-resource (no compat, D31).

haxial-font (reserved; NOT scaffolded — legacy .fnt decoding is in
haxial-compat::fnt)

Prohibited edges (D31): no direct or transitive haxial-compat dependency
in haxial-core, haxial-resource, haxial-font, haxial-ui, any backend,
any editor, or huic (audited across optional features, build deps, dev
deps, and platform-specific deps).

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

## Decisions — S3.1E authoring consolidation and final ratification (owner-approved)

Recorded 2026-11-30 from the owner's collaborative review of the S3.1E
proposal decisions E1–E19 and conflicts C1–C12, and completed by the
owner's **final ratification (2026-11-30)**. The definitive, normative
consolidation is **`doc/authoring-architecture-v1.md`**; the entries below
are the workspace-level decisions in established format. The final
ratification (a) ratified every recommended detail [R] to [A], (b) approved
diagnostic conventions (D33), architectural dependency auditing (D34), and
layered external-change detection (D35), and (c) confirmed the document
reconciliations (multiple independent UiContexts per process; RGB8/RGBA8 =
RGB24/RGBA32 storage terminology with wire tags unchanged; `haxial-resource`
in the planned crate map; %VUU/%MNU UI-resource conversion deferred
indefinitely; base preview capabilities independent of authoring features
with visual preview tooling under `haxial-ui/edit`; portable structured
clipboard codec in `haxial_ui::clipboard` with native clipboard interaction
delegated to platform integrations). The historical proposal
`corpus/Haxial-S3.1E-Authoring-Tools-Architecture-Proposal.md` is superseded
where it conflicts (standalone edit crates, RGBA8 normalization, fixed 64 MiB
budget, `vuu` subcommand, `haxial-huic` executable name, path-fallback
identity, immutable version-graph mandate). **S3.1E is CLOSED.**

### D17 — Authoring infrastructure placement and feature gates (E1, E5)

(Owner-approved, S3.1E review, 2026-11-30.)

Shared, content-agnostic authoring infrastructure lives **inside existing
crates** as feature-gated modules. Do **not** introduce standalone editing
or history crates (the S3.1E proposal's `haxial-editkit` / `haxial-editkit-ui`
recommendation is superseded and not adopted).

- `haxial_core::history`: transaction history, undo/redo storage, budgets,
  saved-state tracking.
- `haxial_core::edit`: command/transaction machinery, selection and identity
  mechanics, property mechanics, save/file machinery, document-change
  contracts and session reconciliation, **headless transaction-aware bitmap
  operations** (D23), extension traits.
- `haxial_core::image`: general-purpose **native bitmap operations** and
  representations and the foundational extensible image codec contracts
  (independent of history/editing features; available without additional
  features; contains no transaction state and no UI — ratified 2026-11-30,
  D23).
- `haxial_ui::edit`: framework editing infrastructure (runtime layout/HUD
  editing per modern architecture §6.2, timeline controls, inspector
  support, preview host tooling, transactional paste glue).
- Foundational `PropValue` document-value contract (with extensible
  registered value types) belongs in `haxial-core`; strongly typed domain
  models remain primary — registered value types extend `PropValue`, they
  do not replace domain models with generic property maps.
- Feature gates (**ratified 2026-11-30**): `haxial-core` — `history` (off),
  `edit` (off; enables `history`), `animation` (off), `image` (available
  without additional features, not feature-gated). `haxial-ui` —
  `clipboard` (**on**), `animation` (**on**; enables
  `haxial-core/animation`), `edit` (off; enables `haxial-core/edit`, which
  in turn enables `haxial-core/history`). **`haxial-ui/edit` does not
  implicitly enable `clipboard` or `animation`.** Authoring controls
  requiring multiple capabilities are conditionally available when the
  corresponding features are enabled. Feature combinations remain additive
  and compatible with Cargo feature unification. **Disabled capabilities
  must not cause silent loss of serialized document content**
  (parsing/serialization are gate-independent). See
  `doc/authoring-architecture-v1.md` §2.2.

### D18 — Official editor and tool executables (E2)

(Owner-approved, S3.1E review, 2026-11-30.)

Official executables: **`haxial-uiedit`**, **`haxial-appearanceedit`**,
**`haxial-fontedit`** (crate names per D8), **`haxial-migrate`**, and
**`huic`** (the HUI compiler CLI; crate name and packaging remain open per
HUI §2).

Legacy migration scope: **HAP and FNT only** (HAP v1/v2 → HAP v3, FNT v2 →
FNT v3). **%VUU/%MNU UI-resource migration is deferred indefinitely**; the
S3.1D import mapping for it remains a historical record, not a requirement.

### D19 — Capability-based document adapters (E3)

(Owner-approved, S3.1E review, 2026-11-30.)

Editors operate **directly on the authoritative public model APIs** through
capability-based document adapters: `haxial-uiedit` on the `haxial-ui`
public HUI document API (design is the next separate task, see D30 note and
`doc/authoring-architecture-v1.md` §22.2), `haxial-appearanceedit` on the
HAP v3 model API, `haxial-fontedit` on the `haxial-font` public font API.
No parallel editor-only document models; **no mandatory universal node
hierarchy** — adapters expose exactly the capabilities the shared machinery
requires, in the shape of their own model. Editors never depend on each
other; where a shared abstraction fails for one document type, specialize
inside that editor's crate.

### D20 — Transactional editing with flexible history (E4, E19)

(Owner-approved, S3.1E review, 2026-11-30.)

Editing is transactional. Supported: **reversible commands**, transactions
as undo units with **interactive transactions, coalescing, cancellation,
and rollback** (failed validation rolls back; the model is never exposed
half-edited), and **saved-state checkpoints** tracked independently of
history. The history **representation is not mandated**: reversible
commands, deltas, structural sharing, snapshots, or hybrids. The S3.1E
proposal's immutable version-graph mandate is superseded; it is one
permitted representation, not a requirement.

Budgets are **configurable per document and application-wide**; history may
use **adaptive representations**; use **shared-allocation accounting** where
practical; define **explicit oversized-operation policies**. There is **no
universal fixed budget** (the S3.1E proposal's fixed 64 MiB figure is
superseded). Undo is **never silently disabled**; any reduction of history
depth is visible. One engine serves editor authoring, runtime HUD/docking
editing (modern architecture §6.2, HUI §13), and profile application.

### D21 — Authoring identities and selection (E6)

(Owner-approved, S3.1E review, 2026-11-30.)

Three distinct identity classes: **session-scoped authoring identities**
(created by the editing session; not serialized), **persistent names**
(model-native: HUI persistent instance names/scopes, HAP (type, identifier),
FNT face/strike/glyph IDs; serialized), and **runtime handles** (opaque
generational per-context; never serialized or used as selection keys).
Do not conflate the three. **Positional paths are diagnostic references
only, not identity fallbacks** (the S3.1E proposal's path-fallback keying is
superseded). Support **independent selection contexts** per document session
and **synchronized authoring views** (multiple windows/panels on one
session share document state, dirty state, and history).

### D22 — Clipboard contracts (E7)

(Owner-approved, S3.1E review, 2026-11-30.)

General clipboard contracts belong in **`haxial_ui::clipboard`**,
independent of editing features (the direction is `edit` → `clipboard`,
never the reverse). The **portable structured HCF payload codec belongs in
`haxial_ui::clipboard`** (ratified 2026-11-30); **native clipboard
interaction is delegated to platform integrations** (Win32 first per D6;
AppKit only if that backend exists — it is potential, not an authorized
milestone). Support **multiple simultaneous representations** per clipboard
entry, **structured HCF payloads** (versioned, following HCF contract
conventions; container framing is an open encoding detail),
**interoperable formats**, **reference remapping** for cross-document paste,
and **transactional paste operations** (paste as one transaction with
rollback; the glue lives in `haxial_ui::edit`). Compatibility is
**additive and versioned** (C8): sections are never reinterpreted.

### D23 — Authoritative native bitmap representations and codecs (E8, E18)

(Owner-approved, S3.1E review, 2026-11-30.)

Preserve the **authoritative native bitmap representations**: Indexed
1/2/4/8 bits, coverage masks at 1/2/4/8 bits, RGB24 (HAP wire tag "RGB8"),
and RGBA32 (HAP wire tag "RGBA8"). Do **not** normalize editing documents
to RGBA8 (the S3.1E proposal's RGBA8 working buffer is superseded). Support
**native palette editing**, pixel operations at native depth, **explicit
format conversion**, and **explicit lossy operations** (always
user-initiated and labeled).

**`haxial_core::image` owns general-purpose bitmap representations and
manipulation** (palette operations, scaling, resampling, compositing,
format conversion, quantization) **and the foundational extensible image
codec contracts** (ratified 2026-11-30). The `image` module is
**independent of history and editing features** and **available without
additional features**. **Actual external codec implementations remain
optional and independently selectable** (not baked into `haxial-core`).
**Transaction-aware editing** (undo/redo integration of bitmap operations)
belongs in `haxial_core::edit`; **visual bitmap authoring controls** belong
in `haxial_ui::edit`. **PNG is the primary interchange format.** BMP, JPEG,
static WebP, static GIF, and TGA are considered; **TGA import/export and
DDS import/export are explicitly considered for game-development use**;
selection and any dependencies require separate owner approval. **DDS-
specific compressed texture representations remain deferred**; do not force
DDS into the editable bitmap model and do not authorize new resource
representations prematurely. **No codec dependencies are approved** by this
decision. See `doc/authoring-architecture-v1.md` §8.2–§8.3.

### D24 — Animation layering (E9)

(Owner-approved, S3.1E review, 2026-11-30.)

- `haxial_core::animation`: generic animation **algebra** — interpolation,
  easing, tweening, crossfades, sprite animation, custom interpolators,
  deterministic clocks (real, simulation, manual); pure evaluation with no
  widget/backend dependency.
- `haxial_ui::animation`: **runtime playback** — the single shared engine
  for HAP/HUI/components/widgets/Rust-created animations (HUI §10).
- `haxial_ui::edit`: **reusable visual timeline controls** (timeline/
  keyframe/curve/frame/trigger editing, manual-clock scrubbing; HUI §10).

Animation is **feature-gated and enabled by default in `haxial-ui`**. The
timeline is **neither a standalone executable nor a standalone crate**.

### D25 — Preview contexts and multiple contexts per process (E10, C1)

(Owner-approved, S3.1E review, 2026-11-30.)

**A process may host multiple `UiContext`s**; each context is
thread-affine and the host schedules ticks. This capability is approved
(owner ruling resolving C1; the modern architecture text previously did not
state it explicitly and has been updated to record it).

Preview contexts are **independent and thread-affine**; **share immutable
resources where safe** (validated immutable definitions across contexts;
mutable runtime state strictly per-context); apply **incremental updates**
(identity-stable diffs; full re-instantiation as fallback); support
**design and interaction modes**, **mock handlers** (previews never reach
host application handlers), **configurable preview environments** (locale,
variant, reduced motion, available size, DPI/size, scale), and
**backend-independent offscreen rendering**. **Gate placement (ratified
2026-11-30): base preview capabilities are independent of authoring
features** (multiple independent thread-affine contexts, immutable-resource
sharing, incremental updates, and offscreen rendering are ungated
framework-base capabilities); **visual preview tooling** (preview host API
as an authoring surface, design/interaction modes, mock-handler registry,
environment configuration) belongs under the `haxial-ui/edit` gate. See
`doc/authoring-architecture-v1.md` §10.2.

### D26 — Validation and save policy (E11)

(Owner-approved, S3.1E review, 2026-11-30.)

Structured diagnostics and **operation-specific validation** (each command
validates its own preconditions, in addition to the staged document
pipeline, HUI §8). **Semantic errors must not universally prevent authoring
saves**: permit unfinished documents to be saved when **serialization is
safe** (tolerant editor mode). **Strict production compilation** is a
distinct stricter mode (`huic`). Required throughout: unknown-content
preservation (owned by format-specific adapters on the mechanism's opaque
unknown-entry storage), **archival copying** as a first-class save path,
and **explicit authorization for destructive recovery**. Saves are blocked
only by structural corruption tolerant mode cannot represent, unpreservable
unknown content (then archival copy or explicit authorization), and unknown
required HCF sections (HCF rules).

### D27 — Saving, autosave, and crash recovery (E12)

(Owner-approved, S3.1E review, 2026-11-30.)

**Atomic saving** (temp file, fsync, rename); **separate recovery
snapshots** (distinct artifact class from user backups); **configurable
autosave and backup policies**; **external-change detection (layered,
ratified 2026-11-30)**: native filesystem notifications where available
(supplied by platform integrations) → portable metadata-polling fallback
(std-only; no mandatory background thread or asynchronous runtime) →
timestamp/size/file-identity comparison where supported → content
verification when metadata is ambiguous. Notifications indicate *possible*
changes, not authoritative contents. **Suppress redundant reload prompts
from the editor's own atomic saves.** Document-change contracts and session
reconciliation belong in `haxial_core::edit` (D35). **Host-controlled
storage** and monitoring policy/polling frequency. **Recovery-only
autosave is the recommended official-editor default**: periodic recovery
snapshots; the document file changes only on explicit user save. The same
file machinery serves HUL profile autosave/atomic replacement (HUL §7).
**Automatic merging remains deferred.**

### D28 — Editor workspaces (E13) — PROVISIONAL

(Owner-approved as **provisional**, S3.1E review, 2026-11-30.)

Official editors use **authored HUI workspace documents** and **HUL layout
profiles**. Keep the **document session** (open documents, dirty state),
**application preferences** (user settings), and **layout profiles**
separate — sessions and preferences are not serialized into layout
profiles. **Permit validated self-hosted workspace reloads** (validated
first; failure retains the current workspace). **Re-evaluate this
architecture after functional editor prototypes are available**; it is not
frozen, and deviations found during prototyping are reported for owner
review.

### D29 — Editor extension points (E14)

(Owner-approved, S3.1E review, 2026-11-30.)

Public **capability-based extension points** with **schema-driven designer
integration**: custom widgets (typed schema, automatic palette/inspector/
a11y/animation-track integration), custom **property editors**, **canvas
tools**, **validators**, custom **interpolators/easings**, and **preview
providers**. **Initial extensions use in-process Rust registration**
(consistent with modern architecture §10). **Stable binary plugin ABI
design is deferred** (modern architecture §10 requires separate design
before implementation).

### D30 — Migration and compiler tools (E15)

(Owner-approved, S3.1E review, 2026-11-30.)

- `haxial-migrate`: **one-way HAP/FNT migration** (per D18 scope),
  including **batch conversion** and **structured reports** (per-file
  results, unresolved information, lossy approximations; reports or
  sidecars, never HUI provenance blocks, HUI §16).
- `huic`: supports **compile, decompile, validate, inspect, and dependency
  enumeration** (HUI §17/§17.3).

Both **consume authoritative library APIs** and **operate headlessly**;
neither is a GUI application; neither depends on the other or on any
editor. (The public HUI document API that `haxial-uiedit` and `huic`
consume is the next separate design task — C10; implementation sequencing
is a separate roadmap revision — C11.)

### D31 — Legacy compatibility isolation enforcement (E16)

(Owner-approved, S3.1E review, 2026-11-30.)

Enforce legacy compatibility isolation through **direct and transitive
dependency graph auditing**, including **optional features, build
dependencies, development dependencies, and platform-specific
dependencies**. **Supplement Cargo metadata analysis with manifest auditing
where necessary** (feature unification and dev-dependency paths can reveal
otherwise-invisible edges). The **modern runtime, editors, backends, and
`huic` must not depend on `haxial-compat`**; the sole approved modern
consumer is `haxial-migrate` (HUI §16). Modern runtimes and editors must
not require compatibility code or legacy-specific serialization constructs
(HUI §16/§18).

### D32 — Platform and backend strategy for development and reference (E17)

(Owner-approved, S3.1E review, 2026-11-30.)

Keep **platform integration and rendering as separate composable
capabilities** (feature-gated per D3/D9). **Continuous headless testing is
required** (headless model/framework conformance precedes backend
integration, HUI §18). **Win32 remains the behavioral reference** (D6);
**wgpu provides the practical local graphical development path on macOS**.
**AppKit is a potential backend, not an authorized implementation
milestone** (D10 stands). **Exact backend sequencing is deferred to the
roadmap revision** (C11). **Never equate cross-compilation with native
runtime verification** (modern architecture §13; roadmap standing rule).

### D33 — Diagnostic conventions

(Owner-approved, S3.1E final ratification, 2026-11-30.)

**Foundational structured diagnostic contracts belong in `haxial-core`,
independently of feature gates** (available to every crate, gated or not).
Structured diagnostics **complement** strongly typed Rust `Error` types and
`Result` contracts; they do not replace them (a fallible operation still
returns a typed `Result`/`Error`; the diagnostic is the structured,
namespace-tagged record carried alongside or derived from it).

- **Approved diagnostic namespaces**: `CORE`, `HCF`, `HAP`, `FNT`, `HUI`,
  `HUL`, `UI`, `EDIT`, `IMG`, `ANIM`, `COMPAT`, `MIGRATE`, `HUIC`. Backend
  and third-party namespaces are **extensible** (additional namespaces may
  be registered without conflict).
- Diagnostic identifiers must be **stable and machine-readable**;
  human-readable messages may evolve or be localized without changing the
  identifier.
- Diagnostics support **severity, source location(s), related diagnostics,
  and optional corrective guidance** (fix hints).
- **Exact identifiers and public type signatures remain deferred** (not
  frozen).

See `doc/authoring-architecture-v1.md` §11.1.

### D34 — Architectural dependency auditing

(Owner-approved, S3.1E final ratification, 2026-11-30.)

Approve **general architectural dependency enforcement** using: Cargo
metadata; manifest inspection; feature-matrix checks; target-specific
checks; and independent package builds. **Enforce all approved crate and
module boundaries, not merely legacy compatibility isolation** (D31 is the
compat-specific instance). **Report offending dependency chains and the
responsible features or targets** where applicable — not merely a yes/no.
Use **consistent verification rules locally and in CI**. **Distinguish
crate-level dependency auditing (Cargo metadata) from module-level
architectural enforcement** — Cargo metadata alone cannot verify internal
Rust module dependencies (which module uses which, feature-implication
correctness, module placement); module-level enforcement additionally relies
on manifest inspection, feature analysis, and (where practical) source-level
checks. **Exact audit implementation remains deferred** (tooling is an
implementation detail). **No additional dependencies are approved** by this
decision.

See `doc/authoring-architecture-v1.md` §17.

### D35 — External file-change detection

(Owner-approved, S3.1E final ratification, 2026-11-30.)

Approve **layered external-change detection**: (1) **native filesystem
notifications where available**, supplied by platform integrations; (2) a
**portable metadata-polling fallback** (requires no platform backend, no
mandatory background thread, and no asynchronous runtime); (3) **timestamp,
size, and file-identity comparison where supported**; (4) **content
verification when metadata is ambiguous**. **Notifications indicate possible
changes, not authoritative file contents** — the editor verifies before
acting. **Document-change contracts and session reconciliation belong in
`haxial_core::edit`** (the approved clean/dirty conflict handling, deletion
and rename handling, referenced-resource invalidation, and recovery policies
of D27 are preserved). **Suppress redundant reloads resulting from the
editor's own atomic saves.** **Applications control monitoring policy and
polling frequency.** **Automatic merging remains deferred.**

See `doc/authoring-architecture-v1.md` §12.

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
