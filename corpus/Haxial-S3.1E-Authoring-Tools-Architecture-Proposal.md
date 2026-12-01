# S3.1E — Authoring Tools Architecture (proposal)

> **SUPERSEDED (2026-11-30).** This proposal is superseded by
> `doc/authoring-architecture-v1.md` following the owner's collaborative
> review of decisions E1–E19 and conflicts C1–C12 (S3.1E consolidation;
> workspace decisions D17–D32 in
> `corpus/docs/architecture/rust-workspace.md`). It is preserved as a
> historical record; where it conflicts with the consolidated
> specification, the consolidated specification governs. In particular the
> standalone `haxial-editkit` / `haxial-editkit-ui` crates, the immutable
> version-graph mandate, the RGBA8-normalized pixel document, the fixed
> 64 MiB budget, the `vuu` migration subcommand, the `haxial-huic`
> executable name, and positional-path identity fallbacks are superseded.

**Archived export of the S3.1E design-phase response, 2026-11-30.**
**Repository state at time of writing:** HEAD `3302f4f` on `main`.
**Working tree at time of writing:** three uncommitted manifest changes from the
preliminary licensing task (root `Cargo.toml`, `crates/haxial-core/Cargo.toml`,
`crates/haxial-compat/Cargo.toml` — see §1).
**Status:** Collaborative design proposal for owner review. No implementation, no
new dependencies, no commits. Scope written to: `corpus/` only (owner-granted).

**Labels used throughout:**
- **[A]** = approved requirement (source cited in the document).
- **[Rn]** = recommendation made in this proposal (needs owner decision).
- **C1–C12** = conflicts / unresolved questions / risks (§6).
- **E1–E19** = numbered decisions requiring collaborative approval (§5).

---

# S3.1E — Authoring Tools Architecture

**Preflight.** HEAD `3302f4f`, clean tree at start. Reviewed: `LICENSE` (AGPL-3.0 + Haxial Independent Application Exception v1.0), all five manifests, `doc/{modern-haxial-ui-architecture, HCF-v1, HAP-v3, FNT-v3, HUI-v1}.md`, `corpus/docs/architecture/{rust-workspace, s3-implementation-roadmap, s3-handoff}.md`, and the archived S3.1D proposal. Labels: **[A]** approved requirement (cited), **[R]** new recommendation needing your decision. No implementation, no new dependencies, no commits.

---

## 1. Licensing metadata audit and verification (deliverable 1)

**Audit findings.**
- Root `LICENSE` reviewed, **not modified**: GNU AGPLv3 full text + "Haxial Independent Application Exception, Version 1.0" (a §7 additional permission; independent works combining with the Covered Library may use their own terms).
- No SPDX identifier represents "AGPL-3.0 + this exception," so an SPDX `license` field would misrepresent the terms. `license-file` is the correct mechanism, as you directed.
- Manifest audit: **no `license` or `license-file` fields existed in any manifest** (root, `haxial-core`, `haxial-compat`) — no conflicting declarations to resolve. No `authors`/copyright metadata invented (the LICENSE file carries the notices).

**Changes made** (3 files, +13/−1, uncommitted):
1. Root `Cargo.toml` `[workspace.package]`: `license-file = "LICENSE"` with a comment recording the rationale and verification.
2. `crates/haxial-core/Cargo.toml` and `crates/haxial-compat/Cargo.toml`: `license-file = { workspace = true }`.
3. Root `[workspace.dependencies]`: `haxial-core = { path = ..., version = "0.1.0" }` — a **pre-existing packaging defect surfaced during verification**, unrelated to licensing: `cargo package` requires a version requirement on path dependencies. Inert for in-workspace builds (all crates `publish = false`). Flagged for your ratification.

**Verification results** (cargo/rustc 1.100.0, aarch64-apple-darwin):
- Inheritance semantics empirically established in a throwaway workspace first: an inherited `license-file = "LICENSE"` is rebased per member — depth-1 members resolve to `../../LICENSE`, depth-2 to `../../../LICENSE` (Cargo resolves the value against the workspace root and re-expresses it relative to each member). Generalizes to any nesting depth.
- `cargo metadata`: both crates report `license = None`, `license_file = '../../LICENSE'` (no SPDX field set).
- `cargo package --list`: `LICENSE` is in the package file set of **both** crates.
- Full packaging: `haxial-core` packages **with verification** (temp build compiles); extracted `.crate` contains `LICENSE` at the package root, **byte-identical** to the root file.
- `haxial-compat` tarball generation is blocked by a **pre-existing, unrelated constraint**: cargo's upload preparation resolves the packaged manifest's `haxial-core = "0.1.0"` against the crates.io index, where the private sibling does not exist (inherent to the all-`publish = false` workspace; `--no-verify` does not skip this step). License-file resolution itself is verified for it via `--list` + metadata; the embedding mechanism is proven identical by the `haxial-core` tarball.
- Full workspace still green: `cargo check --workspace --all-targets` clean, `cargo fmt --check` clean, `cargo test --workspace` — all 7 test-result groups pass (76 tests, 0 failures), matching the S3.1.2 baseline.

