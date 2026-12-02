# Haxial Authoring Architecture — Version 1

**Milestone:** S3.1E — Authoring architecture consolidation and final ratification (CLOSED)
**Status:** Approved architecture, consolidated from the owner's collaborative review of S3.1E decisions E1–E19 and conflicts C1–C12 (2026-11-30) and completed by the owner's final ratification (2026-11-30): the recommended details previously marked [R] are ratified to [A], and diagnostic conventions, architectural dependency auditing, and layered external-change detection are approved. Remaining open details are classified in §22; none is silently decided. **S3.1E is closed.**
**Supersedes:** the S3.1E proposal `corpus/Haxial-S3.1E-Authoring-Tools-Architecture-Proposal.md`, which is preserved as a historical record. Where the proposal conflicts with this document, this document governs.
**Complements:** `modern-haxial-ui-architecture.md`, `HUI-v1-specification.md`, `HCF-v1-specification.md`, `HAP-v3-specification.md`, `FNT-v3-specification.md`; workspace decisions D17–D35 in `corpus/docs/architecture/rust-workspace.md`.

## 1. Scope and authority

This document is the definitive authoring architecture for the official editor
applications (`haxial-uiedit`, `haxial-appearanceedit`, `haxial-fontedit`) and
the shared authoring infrastructure they and the runtime framework use:
document adapters, transactional history, selection and views, properties,
clipboard, bitmap/pixel editing, animation, preview, validation, saving and
recovery, editor workspaces, extension points, and the legacy-migration and
compiler tools.

Labels: **[A]** approved by the owner in S3.1E review (2026-11-30);
**[P]** provisional (approved with an explicit re-evaluation condition);
**[R]** recommended detail during the consolidation phase — the owner's
final ratification (2026-11-30) resolved every item tracked for
ratification; they are now [A] (recorded in §22.3 and §24); **[O]** open
(not decided; reported in §22/§24).

Normative scope: crate boundaries, module placement, feature gates (names,
defaults, and implications as ratified in §2.2), ownership, dependency
direction, identity model, preservation requirements, diagnostic
conventions (§11.1), dependency-auditing requirements (§17), and tool
scope. **Not** normative: Rust signatures, exact diagnostic identifiers,
dependency-audit implementation details, encoding layouts, algorithm
choices, or milestone sequencing. No dependency, implementation, crate
creation, manifest modification, or commit is authorized by this document.

Superseded proposals from the historical S3.1E document (for traceability):
standalone `haxial-editkit` / `haxial-editkit-ui` crates; the immutable
version-graph mandate; the RGBA8-normalized pixel document; the fixed 64 MiB
undo budget; the `vuu` migration subcommand; the `haxial-huic` executable
name; positional paths as identity fallbacks; the clipboard codec placed in a
shared controls crate.

## 2. Placement and feature gates (E1, E5, E7, E9)

### 2.1 Approved placement [A]

Shared, content-agnostic authoring infrastructure is implemented **inside the
existing crates** as feature-gated modules. No standalone editing, history,
animation, or clipboard crates are introduced.

| Module | Owner crate | Contents |
|---|---|---|
| `haxial_core::history` | `haxial-core` | Transaction history, undo/redo storage, budgets, saved-state tracking (§4) |
| `haxial_core::edit` | `haxial-core` | Command/transaction machinery, selection and identity mechanics, property mechanics, **headless transaction-aware bitmap operations** (§8.2), save/file machinery, document-change contracts and session reconciliation (§12), extension traits (§3–§7, §11–§12) |
| `haxial_core::animation` | `haxial-core` | Animation algebra: interpolation, easing, tweening, crossfades, sprite sequences, custom interpolators, deterministic clocks (§9) |
| `haxial_core::image` | `haxial-core` | General-purpose **native bitmap operations** and representations (palette operations, pixel operations, scaling and resampling, compositing, format conversion, quantization) and the foundational extensible image codec contracts (§8). **Independent of history and editing features; available without additional features; contains no transaction state and no UI** |
| `haxial-core` (foundational) | `haxial-core` | `PropValue` document-value contract and registered value types (§6); **structured diagnostic contracts and approved namespaces (§11.1)**. Available without additional features, independent of feature gates |
| `haxial_ui::edit` | `haxial-ui` | Framework editing infrastructure: runtime layout editing (HUI §13), timeline controls, inspector support, **visual bitmap authoring controls** and their integration with the headless transaction-aware operations of `haxial_core::edit` (§8.2), **visual preview tooling** (§10), transactional paste glue (§7) |
| `haxial_ui::animation` | `haxial-ui` | Runtime animation playback engine (single engine, HUI §10) |
| `haxial_ui::clipboard` | `haxial-ui` | Clipboard contract, **portable structured HCF payload codec**, representation selection, reference remapping (§7). Native clipboard interaction is delegated to platform integrations |

The modules are content-agnostic at the core level: they contain no HUI/HAP/
FNT types. Format-specific behavior lives in document adapters (§3) and the
editor application crates.

### 2.2 Feature gates [A — ratified 2026-11-30]

Gate names, defaults, and implications are **ratified** (final S3.1E review,
2026-11-30). Feature combinations remain **additive** and compatible with
Cargo feature unification.

`haxial-core`:

| Gate | Default | Implies |
|---|---|---|
| `history` | **off** | — |
| `edit` | **off** | `history` |
| `animation` | **off** | — |
| `image` | available without additional features (not feature-gated) | — |

`haxial-ui`:

| Gate | Default | Implies |
|---|---|---|
| `clipboard` | **on** | — (its structured payload codec uses `haxial-resource`, an unconditional `haxial-ui` dependency, not a gate effect) |
| `animation` | **on** | `haxial-core/animation` |
| `edit` | **off** | `haxial-core/edit` (which in turn enables `haxial-core/history`) |

**Non-implications (ratified):** `haxial-ui/edit` does **not** implicitly
enable `haxial-ui/clipboard` or `haxial-ui/animation`. Enabling `edit` only
pulls in `haxial-core/edit` → `haxial-core/history`.

Consequences:

- Editing features are **disabled by default** in all consumers; the official
  editors enable `haxial-ui/edit` (E1).
- Animation is **enabled by default in `haxial-ui`** (E9): runtime playback is
  available to all framework consumers; the core algebra is pulled in via
  feature forwarding.
- The clipboard is **enabled by default and independent of editing
  features** (E7, ratified): a runtime application can copy/paste without
  enabling `edit`, and enabling `edit` does not force the clipboard on.
- The `image` module (core) and the foundational `PropValue` and diagnostic
  contracts are available **without any feature gate** — they are base
  capabilities, not authoring capabilities.
- **Authoring controls requiring multiple capabilities are conditionally
  available** when the corresponding features are enabled (e.g., a visual
  bitmap editor requires `edit` + `image`; timeline controls require `edit`
  + `animation`).
- **Disabled capabilities must not cause silent loss of serialized document
  content**: document parsing and serialization live in the model crates and
  are independent of the editing/animation/clipboard gates; disabling a gate
  removes authoring tooling, never document data or its serializability.
- Headless consumers (tools, model tests) use the core modules directly
  without any UI dependency.

## 3. Document adapters (E3)

### 3.1 Authoritative models, capability-based adapters [A]