---

## 2. What the approved documents already require of the editors

These are **approved requirements** the proposal must satisfy (citations short):

- **[A]** Component map: `haxial-uiedit` (visual UI design), `haxial-appearanceedit` (appearance resource editing and previews), `haxial-fontedit` (bitmap font editing); backends win32 (first) / wgpu+winit (planned) / bevy (prospective); editors "later," not scaffolded (arch §2.1; rust-workspace map; D8).
- **[A]** "Shared editing infrastructure serves game HUDs, desktop workspaces and the visual editors; applications choose editing UI and exposed capabilities" (arch §6.2) — the shared editing machinery is a *framework-level* concern, not merely an editor concern.
- **[A]** "The UI designer discovers registered types, display names, categories, palette icons, descriptions, typed editable properties/ranges/defaults, sizing, events/actions and design-time previews. Custom property editors are supported" (arch §11).
- **[A]** "AppearanceEdit consumes semantic schemas for editing and previews, supports multiple windows/dockable panels and uses shared runtime widgets" (arch §11); "FontEdit and UIEdit detailed architecture remain separate design work" — this document is that work.
- **[A]** HUI §2: `haxial-ui` owns document semantics, text parsing, compiled access/encoding, validation, instantiation; "haxial-uiedit consumes the public document API, not a competing editor-only model. Appearance/font editors share their respective resource models and reusable editing controls where practical"; a standalone compiler CLI is approved (name/packaging open); "No backend, editor or compatibility dependency may be required merely to parse a modern UI document"; both `.hui` and `.huic` are first-class runtime inputs.
- **[A]** HUI §8: strict vs **tolerant editor mode** (preserves unknown widgets/properties/sections/layout managers/components with diagnostic placeholders) vs inspection mode; "Offer unchanged archival copying when semantic editing is unsafe"; six-plus independently evolving version levels; registered migrations before instantiation.
- **[A]** HUI §10: "Designers provide shared timeline/keyframe/curve/frame/trigger editing and live preview"; manual clocks for deterministic tests and scrubbing; single shared animation engine across HAP/HUI/components/widgets.
- **[A]** HUI §9: "Designer exposes property origin, reset-to-inherited, extraction into reusable HAP, bitmap import, palette editing, nine-slice configuration and state previews with shared editing components where practical"; explicit image origins (`appearance:`/`document:`/`file:`/`registry:`); approved import formats PNG/BMP/JPEG/WebP/GIF/TGA with **"decoder dependencies are not approved by format approval."**
- **[A]** HUI §7 (HUL): unified profiles; "Host controls storage location, selection and save policy; framework supplies serialization, validation, application and migration"; debounced autosave and atomic replacement of profiles.
- **[A]** HUI §13: runtime docking editing "use[s] shared editing/undo/reset mechanisms."
- **[A]** HUI §16: "Legacy migration is strictly one-way through separate tools depending on `haxial-compat` and the modern resource/document APIs. Modern runtimes and editors MUST NOT require compatibility code or legacy-specific serialization constructs"; unresolved information belongs in conversion reports, not HUI provenance blocks. HUI §18 conformance: "Modern dependency graph excludes compat."
- **[A]** HUI §17.2: "Distinguish owned editable `UiDocument`, immutable binary-backed `CompiledUiDocument` and mutable live instances."
- **[A]** HAP v3 §16: "Mutable editor models publish validated immutable preview snapshots"; AppearanceEdit should offer bitmap/palette/mask editing, draggable nine-slice boundaries and region modes, gradient stop editing, procedural borders/radii/shadows, layered brushes, live widget states, resizing and DPI previews, custom widget schema integration, legacy import; unknown-section/DATA preservation rules (retain prefix, append, warn, offer unchanged save); "PNG import/export is editor functionality, not mandatory runtime decoding" (§5).
- **[A]** FNT v3 §14: "`haxial-fontedit`: mutable authoring model, validation and serialization through shared font APIs"; "Keep immutable runtime views separate from mutable editor builders."
- **[A]** HCF v1 §9: editors preserve unknown optional sections' exact stored bytes; recompute offsets; warn on unassessable dependencies; never silently discard.
- **[A]** D11 five ownership boundaries (legacy formats / modern immutable definitions / mutable runtime state / backend resources / caches); AGPL + exception (new `LICENSE`).

---

## 3. Proposed architecture

### 3.1 Layering and crate dependency structure (deliverable 3)

Two new shared crates, **no new external dependencies**, no editor-to-editor edges:

```text
  applications (no inter-editor dependencies)
 ┌───────────────────┬────────────────────────┬───────────────────┐
 │   haxial-uiedit   │  haxial-appearanceedit │   haxial-fontedit │
 └────────┬──────────┴───────────┬────────────┴─────────┬─────────┘
          │                      │                      │
 ┌────────▼──────────────────────▼──────────────────────▼─────────┐
 │ haxial-editkit-ui — shared editor widget set (inspector, tabs, │
 │ outline, canvas, pixel canvas, timeline, diagnostics, assets,  │
 │ preview host widget, clipboard codec, property-editor registry)│
 └────────────────────────────┬───────────────────────────────────┘
          ┌───────────────────┤
 ┌────────▼────────┐   ┌──────▼───────────────────────────────────┐
 │ haxial-editkit  │   │ haxial-ui (HUI document semantics + HAP  │
 │ headless kernel │◄──┤ appearance semantics + runtime framework)│
 └────────┬────────┘   └──────┬───────────────────────────────────┘
          │                   │          ┌──────────────┐
 ┌────────▼────────┐   ┌──────▼───┐      │ haxial-font  │
 │  haxial-core    │◄──┤haxial-   │◄─────┤ (FNT v3)     │
 │ (geometry, F26.6,│   │resource  │      └──────────────┘
 │  PropValue, …)  │   │ (HCF v1) │
 └─────────────────┘   └──────────┘

  separate from all editors:
    haxial-compat ◄── haxial-migrate (legacy conversion tools, [R15])
    haxial-ui     ◄── haxial-huic   (compiler CLI .hui→.huic, [R15])
```

**[R1] The kernel sits *below* `haxial-ui`** (the framework depends on `haxial-editkit`), not above it. This is the decision that follows from **[A]** arch §6.2 ("shared editing infrastructure serves game HUDs, desktop workspaces **and** the visual editors"): the same transaction/undo engine powers runtime HUD editing (arch §6.2) and authoring in all three editors, and the same timeline algebra powers the runtime animation engine (HUI §10 "single engine") and the designers' scrubbing. Putting the kernel below the framework keeps it headless-testable (**[A]** HUI §18: "Headless model tests precede backend integration") without dragging the widget framework into editing-logic tests. Consequence to ratify: `haxial-ui` gains one new direct dependency. Alternative (kernel inside `haxial-core`) rejected against D1 (core is not a utility grab-bag; a transaction engine + pixel document + save manager are not foundational primitives).

**[R2] Names** (owner decision, low-stakes): kernel `haxial-editkit`; controls `haxial-editkit-ui`. Editor crates keep the approved D8 names.

**Per-crate direct dependencies** (Rust only; `thiserror` for error types where applicable — auto-approved):

| Crate | Direct dependencies |
|---|---|
| `haxial-editkit` | `haxial-core` |
| `haxial-editkit-ui` | `haxial-core`, `haxial-editkit`, `haxial-ui`, `haxial-resource` |
| `haxial-ui` (delta) | + `haxial-editkit` |
| `haxial-uiedit` | `haxial-core`, `haxial-editkit`, `haxial-editkit-ui`, `haxial-ui`, one backend (feature-gated) |
| `haxial-appearanceedit` | same as uiedit |
| `haxial-fontedit` | same + `haxial-font` |
| `haxial-migrate` (tool) | `haxial-compat`, `haxial-core`, `haxial-resource`, `haxial-font`, `haxial-ui` |
| `haxial-huic` (compiler CLI) | `haxial-ui`, `haxial-core`, `haxial-resource` |

Acyclic. No editor depends on another editor or on `haxial-compat` (enforcement in §6, [R16]).

### 3.2 `haxial-editkit` — the content-agnostic editing kernel

The kernel owns **mechanism**; it contains **no HUI/HAP/FNT types**. Each editor (and `haxial-ui` for runtime editing) specializes it via a small adapter surface: `EditModel` (node tree, identity keys, property declarations), `Serializer`, `Validator` (staged), `PreviewAdapter`, `ReferenceSource`. The kernel never interprets format bytes.