Each editor operates **directly on the authoritative public model API** for
its document type, through a capability-based adapter. There is no parallel
editor-only document model (HUI §2: "`haxial-uiedit` consumes the public
document API, not a competing editor-only model") and **no mandatory
universal node hierarchy**: an adapter exposes exactly the capabilities the
shared machinery requires, in the shape of its own model.

| Editor | Authoritative model API | Owner crate |
|---|---|---|
| `haxial-uiedit` | Public HUI document API (design pending — §22.2) | `haxial-ui` |
| `haxial-appearanceedit` | HAP v3 model API (HAP §17) | `haxial-ui` |
| `haxial-fontedit` | FNT v3 model API (FNT §14) | `haxial-font` |

### 3.2 Capability surface

The shared machinery requires adapters to provide: read/inspect; transactional
mutation (§4); identity mapping (§5); property declarations and origin (§6);
operation-specific and staged validation access (§11); serialization including
unknown-content access (§11); preview snapshot publication (§10); reference
tables for asset management (§10, §14).

**Promotion guideline** [A — corrected 2026-12-02 per owner review]:
shared-infrastructure placement in `haxial-core` is determined by **logical
ownership, domain independence, API coherence, and demonstrated or
reasonably anticipated reuse** — multiple existing consumers are **not** a
mandatory prerequisite. Where an abstraction fails for one document type,
the editor specializes inside its own crate — editors never depend on each
other, so a specialized path cannot break another editor.

*(Correction record: the consolidated text made more than one consumer a
mandatory requirement before generalizing a mechanism. That stronger
requirement was not approved by the owner; it is withdrawn and replaced by
the guideline above. Editor independence and domain-specific specialization
are unchanged.)*

## 4. History and transactions (E4, E19)

### 4.1 Transactional editing [A]

Editing is transactional. The machinery supports:

- **Commands**: reversible operations (or operations with an undo context).
- **Transactions**: the undo unit; batch one or more commands; support
  **interactive transactions** (begin/commit/cancel while in progress),
  **coalescing** (a continuous gesture updates one logical transaction),
  **cancellation**, and **rollback** (a failed validation rolls the
  transaction back; the model is never exposed half-edited).
- **Saved-state checkpoints**: the last-saved state is tracked as a
  checkpoint **independent of history** (dirty state survives history
  eviction).

One transaction engine serves all consumers: editor authoring, runtime layout
/HUD editing (modern architecture §6.2, HUI §13: shared editing/undo/reset
mechanisms), and profile application.

### 4.2 Flexible history representation [A]

The history **representation is deliberately not mandated**. Implementations
may use reversible commands, deltas, structural sharing, snapshots, or
hybrids, chosen per document type and operation class. The S3.1E proposal's
mandate of an immutable version graph is superseded: it is one permitted
representation, not a requirement. Observable behavior (undo/redo semantics,
coalescing, rollback, checkpoint integrity) is normative; the data
representation is not.

### 4.3 Budgets and oversized operations (E19) [A]

- Budgets are **configurable per document and application-wide** (count and
  byte dimensions). There is **no universal fixed budget**; the S3.1E
  proposal's fixed 64 MiB figure is superseded.
- **Adaptive representations**: the history may change representation
  (e.g., command list → snapshot fallback for pixel-heavy operations) as
  operations accumulate.
- **Shared-allocation accounting** where practical: immutable data shared
  between versions or with the saved state is not double-counted against the
  budget.
- **Explicit oversized-operation policies**: an operation exceeding the
  remaining budget must produce an explicit outcome (warn, degrade
  representation, or require user direction). Undo is **never silently
  disabled**; any reduction of history depth is visible to the user.

## 5. Identity, selection, and views (E6)

### 5.1 Three distinct identity classes [A]

1. **Session-scoped authoring identity** — identifies an object within one
   editing session. Created and owned by the session; not serialized; never
   persisted. Selection and live editing key off this identity.
2. **Persistent name** — the model's own persistent identity (HUI persistent
   instance names and scopes, HUI §4; HAP `(resource type, identifier)`,
   HAP §2.1; FNT face/strike/glyph IDs, FNT §4–§7). Serialized; used for
   designer references, profiles, and cross-document operations.
3. **Runtime handle** — opaque generational per-context identity (modern
   architecture §3). Never used for selection keys, persistence, or
   serialization.

The three are distinct and must not be conflated. **Positional paths are
diagnostic references only** (diagnostics, panel display, debugging) — they
are **not** identity fallbacks. The S3.1E proposal's path-fallback selection
keying is superseded.

### 5.2 Selection and synchronized views [A]