1. **Documents, versions, sessions.** A `Document` is a version graph of *immutable* model versions (Rc-based structural sharing, single-threaded editor), a current-version pointer, a last-saved version, and a fingerprint. `Session` = multiple open documents, active document, untitled numbering, child documents (embedded resources, e.g. HAP `EMBD` fonts, §3.2-11). Dirty state = current ≠ last-saved or an open transaction. This interpretation satisfies **[A]** HAP v3 §16 "mutable editor models publish validated immutable preview snapshots": the editor's working model mutates *by transaction*, each transaction publishing a new immutable, validated version; previews consume versions, never in-flight state.
2. **Commands, transactions, undo/redo.** A `Command` transforms version → new version (with an undo context); a `Transaction` batches commands and is the undo unit. Coalescing (a slider drag = one evolving command), per-document history, count **and** byte caps (pixel buffers, [R19]). Transactional = atomic: validation failure rolls back; the model is never exposed half-edited. One engine serves authoring, runtime HUD editing (**[A]** arch §6.2 "undo/redo and individual or global reset"), and profile application.
3. **Selection.** Multi-selection keyed by (a) the model's **persistent identity** (HUI: names/instance scopes per HUI §4; HAP: (type, identifier); FNT: (strike, glyph) or face) with (b) positional paths as fallback. Selection survives undo by re-resolving identities against the restored version; vanished nodes are dropped with a diagnostic.
4. **Property model.** `Property` = name, typed value, default, editability, **origin** (authored / inherited / overridden — **[A]** HUI §9 "designer exposes property origin, reset-to-inherited"), group/order, localization key. Single-selection: full set. Multi-selection: common properties with "mixed" marking. The kernel computes; declarations come from adapters (widget schemas via the `haxial-ui` registry for HUI documents — **[A]** arch §11; HAP schema records; FNT field metadata). **`PropValue`** (Bool, Int, Fixed26.6, Length, Duration, Ratio, Enum, String, Color, Size, Insets, Ref, List, Struct, BindingDescriptor, Opaque) — **[R3]** lives in `haxial-core`: it is the shared document-value contract of the HUI grammar (HUI §3), HAP typed properties (HAP §10) and the kernel, and `haxial-ui` needs it without the kernel.
5. **Diagnostics & validation.** `Diagnostic` (severity, stage, stable code, message, location — source span / section offset / node path — , relations, fix hints). Staged pipeline per **[A]** HUI §8 (syntax/container → structural → schema/type → reference/semantic → host capability/instantiation); modes: **strict / tolerant-editor / inspection**; trust state drives save policy (**[R8]**: errors block save, warnings allow, unknowns preserved-and-warned). Unknown content: opaque `UnknownEntry` (tag + original bytes + location, format-agnostic); re-serialization semantics belong to the adapters (HUI: verbatim text spans — HUI §8; HAP/FNT: HCF §9 byte preservation + HAP §16 DATA-prefix retention); "unchanged archival copy" save path ([A] HUI §8) is a kernel save-policy hook.
6. **Save, autosave, crash recovery.** Atomic write (temp file in same directory → fsync → rename), optional `.bak`, last-saved fingerprint (mtime/size/hash) for external-change detection, `FileWatcher` trait (v1: mtime polling — std-only, no dependency), autosave policy (interval + triggers), rotating snapshot store (host `StoragePolicy` trait provides locations per **[A]** HUL §7 "host controls storage location"), crash-recovery startup (snapshot newer than last good save → offer restore), dirty-close policy. The same machinery serves `.hul` profile autosave/atomic replacement (**[A]** HUL §7) — the framework serializes, the kernel manages files.
7. **Clipboard.** Payload model: `DocumentFragment` (model subtree **+** source span for HUI text — a fragment is re-parseable text, matching HUI's declarative grammar), `Image` (PixelDoc + palette + mask), `Text`, `Resource` (whole HAP/FNT resource, e.g. fontedit → appearanceedit `EMBD`). Paste = one transaction with name-collision remapping. System-clipboard encoding (**[R6]**): a versioned HCF-based container (reuses `haxial-resource`) with typed sections — stable across app restarts, consistent with the format family; the codec lives in `haxial-editkit-ui`.
8. **Timeline algebra.** Pure, headless, deterministic: `Timeline` (duration, repeat/forward/reverse/alternate, speed, clock policy **real/simulated/manual** — manual = scrubbing + conformance tests, **[A]** HUI §10), `Track` (target, interpolation: step/linear/crossfade/registered-custom; easing per interval: linear/stepped/cubic-Bezier/registered), `Keyframe`, `sample(track, t)` as a pure function. The `haxial-ui` runtime playback engine reuses this algebra (one engine, **[A]** HUI §10); the designers' timeline UI (below) edits against it.
9. **Pixel document** (`PixelDoc`). Shared by **all three** editors (HUI §9 lists bitmap import/palette editing for the UI designer too): width/height, an RGBA8 working buffer, an optional index+palette plane (indexed 1/2/4/8), an optional 1-bit mask/coverage plane. Operations: brush/eraser (size/shape/opacity; nearest-neighbor default for pixel art), fills, region selection, mask logic ops, tint, depth conversion (exact when representable, lossy with explicit warning), resize (import only), copy/cut/paste. Undo via snapshot points in a copy-on-write buffer arena (not structural sharing). Conversion to/from on-resource formats (HAP `IMAG` variants, FNT `GLYP`/`DATA`) lives in the **editors** (they own the model crates); the kernel stays format-agnostic. Decoding/encoding of external image files is behind an `ImageCodec` trait — **[R18]** concrete codecs (PNG preferred, BMP/JPEG/WebP/GIF/TGA per **[A]** HUI §9) are a **separate dependency decision**, not authorized here.
10. **Preview host.** `PreviewHost` trait: `spawn(version)`, `update(version)`, `shutdown`. **Isolation: a dedicated `UiContext` per preview** — the editor's own UI is itself a Haxial app in its own context; previews must not share widget identity, appearance, observable state or handlers with it (**[A]** HUI §17.2 instance separation; HUI §6 "missing sources/handlers produce diagnostics, not invented values"). Updates are **diff-based** against the previous version (identity-stable: HUI names/scopes, HAP (type,identifier) + atomic snapshot activation per HAP §14/15, FNT glyph updates), never full rebuilds where identity permits; a fresh validated immutable snapshot is the input (**[A]** HAP §16). Headless mode renders to an offscreen buffer (export, screenshots, conformance). This requires a framework capability that is **not yet approved** — see conflict C1.
11. **Asset management & references.** Per-document `ReferenceGraph` (kind, identity, state: resolved/stale/missing/unknown) + `ResourceResolver` trait (host-built registry: built-ins, packaged, project folder, imports — **[A]** HUI §5 host-controlled registries, "without unrestricted filesystem/network access"; explicit image origins HUI §9). File-backed references get stale detection via the `FileWatcher` and a reload prompt. Cross-document operations as transactions: **embed** (copy a resource's bytes into a parent document's resource section + rewrite the reference — e.g. fontedit font → appearanceedit `EMBD`), **child-document sessions** for in-place editing of embedded resources (own undo stack; parent marked dirty; save = atomic re-embed within one parent transaction).

### 3.3 `haxial-editkit-ui` — shared editor widget set

Registered into `haxial-ui`'s widget registry (compile-time, **[A]** arch §10) and composed by all three editors' workspace documents:

- **Document tab bar** (multi-document, dirty/preview markers, close policy), **outline/tree panel** (generic node tree: expand, search, identity labels, missing-widget placeholder rendering, unknown-content markers), **property inspector** (schema-driven over the 59-widget inventory's `property_grid` + custom property editors: per-`PropValue`-type editor widgets — bool/toggle, `spin_box`, length/duration fields, `color_picker`, `combo_box`, reference pickers with origin-specific filtering (appearance/document/file/registry per HUI §9), `shortcut_editor`, list editors; property origin display + reset-to-inherited per **[A]** HUI §9).
- **Canvas hosts**: (a) generic canvas (editor implements a canvas-model adapter: uiedit's live preview + overlay gizmos), (b) **shared pixel canvas** (zoom/pan, grid/snap, the §3.2-9 tool set, palette editor with transparency index, mask overlay, depth/quantize operations) used by appearanceedit (part variants), fontedit (glyphs + metrics guides overlay), uiedit (document image resources).
- **Timeline panel** (tracks, keyframes, Bezier curves, frame sequence editor with per-frame durations, trigger list, manual-clock scrubber, play/pause/seek/repeat — **[A]** HUI §10 "shared timeline/keyframe/curve/frame/trigger editing").
- **Diagnostics panel** (staged, filterable, jump-to-location, unknown-content list with "offer unchanged archival copy" action), **asset browser** (reference graph, stale/missing states, embed/detach operations), **preview host widget** (hosts an isolated preview context inside a dock panel; per-editor toolbar: uiedit window/variant/locale/reduced-motion/available-size switchers; appearanceedit size×state matrix, resize/DPI previews; fontedit text sample, glyph grid, scale preview).
- **Clipboard codec** (HCF-based system payload, §3.2-7) and the **property-editor registry** (value type → editor widget factory; extensible, §3.5).

### 3.4 Editor application crates

Each editor crate has the same shape (the only allowed divergence is content): `app` (host: registry building, storage policy, file watching, CLI open/profile arguments, crash-recovery startup, workspace instantiation), `model` (the kernel adapter against **its own** model API — uiedit: `haxial-ui`'s public document API, **not** a competing model [A]; appearanceedit: the HAP v3 model owned by `haxial-ui`; fontedit: `haxial-font`), `panels/tools` (editor-specific widgets: uiedit — widget palette (registry-discovered), binding/action/variant/component/localization/a11y editors, visual component extraction [A] HUI §5; appearanceedit — nine-slice editor (draggable boundaries, nine region modes), gradient stop editor, brush/layer editor, decoration editor, state matrix; fontedit — face/strike manager, glyph grid, CMAP editor, metrics editor, kerning editor), `preview` (the `PreviewAdapter`). **No editor may depend on another editor or on `haxial-compat`** — legacy import reaches the editors only through converted output produced by `haxial-migrate` (**[A]** HUI §16/§18).

Each editor's **own workspace** is an authored, version-controlled `.hui` document composing the shared panels; its **own layout profile** is persisted through the framework's own HUL mechanism (dock arrangement, panel zooms, selected document tabs — **[A]** HUL §7). The editor's workspace document is a *runtime instance*, never an editable model in the same process — the model/instance separation (§3.5) dogfooded.

### 3.5 Editable model vs. runtime instance — the unifying rule

All four approved sources state the same separation; the architecture enforces it once:

| Layer | Owner | Mutability |
|---|---|---|
| Editable model (version graph) | editor, via kernel | mutates only by transaction |
| Validated immutable snapshot (preview input) | kernel/model crate | immutable; regenerated per transaction |
| Compiled resource (`.huic` / `.hap` / `.fnt`) | compiler/model crates | immutable, runtime input [A] HUI §17.2 |
| Live instance (widgets, appearance snapshot) | `haxial-ui` runtime, **separate `UiContext`** | runtime-mutable only; never writes back to the model |
| Backend resources / caches | backends | runtime, never serialized [A] D11, HAP §15 |

The only model→instance direction is *re-instantiation*; the only instance→model direction is an **explicit user command** (e.g. "bake measured size into property"). Runtime generational handles never enter the model (**[A]** HUI §4). AppearanceEdit's "live widget states" **[A]** HAP §16 are previews in the isolated context, never the editor's own widgets.

### 3.6 Legacy conversion and compilation — separate tools

- **`haxial-migrate`** (name [R15]): one binary crate, subcommands `hap` (v1/v2 → HAP v3, explicit slot→identity mapping table per HAP §17, AND/XOR cursor approximation reported not claimed), `fnt` (v2 → FNT v3 per FNT §13: stable IDs, no renumbering, documented mapping, ambiguous metadata reported), `vuu` (%VUU/%MNU → `.hui` per the S3.1D import mapping: corner-form → offset+size, 4cc → UTF-8 names verbatim, command codes → placeholder actions + raw code retained, VK → portable keys, unknown fields reported — no invented semantics **[A]** HUI §16). Conversion **reports** (not provenance blocks **[A]**) accompany output. One-way, no reverse export.
- **`haxial-huic`** (name [R15], **[A]** approved artifact, name/packaging open): `.hui` + assets → `.huic` (HCF `%HUI`, proposed section division HUI §17.1), deterministic, dev/prod profiles, decompile for round-trip **[A]** HUI §17.3.
- Both are leaf binaries outside the editors' dependency graph; the modern dependency graph excludes `haxial-compat` **[A]** HUI §18.

---

## 4. Shared vs. editor-specific responsibility matrix (deliverable 4)

Legend: **O** owns/implements · **C** consumes/configures · — not involved

| Area | editkit (kernel) | editkit-ui (controls) | uiedit | appearanceedit | fontedit | migrate tool |
|---|---|---|---|---|---|---|
| Document lifecycle / multi-doc / dirty | **O** | C | C | C | C | — |
| Transactions / undo-redo / history | **O** | C | C | C | C | — |
| Runtime HUD editing (arch §6.2) | **O** (engine) | — | C | C | C | — (haxial-ui hosts it) |
| Selection model | **O** | C | C | C | C | — |
| Property model & inspection | **O** (mechanism) | **O** (inspector widgets) | C | C | C | — |
| Schema-driven discovery | — | C (registry) | **O** (widget/tool schemas) | **O** (appearance schemas) | **O** (font field schemas) | — |
| Clipboard & structured transfer | **O** (payload model) | **O** (HCF codec) | C | C | C | — |
| Assets & resource references | **O** (graph, resolver trait) | **O** (asset browser) | C | C | C | C (reports) |
| Embedded-resource child sessions | **O** | C | C | **O** (EMBD fonts) | C (as source) | — |
| Dockable editor workspace + HUL profile | C (file machinery) | C | **O** (its workspace doc) | **O** | **O** | — |
| Live preview / isolated context | **O** (host trait, diffs) | **O** (preview widget) | **O** (doc previews) | **O** (state matrix, DPI) | **O** (text/glyph/scale) | — |
| Bitmap / palette / mask editing | **O** (PixelDoc, ops, undo) | **O** (pixel canvas, palette UI) | C (image resources) | **O** (parts, nine-slice, variants) | **O** (glyphs, metrics guides) | — |
| Animation timeline / keyframes / easing | **O** (algebra, manual clock) | **O** (timeline UI) | **O** (HUI animation editing) | C (track values: images/brushes) | C | — |
| Property editors / 3rd-party tooling | **O** (extension traits) | **O** (editor registry, built-ins) | C | C (brush editor etc.) | C | — |
| Validation / diagnostics / unknown content | **O** (stages, modes, store) | **O** (diagnostics panel) | C (via haxial-ui stages) | C (HAP stages) | C (FNT stages) | C (reports) |
| Autosave / crash recovery / atomic save | **O** | C | C | C | C | — |
| Model ↔ instance separation | **O** (enforced by design) | C | C | C | C | — |
| HUI document model / parse / validate | — | — | C (public API [A]) | — | — | C (vuu output) |
| HAP v3 model / appearance semantics | — | — | C (refs) | C | C (EMBD) | C (hap import) |
| FNT v3 model | — | — | — | C (EMBD) | C | C (fnt import) |
| Legacy HAP/FNT/%VUU parsing | — | — | — | — | — | **O** (via haxial-compat) |
| `.huic` compilation | — | — | C (build step) | — | — | — (haxial-huic owns) |

---

## 5. Numbered decisions requiring collaborative approval (deliverable 5)

- **E1 — Kernel placement & split.** New `haxial-editkit` (headless kernel, dep: `haxial-core` only) + `haxial-editkit-ui` (shared widgets, dep: kernel + `haxial-ui` + `haxial-resource`); `haxial-ui` gains `haxial-editkit` as a direct dependency (justified by [A] arch §6.2). *Alternatives:* single crate with a `ui` feature (fewer crates, heavier feature surface); kernel in `haxial-core` (rejected: D1).
- **E2 — Names.** `haxial-editkit` / `haxial-editkit-ui` / `haxial-migrate` / `haxial-huic` — all open for owner preference (the compiler CLI's name is explicitly open in [A] HUI §2).
- **E3 — Content-agnostic kernel.** Kernel contains no HUI/HAP/FNT types; editors specialize via `EditModel`/`Serializer`/`Validator`/`PreviewAdapter`/`ReferenceSource` adapters; uiedit edits `haxial-ui`'s public document API directly, never a parallel editor model [A].
- **E4 — Immutable version graph + transactions.** Editing = commands producing new immutable versions; undo/redo = version navigation; per-document history capped by count **and** bytes; snapshot-based COW for pixel buffers.
- **E5 — `PropValue` in `haxial-core`.** Shared document-value contract (HUI grammar, HAP typed properties, kernel, inspectors).
- **E6 — Selection keying.** Persistent-identity keys with positional-path fallback; per-model identity via the adapter.
- **E7 — Clipboard.** Payload family (fragment/image/text/resource); system-clipboard encoding as a versioned HCF container (codec in `haxial-editkit-ui`); HUI fragments carried as re-parseable source spans.
- **E8 — PixelDoc.** RGBA8 working buffer + optional index/palette plane + optional 1-bit mask plane; depth conversion matrix (exact/lossy-explicit); quantization algorithm **open** (recommend evaluation at implementation: median-cut vs maximum-box vs simple web-safe, conformance-tested); `ImageCodec` trait now, codecs later.
- **E9 — Timeline.** Kernel owns the pure algebra (keyframes/interpolation/easing/evaluation; real/simulated/manual clocks); `haxial-ui`'s runtime playback engine reuses it; sprite-sheet/frame representation follows the HUI §19 encoding review (already open).
- **E10 — Preview isolation.** Dedicated `UiContext` per preview, same owning thread, time-sliced; diff-based updates over validated immutable snapshots; headless offscreen export. **Depends on C1** (framework capability approval).
- **E11 — Validation & save policy.** Kernel stages/modes per [A] HUI §8; **errors block save, warnings allow, unknowns preserved + warned**; diagnostic code convention `HUI-####` / `HAP-####` / `FNT-####` (model crates) + `EDIT-####` (kernel); "unchanged archival copy" as a first-class save path.
- **E12 — File machinery.** Atomic save (temp + fsync + rename) + optional `.bak`; fingerprint-based external-change detection; v1 polling `FileWatcher` (std-only, no dependency; native watch backends later); snapshot rotation count (recommend 8, configurable via host `StoragePolicy`); recovery offered at startup.
- **E13 — Editors dogfood HUL.** Each editor's workspace = authored `.hui` + the editor's own HUL layout profile; the editor's workspace document is a runtime instance, not editable in-process.
- **E14 — Extensibility.** v1 = in-process compile-time registration only [A] arch §10 (ABI deferred, as approved). Extension points: widget type + schema (automatic palette/inspector/a11y/animatable tracks), custom property editor, custom widget tool/canvas (kernel `WidgetTool` trait), custom interpolator/easing, custom converter/validator. AGPL note: third-party tooling crates that link the Haxial crates are Independent Works under the exception and may keep their own terms (statement of the license text's effect, not legal advice).
- **E15 — Tools.** Single `haxial-migrate` binary (subcommands `hap`/`fnt`/`vuu`) + conversion reports/sidecars; separate `haxial-huic` compiler binary. Both outside the editors' dependency graph.
- **E16 — Compat-independence enforcement.** CI manifest audit (script fails the build if any editor crate or `haxial-ui`/`haxial-font`/`haxial-resource`/kernel manifest gains a `haxial-compat` dependency) + documented invariant [A] HUI §16/§18.
- **E17 — Backend & development sequencing.** Editors feature-gate on backends per [A] D3/D9; on this machine the wgpu path (S3.5) is the local development backend, Win32 (S3.2) remains the behavioral reference; kernel + all model adapters are fully headless-testable **now**. No Windows runtime claims (roadmap standing rule).
- **E18 — Image codecs deferred.** No decoder/encoder dependency now; `ImageCodec` interface only; PNG (preferred)/BMP/JPEG/static WebP/static GIF/TGA per [A] HUI §9 to be approved as a separate dependency decision at implementation.
- **E19 — History/memory caps.** Pixel-buffer undo snapshot cap (recommend 64 MiB stack budget, configurable); large-canvas policy (warn above budget, degrade to fewer snapshots — never silently disable undo).

---

## 6. Conflicts, unresolved questions, implementation risks (deliverable 6)

1. **C1 — Multiple `UiContext`s per process is not an approved capability.** The architecture doc states a context owns an arena and is thread-affine, but never says one process may host several. E10's isolated preview contexts need it (or the weaker alternative: previews as scoped document *instances* inside the editor's own context per HUI §4 instance scopes — weaker isolation: shared registry, shared observable models, shared appearance). **Recommendation:** approve "a process may host multiple `UiContext`s; each is thread-affine; the host schedules ticks" as an addition to the modern UI architecture doc. This is the one concrete architectural addition the editor design requires.
2. **C2 — `haxial-ui` is becoming the largest crate** (HUI document + HAP semantics + runtime + built-in appearances). The kernel-below-framework split (E1) keeps editing *logic* light and headless-testable; accepted consequence: framework compile time is on the editors' critical path.
3. **C3 — Specs are still drafts** (HCF/FNT/HAP "draft for owner review"; HUI "encoding design draft", §19 open items). The editor architecture depends on the *model APIs*, not the frozen bytes — crate boundaries absorb encoding churn. One real coupling: HUI text fragments on the clipboard (E7) need the text grammar stable enough that a selection span re-parses — HUI §3's "unknown constructs MUST remain recoverable" mitigates; revisit after the HUI §19 encoding review.
4. **C4 — Development environment.** Kernel, model adapters, validators, timeline algebra, PixelDoc: testable headless on this machine immediately. The controls layer and live previews need a backend: wgpu (planned S3.5) enables local development; until then, develop against a headless/mock harness. No Windows runtime is assumed (roadmap: environment requirements confirmed at S3.2/S3.4 kickoff, not worked around).
5. **C5 — Kernel generality risk.** Three very different document models (UI tree / image-centric resource / glyph-centric resource) stress one abstraction. Mitigations: mechanism-only kernel; promotion rule (a kernel feature is added only when ≥2 consumers need it); if an abstraction fails, specialize inside the editor crate — no cross-editor dependency can break.
6. **C6 — Unknown-content models differ by format** (HUI text spans vs. HCF opaque sections + HAP DATA-prefix rules). The kernel stores opaque `UnknownEntry` (tag + bytes + location) and never interprets; adapters own re-serialization. Risk: editors must implement the format-specific preservation correctly (HAP §16 "refuse the unsafe save or require explicit user authorization") — conformance tests per HUI §18 "Preservation" row.
7. **C7 — Embedded-resource child sessions** (HAP `EMBD` fonts edited inside appearanceedit). Cross-model complexity; v1 recommendation: separate undo stack per child document, parent marked dirty, atomic re-embed within one parent transaction; dirty-close policy covers both. Flag: whether fontedit should instead open the extracted font as a standalone document (simpler, but loses in-place embedding ergonomics) — owner preference.
8. **C8 — Clipboard format stability.** Cross-application, cross-restart payload must evolve additively (HCF versioning + required/optional section rules give this for free); policy: never change the meaning of an existing section, only add.
9. **C9 — Licensing boundary.** The three editors are AGPL-covered applications (conveying modified editors ⇒ AGPL terms incl. §13 network source if offered remotely). Third-party tooling crates linking the Haxial crates are Independent Works under the new exception (own terms). User *documents* (`.hui`/`.hap`/`.fnt`) are data, not Covered Library — their asset licensing lives in the resources' META license fields (which "do not grant redistribution rights" [A] FNT §3/HAP §3). Original asset redistribution rights remain unresolved [A] D11 — the editors must not bundle original assets without authorization.
10. **C10 — `haxial-ui`'s "public document API"** [A] HUI §2 is not yet designed. The editor requirements in this document (read interface, transactional mutation surface, staged validation access, unknown-content access, preview snapshot publication) are the demand-side spec for that API surface — recommend it be the immediate follow-up design task after S3.1E approval (before haxial-ui implementation, S3.3).
11. **C11 — Sequencing & authorization.** Nothing here authorizes implementation. Suggested order (for the revised roadmap the HUI spec calls for): (1) `haxial-resource` + `haxial-font` + `haxial-editkit` (headless, testable now); (2) `haxial-ui` (S3.3, informed by C10) with backend per S3.2/S3.5; (3) `haxial-editkit-ui` + the three editor apps; (4) `haxial-migrate` + `haxial-huic`; (5) image codecs (E18) when a consumer needs decoding. HUL `.hul` grammar (HUI §19 open) gates only the editors' own profile persistence, not the kernel.
12. **C12 — Inspector depends on the `property_grid` standard widget** (59-identifier inventory) plus custom property editors — the controls layer's inspector is blocked by that widget's implementation in S3.3; outline/tabs/canvas/timeline/diagnostics are not.

---

**Next step (no action taken):** owner review of E1–E19 and conflicts C1–C12 — in particular **C1 (multiple contexts)**, **E1 (kernel placement)**, and **E15/E2 (tool shapes/names)**. On approval: (a) record the decisions in `rust-workspace.md` in the established numbered/classified format, (b) write the follow-up "haxial-ui public document API" design (C10), and (c) draft the revised S3 milestone section — each as a separate reviewable step, with no implementation and no commits until authorized.