- A document session may host **independent selection contexts** (for
  example, canvas selection, tree/outline selection, and timeline selection
  are separate contexts that share the session's document state).
- **Synchronized authoring views**: multiple windows or panels may present
  the same session; document state, dirty state, and history are shared and
  stay synchronized across views.
- Selection survives undo/redo by re-resolving session identities against the
  restored state; objects that no longer exist are dropped from the selection
  with a diagnostic.
- Adapters provide the mapping among the three identity classes and the
  persistent-name resolution rules of their model.

## 6. Properties and `PropValue` (E5)

### 6.1 Foundational value contract [A]

The foundational document-value contract belongs in **`haxial-core`**:
`PropValue`, the representation of a property value shared by the HUI value
grammar (HUI §3), HAP typed property values (HAP §10), the property
mechanism, inspectors, and clipboard payloads.

`PropValue` is **extensible through registered value types**: a value type is
registered with its name, constraints/validation, and property-editor hooks.
Core provides the small built-in set (booleans, integers, signed 26.6
fixed-point values, logical lengths, durations, ratios, enums, strings,
colors, sizes, insets, references, lists, structures); `haxial-ui` registers
HUI-specific types (binding descriptors, image origins, variant references);
`haxial-font` registers font-specific types as needed.

### 6.2 Domain models remain primary [A]

Registered value types extend `PropValue`; they do **not** replace strongly
typed domain models. Domain models keep their native typed fields; `PropValue`
is the contract for property-level interchange (inspection, editing,
clipboard, profiles). A document type whose model is adequately typed is not
required to expose its entire state as a generic property map.

### 6.3 Property semantics

Property origin (authored / inherited / overridden) and reset-to-inherited
(HUI §9) are mechanism concerns of `haxial_core::edit`; property declarations
(names, types, defaults, editability, groups, ordering, localization keys)
come from adapter-provided schemas (widget schemas via the `haxial-ui`
registry — modern architecture §11; HAP style schemas — HAP §10; FNT field
metadata). Single-selection exposes the full property set; multi-selection
exposes common properties with mixed-value marking.

The property inspector is built on `haxial-ui`'s `property_grid` widget and
custom property editors (§13). **Dependency recorded (C12):** the inspector's
completeness depends on `property_grid` and the custom-property-editor
infrastructure being implemented in S3.3.

## 7. Clipboard (E7, C8)

### 7.1 Contract placement [A — codec placement ratified 2026-11-30]

General clipboard contracts belong in **`haxial_ui::clipboard`**,
**independent of editing features** (§2.2). The module owns:

- the payload model and representation selection;
- the **portable structured HCF payload codec** (ratified: placed in
  `haxial_ui::clipboard`, not in platform integrations);
- reference remapping for cross-document paste;
- the contract that platform integrations implement for native clipboard
  interaction.

**Native clipboard behavior is delegated to platform integrations** (Win32
first, D6; AppKit only if and when that backend exists — it is a potential
backend, not an authorized milestone, §18). Platform integrations register
native formats and perform platform reads/writes; they do not define payload
semantics.

### 7.2 Payloads and representations [A]

- **Multiple simultaneous representations**: one clipboard entry may carry
  several representations at once (e.g., structured payload + plain text +
  image); consumers select by preference and capability.
- **Structured HCF payloads**: versioned, typed sections following the HCF
  contract conventions (FourCC sections, little-endian, versioned sections,
  canonical ordering, deterministic serialization — HCF §2/§5/§11). The exact
  container framing (whether a full HCF header/directory or a lighter
  section-based framing) is an **open encoding detail** [O].
- **Interoperable formats**: plain-text and image representations interoperate
  with non-Haxial applications; exact format choices are an open detail [O].
- Payload families (v1): document fragment (model subtree + source span for
  HUI text — a fragment remains re-parseable text, HUI §3), image (native
  bitmap + palette + mask, §8), text, resource (whole HAP or FNT resource,
  e.g., fontedit → appearanceedit `EMBD` flow, HAP §12–§13).
- **Reference remapping**: pasting into another document remaps identity
  references against the target document's namespacing/registry; collisions
  are resolved deterministically with diagnostics.
- **Transactional paste**: paste executes as one transaction with undo/redo
  and rollback on validation failure. The transactional glue lives in
  `haxial_ui::edit`; `haxial_ui::clipboard` itself has no editing dependency
  (the direction is `edit` → `clipboard`, never the reverse).

### 7.3 Compatibility (C8) [A]

Clipboard payload compatibility is **additive and versioned**: sections are
never reinterpreted; evolution adds sections and versions only. Cross-app and
cross-restart exchange must remain safe under this rule.

## 8. Bitmap model, pixel operations, and image codecs (E8, E18)

### 8.1 Authoritative native representations [A]

Editable bitmap content **preserves the authoritative native
representations**. Editing documents are **not normalized to RGBA8** (the
S3.1E proposal's RGBA8 working buffer is superseded). The native set is the
union of the resource formats:

| Representation | Source formats |
|---|---|
| Indexed 1/2/4/8 bits (index buffer + palette) | HAP `IMAG` tags 17/18/20/24 (HAP §5) |
| Coverage masks at 1/2/4/8 bits | HAP `IMAG` tags 1/2/4/8; FNT `GLYP` tags 1–4 (HAP §5, FNT §7) |
| RGB24 (24-bit RGB; HAP wire tag "RGB8") | HAP `IMAG` tag 32 (HAP §5) |
| RGBA32 (32-bit RGBA; HAP wire tag "RGBA8") | HAP `IMAG` tag 33; FNT `GLYP` tag 5 (HAP §5, FNT §7) |

Terminology note: HAP's wire tag names "RGB8"/"RGBA8" denote the 24-bit and
32-bit formats above (recorded in HAP §5 for consistency).

An editable bitmap document is an **explicit pixel format + buffer +
palette (where applicable) + coverage mask plane (where applicable)** that
matches the native resource representation, so that edits round-trip to the
resource without implicit format change.

### 8.2 Operations and ownership [A — placement ratified 2026-11-30]

**`haxial_core::image` owns general-purpose bitmap representations and
manipulation**, including:

- **Native palette editing**: index-level palette operations (edit, reorder,
  duplicate, swap, transparency assignment) on the native palette.
- **Pixel operations** at native bit depth: brush/eraser (size, shape,
  opacity; nearest-neighbor default for pixel art), fills, region selection,
  mask operations.
- **Scaling and resampling** (declared; nearest-neighbor default for pixel
  art; resampling modes explicit).
- **Compositing** (layering and alpha operations at native depth).
- **Explicit format conversion**: format changes are declared operations with
  defined behavior; exact when the target representation is representable.
- **Quantization** and other **explicit lossy operations** (dithering,
  lossy resize): always user-initiated, explicitly labeled, never default,
  and reported in diagnostics/transaction metadata.

The `image` module is **independent of history and editing features** and is
**available without additional features** (§2.2); it holds no transaction
state and no UI.

**Transaction-aware editing** (undo/redo integration of bitmap operations,
including snapshot fallback under the §4 budget rules) belongs in
**`haxial_core::edit`** — `image` supplies the pure operations; `edit` wraps
them as commands/transactions. **Visual bitmap authoring controls** (the
canvas, tools, and tool user experience) belong in **`haxial_ui::edit`**.
Conversion to and from on-resource encodings (HAP `IMAG`/`DATA`, FNT
`GLYP`/`DATA`) is owned by the resource model crates (`haxial-ui` for HAP,
`haxial-font` for FNT).

### 8.3 Image codec contract (E18) [A — contract placement ratified 2026-11-30; codec implementations O]

- **Foundational extensible image codec contracts belong in
  `haxial_core::image`** (ratified): an `ImageCodec` capability — decode
  bytes → native bitmap representation (+ palette/mask) and encode ← — is
  **usable without visual editing or transaction history** (headless
  import/export, tools, conformance).
- **Actual external codec implementations remain optional and independently
  selectable**: concrete decoders/encoders (and any dependencies they
  require) are not baked into `haxial-core`; they are selected and enabled
  independently per consumer.
- **PNG is the primary interchange format** (preferred; consistent with HUI
  §9).
- **Considered for approval** (each is a separate dependency decision under
  the standing dependency policy; none is approved by this document or by
  format approval): BMP, JPEG, static WebP, static GIF, TGA.
- **TGA import/export and DDS import/export are explicitly considered for
  game-development use** [O — recorded per E18; selection and any
  dependencies require separate owner approval].
- **DDS-specific compressed texture representations remain deferred**
  (E18, ratified 2026-11-30): DDS must not be forced into the editable
  bitmap model, and no new resource representation is authorized by this
  document.
- **No codec dependencies are approved** by this document.

## 9. Animation (E9)

| Layer | Module | Contents |
|---|---|---|
| Algebra | `haxial_core::animation` | Keyframes, tracks, interpolation (step/discrete, linear, bitmap crossfade, registered custom), easing (linear, stepped, cubic Bezier, registered custom), tweening, sprite animation (frame sequences, unequal frame durations, crossfade weights — HUI §10), deterministic clocks (real, simulation, **manual** — manual supports deterministic conformance and scrubbing); pure evaluation (`sample(track, t) → value`) with no widget, backend, or UI dependency |
| Playback | `haxial_ui::animation` | The **single runtime playback engine** for HAP, HUI, components, individual widgets, and Rust-created animations (HUI §10); integration with invalidation (only affected properties invalidated); reduced-motion policies; host-supplied clocks; no per-frame application callbacks for declarative playback; Bevy time integration must not require an independent loop (HUI §10) |
| Timeline controls | `haxial_ui::edit` | Reusable visual timeline/keyframe/curve/frame/trigger editing controls and the manual-clock scrubber (HUI §10: "Designers provide shared timeline/keyframe/curve/frame/trigger editing and live preview") |

The timeline is **neither a standalone executable nor a standalone crate**
[E9]. Gating: `animation` is feature-gated and **enabled by default in
`haxial-ui`**; the core algebra is pulled in via feature forwarding (§2.2).
Open encoding/semantic items remain with HUI §19 (blending arithmetic,
sprite-sheet representation, scheduler and clock APIs).

## 10. Preview (E10, C1)

### 10.1 Multiple contexts per process [A, C1 resolved]

**A process may host multiple `UiContext`s** (owner ruling, S3.1E; recorded
in modern architecture §4). Each context is **thread-affine**; the host
schedules ticks across contexts. This resolves C1: the capability the
isolated-preview design requires was not previously stated in the approved
architecture text; it is now recorded as approved.

### 10.2 Preview contexts [A]

- **Independent, thread-affine preview contexts**: each preview runs in its
  own `UiContext`; previews do not share widget identity, state, appearance
  selection, or handler registries with the editor UI or with each other
  (HUI §17.2; HUI §6: missing sources/handlers produce diagnostics, not
  invented values).
- **Shared immutable resources where safe**: validated immutable definitions
  (`CompiledUiDocument`, HAP immutable snapshots, FNT validated views,
  backend-independent prepared resources) may be shared across contexts;
  mutable runtime state is strictly per-context (HUI §17.2: reusable across
  instantiations with independent mutable state).
- **Incremental updates**: on transaction commit the preview applies a
  diff-based update against its previous state (identity-stable per §5); a
  full re-instantiation is a permitted fallback. The input to any update is a
  validated immutable snapshot (HAP §16: "Mutable editor models publish
  validated immutable preview snapshots").
- **Design and interaction modes**: *design* mode is non-interactive
  inspection with editing overlays; *interaction* mode routes simulated user
  input to the preview so authored behavior can be exercised without the
  host application.
- **Mock handlers**: in previews, document actions and bindings resolve to
  explicit mock handlers registered by the editor (observable test state,
  no-op with diagnostics, or scripted values) — never to the host
  application's real handlers.
- **Configurable preview environments**: locale, presentation variant,
  reduced motion, available size (responsive conditions, HUI §13), DPI and
  size previews (HAP §16), window selection, font/UI scale (HAP §14 runtime
  preferences).
- **Backend-independent offscreen rendering**: previews must be renderable to
  an offscreen buffer (export, screenshots, conformance) without a visible
  window; the contract is backend-independent, backends supply the surface.

**Gate placement [A — ratified 2026-11-30]**: **base preview capabilities are
independent of authoring features** — multiple independent thread-affine
contexts, immutable-resource sharing, incremental updates, and
backend-independent offscreen rendering are framework-base capabilities,
ungated (not behind `edit`). **Visual preview tooling** (the preview host
API as an authoring surface, design/interaction modes, mock-handler
registry, environment configuration) belongs under the
`haxial-ui/edit` gate, since its consumers are editors and design-time
hosting.

## 11. Diagnostics, validation, and save policy (E11)

### 11.1 Diagnostic conventions [A — ratified 2026-11-30]

**Foundational structured diagnostic contracts belong in `haxial-core`,
independently of feature gates** (available to every crate, gated or not).
Structured diagnostics **complement** strongly typed Rust `Error` types and
`Result` contracts — they do not replace them: a fallible operation still
returns a typed `Result`/`Error`; the diagnostic is the structured,
namespace-tagged, presentable record carried alongside or derived from it.

- **Approved diagnostic namespaces**: `CORE`, `HCF`, `HAP`, `FNT`, `HUI`,
  `HUL`, `UI`, `EDIT`, `IMG`, `ANIM`, `COMPAT`, `MIGRATE`, `HUIC`. Backend
  and third-party namespaces are **extensible** (additional namespaces may be
  registered without conflict).
- **Stable, machine-readable identifiers**: diagnostic identifiers are stable
  and machine-readable; human-readable messages may evolve or be localized
  without changing the identifier.
- **Carried fields**: severity, source location(s), related diagnostics, and
  optional corrective guidance (fix hints).
- **Exact identifiers and public type signatures remain deferred** (not
  frozen by this document).

### 11.2 Validation and save policy

- **Operation-specific validation**: each edit command validates its own
  preconditions (operation-specific), in addition to the staged document
  pipeline (syntax/container → structural → schema/type → reference/semantic
  → host capability, HUI §8) applied on load and compile.
- **Save policy**: **semantic errors must not universally prevent authoring
  saves**. An unfinished document may be saved when **serialization is safe**
  (tolerant editor mode, HUI §8). Saves are blocked only by: structural
  corruption that tolerant mode cannot represent; serialization that cannot
  preserve unknown content (then: archival copy or explicit user
  authorization); unknown required HCF sections (HCF rejection rules).
- **Strict production compilation** is a distinct, stricter mode (the
  `huic` strict path, HUI §8) — authoring saves never require strict-mode
  cleanness.
- **Unknown-content preservation**: owned by the **format-specific adapters**
  (C6) on top of the mechanism's opaque unknown-entry storage (tag + original
  bytes + location; the mechanism never interprets the bytes): HUI verbatim
  text spans (HUI §8); HAP DATA-prefix retention, append, and unsafe-save
  refusal (HAP §16); FNT stable-ID preservation and opaque sections (FNT
  §12); HCF §9 baseline.
- **Archival copying**: an unchanged archival copy is a first-class save path
  whenever semantic editing is unsafe (HUI §8, HCF §9, HAP §16).
- **Destructive recovery** always requires explicit user authorization
  (HAP §16).

## 12. Saving, autosave, and crash recovery (E12)

- **Atomic saving**: temp file in the same directory → flush/fsync → rename;
  no partially written document file.
- **Separate recovery snapshots**: recovery snapshots are a distinct artifact
  class from user-visible backups; each has its own policy.
- **Configurable autosave and backup policies**: interval and event triggers,
  retention (count/size), and locations are host-controlled (HUL §7: "Host
  controls storage location, selection and save policy").
- **Official-editor default [A recommended]**: **recovery-only autosave** —
  periodic recovery snapshots; the document file itself changes only on
  explicit user save.
- **External file-change detection (layered; ratified 2026-11-30)**:
  1. **Native filesystem notifications where available**, supplied by
     platform integrations.
  2. **Portable metadata-polling fallback** (std-only; requires no platform
     backend, no mandatory background thread, and no asynchronous runtime).
  3. **Timestamp, size, and file-identity comparison where supported** to
     confirm a notification/polling hit.
  4. **Content verification when metadata is ambiguous** (identical
     mtime/size but different bytes) before acting.

  Notifications **indicate possible changes, not authoritative file
  contents** — the editor verifies before reload/overwrite.
- **Document-change contracts and session reconciliation belong in
  `haxial_core::edit`**: the approved clean/dirty conflict handling, deletion
  and rename handling, referenced-resource invalidation, and recovery
  policies (E12) are preserved. **Automatic merging remains deferred.**
- **Redundant-reload suppression**: the editor suppresses reload prompts
  caused by its own atomic saves (self-inflicted change fingerprints are not
  treated as external changes).
- **Monitoring policy and polling frequency are controlled by the
  application.**
- **Crash recovery**: at startup, a recovery snapshot newer than the last
  good save offers restore; restoring is a destructive operation and requires
  explicit authorization.
- The same file machinery serves `.hul` profile autosave and atomic
  replacement (HUL §7) and the editors' own workspace documents (§15).

## 13. Extension points (E14, C9)

Public **capability-based** extension points, initially using **in-process
Rust registration** (compile-time or runtime-registered within the process):

| Extension point | Effect |
|---|---|
| Custom widget type + schema | Automatic palette entry, inspector entries, accessibility defaults, animatable-track declarations, appearance schema (modern architecture §10–§11, HUI §11) |
| Custom property editors | Per-value-type or per-property editing UI (HUI §11) |
| Canvas tools | Per widget/document type: canvas rendering, gizmos, editing operations (mechanism trait in core; registration by editors/applications) |
| Validators | Additional per-format, per-operation checks feeding the diagnostic pipeline (§11) |
| Interpolators / easings | Custom registrations into the animation algebra (§9) |
| Preview providers | Per document type, preview behavior and environment options (§10) |

Designer integration is **schema-driven**: the designer discovers registered
types, display names, categories, properties, ranges, defaults, sizing,
events/actions, and design-time previews from schemas (modern architecture
§11); it holds no hardcoded per-type editing knowledge.

**A stable binary plugin ABI is deferred** (modern architecture §10: future
dynamically loaded plugins use a versioned C ABI requiring separate design
before implementation).

**Licensing (C9)**: the editors are AGPL-covered applications; third-party
tooling crates that combine with the Haxial crates are independent works
under the Haxial Independent Application Exception and may retain their own
terms; user documents (`.hui`/`.hap`/`.fnt`) are data, not Covered Library.
This is a statement of the license text's structure, **not legal advice, and
no legal guarantee is made**. Original asset redistribution rights remain
unresolved (D11); editors must not bundle original assets without
authorization.

## 14. Editor applications

- **Executables [A]**: `haxial-uiedit`, `haxial-appearanceedit`,
  `haxial-fontedit` (crate names per D8; executables share the crate names).
- **Common structure**: `app` (host: registry construction, storage policy,
  file watching, crash-recovery startup, CLI open/profile arguments,
  workspace instantiation); `model` (the §3 adapter against the
  authoritative model API); `panels/tools` (editor-specific widgets built
  from the `haxial-ui` inventory + `haxial-ui::edit` reusable controls);
  `preview` (§10 adapter).
- **No editor depends on another editor**, and **no editor depends on
  `haxial-compat`** — legacy content reaches editors only as converted
  output from `haxial-migrate` (HUI §16/§18, §17 below).
- Editor-specific tooling (carried from the S3.1E proposal, unchanged in
  scope): uiedit — widget palette (registry-discovered), binding/action/
  variant/component/localization/accessibility editors, visual component
  extraction (HUI §5), responsive/variant preview controls (HUI §13);
  appearanceedit — nine-slice editor (draggable boundaries, region modes),
  gradient stop editor, brush/layer/decoration editors, state matrix,
  resize/DPI previews (HAP §16), embedded-font child sessions (§14, C7);
  fontedit — face/strike manager, glyph grid, CMAP editor, metrics editor,
  kerning editor, scale preview (FNT §14).
- Embedded-resource child editing sessions (C7): supported — a child
  document session with an **independent undo history**; changes apply to the
  parent **atomically through one parent transaction**; standalone
  extraction and replacement are supported; crash recovery covers both
  parent and child. Resource embedding (including FNT fonts within HAP,
  HAP §12–§13) is **strictly optional**; external, system, and built-in font
  references remain first-class alternatives (HAP §12). There are
  **no executable-to-executable dependencies** (a font is embedded or
  referenced; fontedit is never invoked by appearanceedit as a process).

## 15. Editor workspaces (E13 — PROVISIONAL [P])

- Official editors use **authored HUI workspace documents** (the editor's own
  UI, composed from the shared `haxial-ui` inventory and `haxial_ui::edit`
  controls) plus **HUL layout profiles** for dock arrangement, panel state,
  and zoom (HUL §7).
- **Separation of concerns**: the document session (open documents, dirty
  state, selection), application preferences (user settings), and the layout
  profile are three distinct persistence domains; document sessions and
  application preferences are **not** serialized into layout profiles.
- **Validated self-hosted workspace reloads are permitted**: the editor may
  reload its own workspace document; the reload is validated first, and
  failure retains the current workspace with a diagnostic (HUI §17.3 reload
  semantics).
- **Provisional [P]**: this workspace architecture is **re-evaluated after
  functional editor prototypes are available** (E13). It is not frozen;
  deviations found during prototyping are reported for owner review.

## 16. Tools (E2, E15)

| Tool | Executable | Scope |
|---|---|---|
| `haxial-migrate` | `haxial-migrate` | One-way legacy migration: **HAP v1/v2 → HAP v3** and **FNT v2 → FNT v3 only**. **%VUU/%MNU UI-resource migration is deferred indefinitely** (E2); the S3.1D import mapping remains a historical record only. **Batch conversion** (file lists/directories) with **structured conversion reports** (per-file results, unresolved information, lossy approximations — reports or sidecars, never HUI provenance blocks, HUI §16). Mapping tables per HAP §17 (AND/XOR cursor approximation reported, not claimed) and FNT §13 (stable IDs, documented mapping, ambiguous metadata reported). |
| `huic` | `huic` | HUI compiler CLI: **compile** (`.hui` + assets → `.huic`, HCF `%HUI`, HUI §17), **decompile** (`.huic` → `.hui`, HUI §17.3), **validate** (staged, HUI §8, strict mode), **inspect** (structure/sections/record summaries), **dependency enumeration** (imports, resources, registry references). Crate name and packaging remain open (HUI §2) [O]. |

Both tools are **headless**, consume the **authoritative library APIs**
(`haxial-migrate`: `haxial-compat` + the modern model crates; `huic`:
`haxial-ui`), are deterministic, and emit diagnostics with explicit exit
codes. Neither is a GUI application; neither depends on the other or on any
editor (no executable-to-executable dependencies).

## 17. Architectural dependency auditing (E16; ratified 2026-11-30)

### 17.1 Scope

**General architectural dependency enforcement is approved**, covering
**all approved crate and module boundaries** — not merely legacy
compatibility isolation. This includes the compat-isolation edges (§17.2),
crate-to-crate direction (D2/D3/D9/D11/D31), the "no editor depends on
another editor" rule (§14), the `edit` → `clipboard` direction (§7), feature
implication rules (§2.2), and module-level placement rules (codec in
`haxial_ui::clipboard` §7.1; bitmap operations and codec contracts in
`haxial_core::image` §8; transaction-aware editing in `haxial_core::edit`
§8.2; visual controls and preview tooling in `haxial_ui::edit` §10.2;
diagnostics foundational in `haxial-core` §11.1).

### 17.2 Prohibited legacy-compat edges

`haxial-compat` must not be a dependency (direct or transitive) of:
`haxial-core`, `haxial-resource`, `haxial-font`, `haxial-ui`, any backend
crate, any editor crate, or `huic`. The sole approved modern consumer of
`haxial-compat` is `haxial-migrate` (HUI §16). Modern runtimes and editors
must not require compatibility code or legacy-specific serialization
constructs (HUI §16/§18).

### 17.3 Enforcement methods [A — approved 2026-11-30]

General architectural dependency enforcement uses:

- **Cargo metadata** (resolved dependency graph);
- **Manifest inspection** (declared dependencies, features, target tables);
- **Feature-matrix checks** (verify feature implications and additivity,
  §2.2);
- **Target-specific checks** (platform-specific dependency tables);
- **Independent package builds** (build each package in isolation to catch
  implicit / feature-unified edges).

**Crate-level vs module-level.** Cargo metadata verifies **crate-level**
dependency edges (which crate depends on which). It **cannot** verify
**internal Rust module dependencies** (which module uses which, feature-
implication correctness, module placement). Module-level architectural
enforcement therefore additionally relies on manifest inspection, feature
analysis, and (where practical) source-level checks. The audit must
**distinguish** these two levels and must not over-claim crate-level
metadata as module-level proof.

**Reporting.** The audit reports **offending dependency chains and the
responsible features or targets** where applicable — not merely a yes/no.

**Consistency.** The same verification rules apply **locally and in CI**.

**Deferred.** Exact audit implementation remains deferred (tooling is an
implementation detail). **No additional dependencies are approved** by this
decision.

## 18. Platform and backend strategy (E17)

- **Separate, composable capabilities**: platform integration (windowing,
  input, native services — including the native clipboard, §7) and rendering
  are separate composable capabilities, integrated through feature gates
  (D3, D9, modern architecture §2.1/§4).
- **Continuous headless testing is required**: headless model/framework
  conformance (core, models, machinery, tools) runs continuously and precedes
  backend integration (HUI §18).
- **Win32 remains the behavioral and rendering reference** (D6): original-
  executable parity evidence comes from it.
- **wgpu provides the practical local graphical development path** on the
  development machine (Apple Silicon macOS), enabling local development of
  the editors and framework UI without a Windows runtime.
- **AppKit is a potential backend, not an authorized implementation
  milestone** (rust-workspace "future"; no design commitments, D10).
- **Exact backend sequencing is deferred to the roadmap revision** (C11).
- **Cross-compilation is never equated with native runtime verification**
  (modern architecture §13; roadmap standing rule): a Windows-target build
  does not establish Windows runtime behavior.

## 19. Editable models versus runtime instances

The separation stated independently by HUI §17.2, HAP §16, FNT §14, and D11
is enforced once, across all editors and tools:

| Layer | Owner | Mutability |
|---|---|---|
| Editable model (per document, via transactions) | editor, through `haxial_core::edit` + adapter | mutates only by transaction (§4) |
| Validated immutable snapshot (preview input) | model crate / machinery | immutable; regenerated per transaction |
| Compiled resources (`.huic` / `.hap` / `.fnt`) | `huic` / model crates | immutable runtime inputs (HUI §17.2) |
| Live instances (widgets, appearance snapshots) | `haxial-ui` runtime, per `UiContext` | runtime-mutable; never writes back to the model |
| Backend resources / caches | backends | runtime; never serialized (D11, HAP §15) |

The only model→instance direction is re-instantiation/incremental update;
the only instance→model direction is an **explicit user command** (for
example, baking a measured preview value into a property). Runtime
generational handles never enter the model (modern architecture §3, HUI §4).

## 20. Responsibility matrix

Legend: **O** owns/implements · **C** consumes/configures · — not involved.

| Area | haxial-core (gated modules) | haxial-ui (gated modules) | uiedit | appearanceedit | fontedit | haxial-migrate | huic |
|---|---|---|---|---|---|---|---|
| Transactions / history / budgets (§4) | **O** | C | C | C | C | — | — |
| Runtime HUD/docking editing (HUI §13) | C (mechanism) | **O** (`edit`) | C | C | C | — | — |
| Selection / identity / views (§5) | **O** (mechanism) | C | C | C | C | — | — |
| Property mechanism / `PropValue` (§6) | **O** | C | C | C | C | — | — |
| Document adapters (§3) | C (traits) | C (HUI public API) | **O** | **O** | **O** | C (models) | — |
| Clipboard (§7) | — | **O** (`clipboard`) | C | C | C | — | — |
| Native clipboard (backends) | — | C (contract) | — | — | — | — | — (win32 implements first) |
| Bitmap model / pixel ops (§8) | **O** (`image`: native bitmap ops + codec contracts; `edit`: headless transaction-aware bitmap ops) | **O** (`ui::edit`: visual controls + integration) | C (document images) | **O** (parts, nine-slice, variants) | **O** (glyphs) | C (import) | C (asset prep) |
| Image codecs (§8.3) | **O** (foundational contract in `image`; external impls optional) | C | C | C | C | C | C |
| Animation (§9) | **O** (algebra) | **O** (playback) / **O** (timeline controls, `edit`) | C | C (track values) | C | — | C (encode ANIM) |
| Preview (§10) | C | **O** (host tooling, `edit`; multi-context base) | **O** (doc previews) | **O** (state matrix, DPI) | **O** (text/glyph/scale) | — | — |
| Diagnostics (§11.1) | **O** (foundational contract + namespaces) | C | C | C | C | C (MIGRATE ns) | C (HUIC ns) |
| Validation / preservation (§11.2) | **O** (pipeline mechanics) | C (HUI stages) | C | C | C | C (reports) | C (strict mode) |
| Save / autosave / recovery (§12) | **O** (file machinery; `edit` owns change/reconciliation contracts) | C | C | C | C | C (batch I/O) | — |
| External file-change detection (§12) | **O** (contracts in `edit`) | C | C | C | C | — | — (platform integrations supply native notifications) |
| Workspaces / HUL profiles (§15) | C | C (HUL framework) | **O** (its workspace) | **O** | **O** | — | — |
| Extension points (§13) | **O** (traits) | C (registry) | C | C | C | — | — |
| HUI model / parse / validate | — | **O** | C | C (refs) | — | C (reports) | **O** (consume) |
| HAP model / appearance semantics | — | **O** | C | C | C (EMBD) | C | — |
| FNT v3 model | — | — | — | C (EMBD) | C | C | — |
| Legacy HAP/FNT parsing | — | — | — | — | — | **O** (via compat) | — |
| `.huic` compilation / decompile / inspect | — | C (library API) | C (build step) | — | — | — | **O** |
| Architectural dependency auditing (§17) | — (build/CI process; no runtime crate owner) | — | — | — | — | — | — |

## 21. Traceability matrix

### Decisions E1–E19

| ID | Decision (summary) | Spec section | rust-workspace | Document updates |
|---|---|---|---|---|
| E1 | Infrastructure in existing crates; `haxial_core::history`/`edit`, `haxial_ui::edit`; feature gates; editing off by default; no standalone editing/history crates | §2, §19 | D17 | modern arch §2.1, §6.2, §14 |
| E2 | Executables: three editors + `haxial-migrate` + `huic`; migration HAP/FNT only; VUU deferred indefinitely | §14, §16 | D18 | HUI §2, §16; HAP §17; FNT §13 |
| E3 | Capability-based adapters on authoritative model APIs; no parallel models; no mandatory universal hierarchy | §3 | D19 | HUI §2 |
| E4 | Transactional editing; flexible history representations; no immutable-graph mandate; interactive/coalescing/cancel/rollback/checkpoints | §4 | D20 | HAP §16 (pointer) |
| E5 | `PropValue` in `haxial-core`; registered extensible value types; typed domain models remain primary | §6 | D17 | — |
| E6 | Session identities ≠ persistent names ≠ runtime handles; paths diagnostic-only; independent selection contexts; synchronized views | §5 | D21 | — |
| E7 | Clipboard in `haxial_ui::clipboard`, edit-independent; native via backends; multi-representation; HCF payloads; remapping; transactional paste | §7 | D22 | HCF §13 |
| E8 | Native bitmap representations preserved; no RGBA8 normalization; native palette/mask editing; explicit conversion; explicit lossy ops | §8 | D23 | HAP §5 (terminology note) |
| E9 | `haxial_core::animation` algebra; `haxial_ui::animation` playback; `haxial_ui::edit` timeline controls; default-on in haxial-ui; not a standalone crate/executable | §9 | D24 | modern arch §9 (pointer); HUI §10 (pointer) |
| E10 | Independent thread-affine preview contexts; shared immutable resources where safe; incremental updates; design/interaction modes; mock handlers; configurable environments; offscreen; multiple contexts approved | §10 | D25 | modern arch §4, §13 |
| E11 | Structured diagnostics; operation-specific validation; semantic errors don't universally block saves; safe-serialization saves; strict production compile; preservation; archival copy; authorized destructive recovery | §11 | D26 | HUI §8 (consistent) |
| E12 | Atomic save; separate recovery snapshots; configurable autosave/backup; external-change detection; portable watching fallback; host storage; recovery-only autosave default | §12 | D27 | HUL (HUI §7, consistent) |
| E13 | **Provisional**: HUI workspace docs + HUL profiles; session/preferences/profile separation; validated self-hosted reloads; re-evaluate after prototypes | §15 | D28 | — |
| E14 | Capability-based extension points; schema-driven designer; in-process registration; binary ABI deferred | §13 | D29 | modern arch §10 (consistent) |
| E15 | `haxial-migrate` HAP/FNT, batch, structured reports; `huic` compile/decompile/validate/inspect/dependency-enumeration; headless; library APIs | §16 | D30 | HUI §2, §16 |
| E16 | Compat isolation: direct + transitive audit incl. optional/build/dev/platform deps; manifest-audit supplement; modern runtime/editors/backends/huic exclude compat | §17 | D31 | HUI §18 (pointer) |
| E17 | Composable platform/rendering; continuous headless testing; Win32 reference; wgpu local dev path; AppKit potential only; sequencing deferred; cross-compile ≠ runtime | §18 | D32 | modern arch §13 (consistent) |

### Conflicts C1–C12

| ID | Resolution | Recorded in |
|---|---|---|
| C1 | Resolved: multiple `UiContext`s per process is approved (owner ruling); recorded in modern arch §4 and D25 | §10.1; modern arch §4; D25 |
| C2 | Mitigated by feature-gated modules in `haxial-core`/`haxial-ui` (edit machinery does not inflate default builds) | §2, §22.4; D17 |
| C3 | Applied: approved architecture (this document, D17–D35) is distinguished from unfinished encoding details (HUI §19, HCF §15, HAP/FNT review checklists); no approved decision is described as awaiting approval | §1, §22.2; all updated doc status lines |
| C4 | Resolved by E17: headless-first development; wgpu local graphical path; Win32 reference; environment requirements confirmed at milestone kickoff, not worked around | §18; D32 |
| C5 | Resolved by capability-based adapters (§3.2 promotion guideline) and content-agnostic machinery | §3, §22.4 |
| C6 | Format-specific adapters own unknown-content preservation and safe serialization; mechanism stores opaque entries only | §11 |
| C7 | Embedded-resource child sessions: independent child histories; atomic application through parent transactions; standalone extraction/replacement; crash recovery; embedding strictly optional; external/system/built-in references first-class; no executable-to-executable dependencies | §14 |
| C8 | Additive, versioned clipboard compatibility using HCF contracts | §7.3 |
| C9 | AGPLv3 + Independent Application Exception applied; no overstated legal guarantees; original asset redistribution rights remain unresolved | §13 |
| C10 | Public HUI document API design is the next separate design task (not started here) | §22.2 |
| C11 | Implementation sequencing is a separate roadmap revision (not started here) | §22.2 |
| C12 | Property inspector dependency on `property_grid` + custom property editor infrastructure recorded | §6.3, §22.4 |

### Final ratifications (2026-11-30)

| Item | Ratified content | Spec section | rust-workspace |
|---|---|---|---|
| Document reconciliation | Multiple independent UiContexts per process; RGB8/RGBA8 = RGB24/RGBA32 storage terminology (wire tags unchanged); `haxial-resource` in the planned crate map; %VUU/%MNU UI-resource conversion deferred indefinitely; base preview capabilities independent of authoring features, visual preview tooling under `haxial_ui::edit`; portable structured clipboard codec in `haxial_ui::clipboard`, native clipboard interaction delegated to platform integrations | §7.1, §8.1, §10.1, §10.2; HAP §5; HUI §16; rust-workspace map | D18, D22, D25 (updated) |
| Image operations and codecs | `haxial_core::image` owns general native bitmap operations and representations (palette, scaling, resampling, compositing, conversion, quantization); independent of history/editing; available without features; foundational codec contracts in `haxial_core::image`; external codec implementations optional and independently selectable; headless transaction-aware bitmap operations in `haxial_core::edit`; visual bitmap controls and their integration in `haxial_ui::edit`; TGA and DDS import/export remain approved design considerations (no dependency approved); DDS-specific compressed texture representations deferred pending separate design | §8.2, §8.3 | D23 (updated) |
| Feature gates | Ratified names/defaults/implications: core `history`/`edit`/`animation` off, `image` ungated; ui `clipboard` on, `animation` on, `edit` off; `edit` does not imply `clipboard`/`animation`; additive and unification-compatible; no silent loss of serialized content | §2.2 | D17 (updated) |
| Diagnostic conventions | Foundational contract in `haxial-core` (ungated); approved namespaces CORE/HCF/HAP/FNT/HUI/HUL/UI/EDIT/IMG/ANIM/COMPAT/MIGRATE/HUIC; extensible; stable machine-readable IDs; complement (not replace) Result | §11.1 | D33 (new) |
| Architectural dependency auditing | All approved crate + module boundaries (not merely compat); five methods (metadata, manifest, feature-matrix, target-specific, independent builds); crate-level vs module-level distinction; report offending chains + features/targets; consistent local+CI; impl deferred; no new deps | §17 | D34 (new); D31 (compat instance) |
| External file-change detection | Layered (native notifications, portable polling fallback, metadata comparison, content verification); notifications not authoritative; contracts/reconciliation in `haxial_core::edit`; native impls from platform integrations; no mandatory background thread/async; app controls policy/frequency; suppress own atomic-save reloads; auto-merge deferred | §12 | D35 (new); D27 (updated) |

## 22. Classifications

### 22.1 Provisional (approved with re-evaluation)

- **D28 / §15** — editor workspace architecture (E13): re-evaluate after
  functional editor prototypes exist.

### 22.2 Deferred (acknowledged; not started by this consolidation)

| Item | Owner context |
|---|---|
| Public HUI document API design (demand-side requirements: §3, §5, §6, §10, §11) | Next separate design task (C10), before S3.3 `haxial-ui` implementation |
| S3 milestone roadmap revision (sequencing, environment confirmations) | Separate roadmap revision (C11) |
| HUL grammar and migration API | HUI §19 open encoding item |
| Stable binary plugin ABI | Modern architecture §10 (E14 defers it) |
| Image codec dependencies (PNG primary; BMP/JPEG/WebP/GIF/TGA considered; TGA and DDS import/export considered for game development) | Separate dependency approvals under the standing policy (E18); external codec implementations remain optional and independently selectable (§8.3) |
| DDS-specific compressed texture representations | Deferred (E18, ratified 2026-11-30); no new resource representations authorized (§8.3) |
| Backend sequencing (Win32 reference vs wgpu local path ordering) | Roadmap revision (E17) |
| %VUU/%MNU legacy UI-resource migration | Deferred indefinitely (E2); S3.1D import mapping is historical |
| Clipboard structured-payload container framing | Open encoding detail (§7.2 [O]) |
| `huic` crate name and packaging | HUI §2 (open) [O] |
| Automatic document merging | Deferred (ratified 2026-11-30, §12) |
| Exact diagnostic identifiers and public type signatures | Deferred (ratified 2026-11-30, §11.1) |
| Exact dependency-audit implementation (tooling) | Deferred (ratified 2026-11-30, §17.3) |

### 22.3 Recommended details — all ratified in the final S3.1E review (2026-11-30)

The following details were tracked as [R] during consolidation. The owner's
final ratification resolved every one; they are now [A].

| Item | Ratified decision | Section |
|---|---|---|
| Feature gate names / defaults / implications | core: `history`/`edit`/`animation` off, `image` ungated; ui: `clipboard` on, `animation` on, `edit` off; `edit` does not imply `clipboard`/`animation`; additive; no silent content loss | §2.2 |
| `haxial-ui/clipboard` default | **on** | §2.2 |
| Shared bitmap operations placement | `haxial_core::image` (general reps/ops + foundational codec contracts; independent of history/editing; available without features) | §8.2 |
| Preview tooling gate placement | Base preview independent of authoring features (ungated); visual tooling under `haxial-ui/edit` | §10.2 |
| Clipboard payload codec placement | `haxial_ui::clipboard` (portable); native interaction in platform integrations | §7.1 |
| Diagnostic conventions | Foundational contract in `haxial-core` (ungated); approved namespaces; extensible; stable machine-readable IDs; complement Result | §11.1 |
| Dependency-audit mechanism | General enforcement over all crate + module boundaries; five methods; crate-level vs module-level distinction; report offending chains; local+CI consistent; impl deferred; no new deps | §17 |
| File watching / change detection | Layered (native notifications, portable polling fallback, metadata comparison, content verification); notifications not authoritative; contracts in `haxial_core::edit`; no mandatory background thread/async; app controls policy/frequency; suppress own atomic-save reloads; auto-merge deferred | §12 |

### 22.4 Remaining implementation risks

- **`haxial-ui` growth** (C2): HUI document + HAP semantics + runtime +
  built-ins concentrate in one crate; feature-gated modules keep the
  non-editing default build small; framework compile time is on the editors'
  critical path (accepted).
- **Adapter generality** (C5): three very different models stress one
  machinery; mitigated by the promotion guideline and per-editor
  specialization.
- **Per-format preservation correctness** (C6): HUI spans, HAP DATA-prefix
  rules, FNT stable IDs, HCF opaque sections must each be implemented and
  conformance-tested correctly (HUI §18 Preservation row).
- **Embedded child-session complexity** (C7): independent child history +
  atomic parent application + recovery is the most complex editing feature;
  keep embedding optional.
- **Inspector dependency** (C12): inspector completeness is blocked by
  `property_grid` + custom property editor infrastructure (S3.3); outline,
  tabs, canvas, timeline, and diagnostics are not.
- **Draft encoding churn** (C3): the architecture depends on model APIs, not
  frozen bytes; encoding review items (HUI §19, HCF §15, HAP/FNT
  checklists) may change encodings without changing this architecture.
- **Development environment** (C4 → E17): editor GUI development requires a
  graphical backend (wgpu path); until then, headless harnesses.
- **Module-level architectural enforcement** (§17): Cargo metadata cannot
  verify internal module dependencies; module-level enforcement relies on
  manifest/feature analysis and (where practical) source checks, which are
  less automated than crate-level checks. Accept the weaker guarantee and
  prefer explicit feature/module boundaries that are checkable.

## 23. Consistency verification notes

- **Crate boundaries**: this document creates no crates and no modules
  beyond those already placed. `haxial_core::image`, the foundational
  `PropValue`/diagnostic contracts, the change-reconciliation contracts in
  `haxial_core::edit`, and the `haxial-ui` modules are all inside approved
  existing/planned crates; the editors and tools are the already-approved
  application/tool names (D8, E2).
- **Feature gates**: §2.2 is the single, ratified gate table. Defaults (core
  history/edit/animation off, image ungated; ui clipboard/animation on, edit
  off) and implications (ui edit → core edit → core history; ui animation →
  core animation) are internally consistent; `haxial-ui/edit` does **not**
  imply `clipboard` or `animation`; features are additive under Cargo
  unification; disabling a capability never silently loses serialized
  document content (parsing/serialization are gate-independent).
- **Ownership**: D11's five resource-ownership boundaries are unchanged;
  HAP §17 and FNT §14 crate ownership statements are unchanged; §19 restates
  the model/instance split without new owners. `haxial_core::image` owns
  bitmap reps/ops/codec contracts and is independent of history/editing;
  transaction-aware editing is in `haxial_core::edit`; visual bitmap and
  preview tooling are in `haxial_ui::edit` (§8.2, §10.2).
- **Diagnostics**: the foundational contract is in `haxial-core` (ungated);
  the approved namespaces are a fixed, extensible set (§11.1); diagnostics
  complement (not replace) typed `Result`/`Error`.
- **Dependency direction**: acyclic; the only new dependency relationships
  implied are feature forwarding inside approved crates and
  `haxial-migrate` → `haxial-compat` (the approved HUI §16 tool). General
  dependency auditing over all crate and module boundaries is required
  (§17); prohibited compat edges enumerated in §17.2.
- **Resource preservation**: §11.2/§8 are consistent with HCF §9, HAP §16,
  FNT §12, and HUI §8; §8.1 matches HAP §5 and FNT §7 format tables exactly
  (terminology note recorded in HAP §5).
- **Historical record**: the superseded S3.1E proposal is preserved in
  `corpus/` with a supersession banner; no active specification carries the
  superseded recommendations (standalone edit crates, RGBA8 normalization,
  fixed budget, vuu subcommand, path-fallback identity).

## 24. Open items and newly discovered conflicts

Per the S3.1E restriction, the following were **discovered during
consolidation and reported**. The owner's final ratification (2026-11-30)
**resolved all eight**; they are recorded here as resolved for the audit
trail. **No genuinely unresolved contradiction remains in the ratified
architecture.**

1. **Clipboard feature default** — **RESOLVED**: `haxial-ui/clipboard` is
   **on** by default (§2.2, ratified).
2. **Shared bitmap operations placement** — **RESOLVED**:
   `haxial_core::image` owns general bitmap representations, manipulation,
   and the foundational codec contracts; independent of history/editing
   (§8.2/§8.3, ratified).
3. **Preview tooling gate placement** — **RESOLVED**: base preview
   capabilities are independent of authoring features (ungated); visual
   preview tooling is under `haxial-ui/edit` (§10.2, ratified).
4. **Terminology: HAP wire tags vs E8 names** — **RESOLVED**: HAP §5 tags
   32/33 "RGB8"/"RGBA8" correspond to RGB24/RGBA32 storage terminology; wire
   tags unchanged (§8.1, HAP §5, ratified).
5. **Multiple-contexts documentation gap** — **RESOLVED**: multiple
   independent `UiContext`s per process are approved and recorded (modern
   arch §4, D25, ratified).
6. **`rust-workspace.md` crate map gap** — **RESOLVED**: `haxial-resource`
   belongs in the planned crate map (rust-workspace map, ratified).
7. **HUI §16 "embedded UI resources" scope** — **RESOLVED**: legacy
   %VUU/%MNU UI-resource conversion remains deferred indefinitely (HUI §16,
   D18, ratified).
8. **Clipboard payload codec placement** — **RESOLVED**: the portable
   structured HCF payload codec is in `haxial_ui::clipboard`; native
   clipboard interaction is delegated to platform integrations (§7.1,
   ratified).

**Remaining open (not contradictions; tracked in §22.2):** exact diagnostic
identifiers/type signatures, exact dependency-audit implementation,
clipboard structured-payload container framing, image codec dependencies,
DDS-specific compressed texture representations (TGA/DDS import/export remain
approved design considerations; no DDS implementation or dependency is
authorized), automatic document merging, the public HUI
document API design, and the S3 milestone roadmap revision — all deferred per
§22.2. **Provisional (not resolved; re-evaluate after prototypes):** the
editor workspace architecture (E13/D28, §15).
