# Haxial UI Document Format — Version 1

**Milestone:** S3.1D — Modern serialized UI architecture  
**Status:** Approved architectural decisions consolidated; encoding proposals for owner review (reconciled with the S3.1E authoring consolidation, 2026-11-30: compiler/migration tool names, animation layering, migration scope; S3.1E final ratification, 2026-11-30: diagnostic namespace pointers §8, DDS-specific compressed texture deferral §9)  
**Artifacts:** `.hui`, `.huic`, `.hul`  
**Compiled resource magic:** `%HUI`

## 1. Scope and authority

This specification supersedes the conceptual proposal `Haxial-S3.1D-UI-Document-Format-Proposal.md` following the owner's seventeen decisions and subsequent amendments. It supplements `modern-haxial-ui-architecture.md`, `HCF-v1-specification.md`, `HAP-v3-specification.md` and `FNT-v3-specification.md`. Those documents remain authoritative for their respective domains. The previously approved resource specifications are not reopened by the conceptual proposal's historical draft-status notes.

MUST denotes an architectural requirement, SHOULD a recommended behavior, and MAY an optional capability. Syntax examples, proposed section divisions, API names and unresolved encoding choices are not frozen wire contracts. This is a normative semantic specification and encoding design draft, not yet a complete byte-level interoperability specification. No dependency, implementation, repository modification or commit is authorized by this document.

### 1.1 Goals

A single backend-independent model MUST represent authored interfaces, reusable components, actions, observable bindings, adaptive layouts, bitmap/procedural/hybrid styling and animation, localization and accessibility. It MUST serve desktop applications, embedded interfaces, game HUDs, diegetic controls, editors and headless testing without embedding a scripting language or requiring a graphics backend to inspect documents.

## 2. Artifact and crate boundaries (decisions 1–3)

| Artifact | Encoding | Purpose |
|---|---|---|
| `.hui` | Purpose-built declarative UTF-8 | Authored interface and component definitions |
| `.huic` | HCF, `%HUI` | Compiled representation of the same interface model |
| `.hul` | Purpose-built declarative UTF-8 | User layout profile overrides |
| `.hap` | HAP v3 | Appearance resources |
| `.fnt` | FNT v3 | Bitmap font resources |

Both HUI encodings are first-class runtime inputs. Text-first implementation is permissible, but binary support is not an optional future architecture. File extensions are conventions; validated headers determine format. Text header spelling remains an encoding review item. HCF container rules apply unchanged to HUIC.

`haxial-core` supplies foundational primitives (including the `PropValue` document-value contract, S3.1E D17). `haxial-resource` supplies generic HCF access. `haxial-ui` owns document semantics, text parsing, compiled access/encoding, validation and instantiation; it also hosts the feature-gated authoring infrastructure modules `haxial_ui::edit`, `haxial_ui::animation` and `haxial_ui::clipboard` (S3.1E, `authoring-architecture-v1.md` §2). `haxial-uiedit` consumes the public document API, not a competing editor-only model. Appearance/font editors share their respective resource models and reusable editing controls where practical, through capability-based document adapters with no parallel editor models and no mandatory universal node hierarchy (S3.1E, `authoring-architecture-v1.md` §3). A standalone compiler CLI is approved; its official executable name is **`huic`** (S3.1E, D18); crate packaging details remain open. No backend, editor or compatibility dependency may be required merely to parse a modern UI document.

Separate authored defaults, user layout overrides, application data/settings and transient state. A profile is not a copy of an interface; an interface is not a save game. Never serialize native handles, arena handles, GPU resources, focus, hover, pointer capture or in-progress interaction state as persistent identity.

## 3. Text representation and document model (decisions 1–3)

The authoring language MUST be declarative, UTF-8, purpose-specific, typed and brace-delimited, with indentation nonstructural, comments preserved and source-location diagnostics. It MUST NOT evaluate arbitrary code or silently coerce incompatible types. Serialization MUST be deterministic. Unknown constructs MUST remain recoverable in tolerant authoring workflows.

The document model includes identity, title, author, copyright/license metadata, revision, format version, schema requirements, imports, resources, appearance defaults, localization catalogs, actions, components, exported entry points and widget trees. Metadata does not confer a software license. A node has a registered type, optional persistent name, typed properties, common sizing constraints, layout configuration, placement bags, appearance overrides, accessibility metadata, bindings, animations, variants and ordered children where its schema permits them. Windows add placement, ownership, modality and geometry requirements.

Illustrative syntax (not a final grammar):

```text
 document "game.hud" {
     format: 1.0
     revision: 1
     schemas { button: 1 }
     export container "hud" {
         layout vertical { spacing: 8 }
         button "inventory" { text: localize("actions.inventory") }
     }
 }
```

Values include strings, booleans, integers, schema-typed numeric values, logical lengths (using approved signed 26.6 geometry conventions where applicable), durations, enums, tuples/lists, colors, typed references and declarative binding descriptors. No implicit conversion from arbitrary strings to references. Exact lexical rules, escapes, numeric ranges, separators, header, reserved words, reference spelling and formal grammar require encoding review. Source examples throughout this document are illustrative, not parser fixtures.

## 4. Identity and scope (decision 4)

Widget type IDs are descriptive case-sensitive UTF-8 registered names; built-ins have no mandatory namespace prefix, third-party types should use namespaces. Persistent instance names are optional, case-sensitive UTF-8 and unique within their logical scope. No mandatory UUID. Anonymous instances have runtime identity only. No Unicode normalization or case folding is implied.

Document instances and reusable component instances establish logical scopes; ordinary containers do not. Multiple instantiations of one document in a context MUST have distinct instance scopes. Persistent identity is independent of visual parentage. Reparenting, docking, layout switching and compatible hot reload MUST NOT change it. Runtime generational IDs are never serialized. References resolve against logical ownership and explicitly exported interfaces, not visual tree paths. Qualified-name syntax remains open.

Optional old-name aliases support migrations. Renaming in the designer MUST update known references (events, bindings, accessibility, docking, exposed ports and available profiles), diagnose collisions and report references it cannot update. Alias cycles and ambiguous resolution are invalid.

## 5. Components and composition (decision 5)

Reusable components MUST support same-document and cross-document definitions from the outset. Host-controlled registries resolve imports from source, compiled, embedded or packaged resources without unrestricted filesystem/network access. Libraries may expose multiple definitions. Imports, component references and dependencies are typed and validated.

Components support typed required/default parameters, nested instances, named content slots, exposed properties/signals/actions and explicitly exposed public references. Internal names remain scoped. Composition may include custom widgets, appearance overrides, bindings, animations, localization and adaptive layouts. Reject circular dependencies or recursive expansion that cannot terminate; apply configurable expansion budgets. A component definition change updates compatible instances while preserving local overrides. The designer supports visual extraction, parameter/slot editing, palette registration and reference-aware updates.

A placeholder is a persistent host for zero or one content child, optionally constrained by accepted types; an empty placeholder reserves layout space and is invisible unless styled. Design-time prototype content is replaceable. Placeholder identity survives content replacement. Slots and item templates reuse this mechanism where appropriate, without treating every container as a placeholder.

## 6. Bindings and event connections (decision 6)

Documents declare behavior connections, not executable application code. Event-to-action and event-to-registered-handler connections, typed one-way and two-way property bindings, observable application models and registered typed converters are required. Built-in and custom converters share the same contract. Conditions use the typed declarative binding/condition model; arbitrary inline Rust, scripting and unrestricted expression evaluation are excluded.

```text
 slider "volume" {
     value: bind_two_way(audio.master_volume)
 }
 label { text: bind(audio.master_volume, converter: "percent") }
 button "save" { on clicked: action("document.save") }
```

Validate source/target types, direction, writability, references and converter signatures. Detect invalid cycles; two-way synchronization must prevent feedback loops. Propagation is change-driven, deterministic and does not require polling every property every frame. Subscriptions are removed on destruction or recycling and survive compatible reparenting. Missing sources/handlers produce diagnostics, not invented values or executable fallbacks. Host APIs must define reentrancy, update ordering, borrowing and deferred structural mutation before implementation. A condition must not become a general-purpose scripting escape hatch.

## 7. User layout profiles (decision 7)

HUL unifies desktop docking presets and game HUD customization. Profiles store named overrides against authored defaults, keyed by application/document identity and persistent instance names. They may store window position, size, maximization, presentation preference, dock arrangement, split ratios, tab order/selection, floating and auto-hide arrangements, widget position/size/anchors/alignment/scale/visibility/stacking/edit locks, manually selected presentation variants and explicitly schema-authorized user layout properties. A changed dock arrangement may store a complete realized docking subtree, not a complete UI document. Arbitrary application data and general input/language/accessibility settings remain separate.

Support create, rename, duplicate, delete, import/export, runtime switching, restoration of individual widget/window/workspace or all defaults, optional debounced autosave and atomic replacement. Host controls storage location, selection and save policy; framework supplies serialization, validation, application and migration. Use logical coordinates and portable monitor hints. Recover inaccessible windows after monitor or DPI changes.

New widgets inherit authored defaults. Renames use validated aliases. Removed targets and unavailable custom schemas retain unapplied overrides with diagnostics. Changed widget types and layout managers require compatibility checks; incompatible overrides remain unapplied, not coerced. A profile cannot override a strict host placement requirement. Applying a profile must not replace the widget tree merely to change geometry. Exact profile grammar and migration API remain open.

## 8. Versioning, validation and preservation (decision 8)

Container, HUI format, HUL format, document revision, widget schema, layout manager schema and component revision evolve independently. HCF resource/section versions retain their existing meanings. Document-level schema requirements avoid repeating versions at every instance; imported scopes must retain their own schema requirements. Built-ins and extensions follow the same mechanism. Exact representation of mixed schema versions remains open.

Registered migrations operate on document data before instantiation, without a live widget or backend. Report migrations and allow saving upgraded documents. Never interpret unsupported newer schemas as known older ones. Preserve incompatible records when safe.

Validation stages: syntax/container integrity; structural model; registered schema/type checks; reference/dependency and semantic checks; host capability and instantiation checks. Structural corruption is not a tolerant-mode success. Strict mode rejects unsupported required semantics; tolerant editor mode preserves unknown widgets/properties/sections/layout managers/components and provides diagnostic placeholders; inspection mode requires no instantiation. Unknown required HCF sections follow HCF rejection rules. Unsupported major text format versions reject normal interpretation. Additive minor extensions may be retained when safely framed. Diagnostic identifiers follow the approved namespace convention — `HUI` and `HUL` namespaces, plus `EDIT` for shared-mechanism diagnostics (`authoring-architecture-v1.md` §11.1, S3.1E D33).

Preserve comments, meaningful order, unknown constructs and optional binary records. Known whitespace may normalize. Unknown text spans should retain original spelling where practical. Unknown binary sections retain HCF metadata and exact stored bytes; warn if edits could invalidate opaque references. Cross-encoding preservation must be explicitly supported or diagnosed; never claim arbitrary opaque binary data can be losslessly translated to text without a representation. Offer unchanged archival copying when semantic editing is unsafe. Production stripping is explicit, not silent loss.

Configurable budgets cover bytes, strings, records, nesting, expansion, resources, decoded payloads and work. Checked arithmetic and range validation are mandatory. Limits protect against malformed input without imposing an arbitrary architectural hierarchy depth.

## 9. Appearance and image resources (decision 9 and amendments)

Any document, window or widget subtree may select an appearance through the host registry. Descendants inherit the nearest scope unless explicitly overridden. Individual and subtree overrides reuse HAP v3 typed properties, semantic parts, state selectors, metrics, brushes, decorations and resource models. Do not implement a competing style engine. Support explicit local versus inherited scope; exact selector syntax remains open.

Precedence (low to high): built-in defaults, registered defaults, inherited appearance, selected appearance, application overrides, window/subtree overrides (nearest applicable scope wins), individual widget overrides, user runtime preferences. Within a layer apply HAP selector specificity/priority and ambiguity rules. Animation and variant interaction with this chain requires explicit conflict rules before implementation.

Bitmap, procedural and hybrid overrides are equally supported. Include indexed 1/2/4/8-bit, mask 1/2/4/8-bit, RGB8/RGBA8, palette alpha, resolution variants, independently configured nine-slice regions, fixed/stretch/tile/mirror modes, layers, gradients, decorations and state-specific resources. Use HAP semantics, including logical dimensions and physical source insets. No arbitrary shader code.

Image origins MUST be explicit; never search disk, document, appearance and registry implicitly in sequence.

```text
 background: image(appearance: "button.normal")
 background: image(appearance: "chiaroscuro", resource: "button.normal")
 background: image(document: "custom_button")
 background: image(file: "images/button.png")
 background: image(registry: "game.inventory.slot")
```

The first form uses the effective appearance; the second explicitly selects an appearance. Document resources are named declarations, external files resolve relative to the owning document under host policy, and registry resources are supplied by application/plugin code (including dynamic images). No unrestricted filesystem or network loading. Document resources may embed native bitmap data; compiled resources embed eligible file assets by default. Explicit registered dependencies remain external when requested. Direct file references and document resource declarations use the same resolver.

Approved import formats: PNG (preferred), BMP, JPEG, static WebP, static GIF, TGA. TIFF deferred; SVG is a separate vector capability, not a bitmap format. DDS import/export is explicitly considered for game-development use, and **DDS-specific compressed texture representations remain deferred**: DDS must not be forced into the editable bitmap model and no new resource representation is authorized by this document (S3.1E, D23, `authoring-architecture-v1.md` §8.3). Identify by contents, validate decoding and preserve indexed palettes/bit depths where possible. Convert to canonical Haxial representations; avoid unnecessary RGBA expansion. Decoder dependencies are not approved by format approval. Compiled-only runtimes need no external image decoder for native embedded payloads. Exact text embedding and binary resource record layouts remain open.

Appearance changes preserve widget identity, state and bindings; invalidate only affected measurement/layout/paint caches. Designer exposes property origin, reset-to-inherited, extraction into reusable HAP, bitmap import, palette editing, nine-slice configuration and state previews with shared editing components where practical.

## 10. Animation (decision 10 and amendments)

Continuous and event-triggered animations are first-class, not limited to state transitions. HAP, HUI, reusable components, individual widgets and Rust-created animations share a single engine (runtime playback in `haxial_ui::animation`; generic algebra in `haxial_core::animation`; designer timeline controls in `haxial_ui::edit` — S3.1E, D24, `authoring-architecture-v1.md` §9). No application timer or per-frame callback is required for declarative playback.

Tracks target schema-declared animatable typed properties: colors, opacity, position, scale, rotation, shadows, borders, gradients, brush offsets, bitmap selection, numeric values and layout dimensions. Custom schemas declare interpolation capabilities and invalidation effects. Visual transforms and layout-affecting transforms are distinct.

Support step/discrete changes, linear interpolation, bitmap crossfade and registered custom interpolation; easing is independent of interpolation. Select interpolation and easing per track and per keyframe interval. Include linear, stepped, cubic Bezier and registered easing. Support bitmap frame sequences, sprite sheets, unequal frame durations, palette colors, tint, opacity, sampling/source rectangles, transforms, tile offsets, nine-slice destination dimensions and blend weights. Bitmap/procedural tracks may coexist.

```text
 animation "warning_pulse" {
     duration: 1200ms
     repeat: infinite
     autoplay: true
     easing: ease_in_out
     reduced_motion: static_keyframe(50%)
     track background.image {
         interpolation: crossfade
         0%: image(document: "warning_dim")
         50%: image(document: "warning_bright")
         100%: image(document: "warning_dim")
     }
     track shadow.radius {
         interpolation: linear
         0%: 2
         50%: 16
         100%: 2
     }
 }
```

Crossfade rendered nine-slice brushes at destination dimensions, preserve source bitmaps/palettes, use alpha-correct blending and support HAP linear-light/sRGB interpolation choices. Nearest-neighbor sampling supports pixel art. Avoid allocating new bitmap resources per tick. CPU and GPU backends must support the semantics. Arbitrary image morphing is deferred.

Triggers include creation, hover, press, focus, state/property changes, observable conditions, named actions, application commands and animation completion. Playback supports play/pause/resume/stop/restart, seek, speed, delay, finite/infinite repeat, forward/reverse/alternate, parallel tracks and sequential/parallel groups. Real, simulation and manual clocks are host-supplied; Bevy time integration must not require an independent loop. Manual time supports deterministic tests and scrubbing.

Inactive animations should not consume unnecessary work. Invalidate only affected properties. Reduced motion may disable decoration, shorten transitions or substitute static keyframes while retaining warning meaning. Designers provide shared timeline/keyframe/curve/frame/trigger editing and live preview. Exact blending arithmetic, conflicting tracks, fill behavior, trigger ordering, sprite-sheet representation and scheduler API remain review items.

## 11. Localization and accessibility (decision 11)

Support literal strings and explicit stable localization keys, generated by editors where desired but independent of subsequent text changes. Embedded catalogs and host-registered external catalogs are supported. Components/libraries have independent localization namespaces. Base locale is explicit. Fallback: requested locale, applicable parent locale, base locale, visible missing-key identifier and diagnostic. Runtime language changes update affected text/layout while preserving widget identity, focus, bindings and application state.

Support named arguments, pluralization, locale-aware numbers/currencies/dates/times, grammatical variants, Unicode shaping/bidi/IME through the approved text architecture. Use established internationalization standards where practical; no dependency or external catalog format is selected. Logical start/end are direction-relative; physical left/right remain fixed. Explicit direction and mirroring controls allow a mirrored menu alongside an unmirrored minimap.

```text
 button "save" { text: localize("actions.save") }
 localization {
     base_locale: "en-US"
     locale "en-US" { actions.save: "Save" }
     locale "ja-JP" { actions.save: "保存" }
 }
```

Accessibility defaults come from widget schemas. Typed overrides include semantic role, name, description, decorative/hidden status, relationships (labelled-by, described-by, controls) and live announcement policies. Dynamic values/states/actions come from widget implementations. Virtualized items expose logical accessible nodes without requiring full visual instantiation. Respect reduced motion and preserve meaningful static warnings. Designer supports key generation, translation editing, missing-key diagnostics, RTL and pseudo-localization previews, accessibility editing and tree inspection.

## 12. Windows and multi-document composition (decision 12)

Placement values: `any` (default), `prefer_native`, `prefer_embedded`, `require_native`, `require_embedded`. Preferences permit fallback; requirements fail explicitly when unsupported. Host advertises capabilities; documents do not name platform backends. Ownership, modality and placement are independent. Support independent windows, owned modeless windows, owner-modal/application-modal dialogs, tool windows, transient popups and explicit close-with-owner policy. Validate ownership references and cycles.

Documents may export windows and embeddable widget-tree entry points. Loading does not automatically present all windows. Parsing, validation, resource preparation, instantiation and presentation are distinct operations. Multiple documents and instances coexist in one context. Host maps logical windows to native/embedded/headless surfaces; surface handles are runtime-only.

Compatible native/embedded migration preserves logical identity, hierarchy, state, bindings, animation and focus where possible; native handles, surfaces, backend caches and platform input connections may be recreated. Strict placement requirements prohibit incompatible migration. Authored geometry is in HUI/HUIC; user geometry is in HUL. Embedded coordinates are relative to containing surface; native placement hints account for monitor/DPI changes.

## 13. Layout and adaptive presentation (decision 13 and amendment)

Parent owns the active layout manager configuration. Child placement bags are namespaced by manager, preserving inactive configurations when switching. Common minimum/preferred/maximum sizes, margins and other manager-independent constraints remain separate. Use the approved layout managers and extensibility contract from the modern architecture; custom managers register schemas, child placement types, migrations, validation and editor operations. No silent fallback to absolute positioning: strict mode diagnoses unknown managers, editor preserves and previews diagnostically, tolerant runtime uses only an explicitly authorized fallback.

Responsive conditions use available logical container dimensions, not necessarily screen resolution. Prevent self-induced selection oscillation. Named presentation variants generalize responsive layouts: change manager, placement, icon/text presentation, appearance (bitmap/procedural/hybrid), icon size, alignment, padding, visibility and sizing constraints while retaining the same logical widgets. Conditions may use width, height, aspect ratio, orientation, input modality, host capabilities and observable application properties. Manual selection and automatic selection are supported; manual preference may persist in HUL. Variants do not create duplicate widgets. Preserve identity, state, bindings and compatible animation playback.

```text
 tool_bar "main_toolbar" {
     default_variant: "modern"
     variant "modern" {
         layout horizontal { spacing: 4 }
         button_presentation: icon_only
     }
     variant "classic" {
         layout vertical { spacing: 2 }
         button_presentation: icon_and_text
     }
     when available_height > available_width { use_variant: "classic" }
 }
```

This captures the owner-described Hotline-style horizontal icon toolbar versus vertical icon-and-name toolbar. Exact condition grammar, priority, variant conflicts and hysteresis/evaluation policy remain open. Designer supports interactive resize, active-condition inspection and variant-specific editing.

Docking uses one shared authored/profile tree model: splits with ratios, tab groups with ordered panels and active selection, floating and auto-hide groups, nested arrangements. Panels refer to persistent identities. Validate duplicate placements, cycles and missing panels. Runtime editing is layout-aware: absolute drag, grid cell reassignment, linear reordering, split resizing, docking and custom manager operations. Respect permissions, locks and composite units; use shared editing/undo/reset mechanisms (S3.1E: `haxial_core::history`, `haxial_core::edit`, `haxial_ui::edit` — `authoring-architecture-v1.md` §4; D20). Preserve identity on reparenting.

## 14. Actions and input (decision 14)

Named actions centralize label, icon, description, enabled/visible/checked state, shortcuts, typed parameters and registered handler references. Observable state propagates to associated menus, toolbars and controls; presentation overrides do not change behavior. Actions support application, window, component and focused-widget scopes. Dispatch and conflict rules must be deterministic; ambiguous conflicts are diagnosed. Disabled actions must not be invoked by shortcuts bypassing control state.

```text
 action "document.save" {
     text: localize("actions.save")
     icon: image(appearance: "document.save")
     shortcut: "Primary+S"
     enabled: bind(document.modified)
     handler: "document.save"
 }
 action "inventory.use_slot" {
     parameter slot: integer
     handler: "inventory.use_slot"
 }
 button "slot_1" { on clicked: action("inventory.use_slot", slot: 1) }
```

Portable input notation distinguishes primary (Ctrl on Windows/Linux, Command on macOS), explicit Control/Super, physical/logical keys, controller and mouse buttons. Multiple alternatives and multi-step sequences supported. Host controls reserved/remappable actions; user remapping is application settings, not HUL. Exact input naming, sequence timeout, dispatch precedence and handler signatures remain open. Designer supports centralized action editing, references, conflict/missing-handler diagnostics and rename propagation.

## 15. Dynamic content (decision 15)

Collection widgets support reusable item templates bound to item-scoped observable data. Stable item keys are independent of index/order; sorting/filtering must not transfer selection, editing or animation state to unrelated items. Virtualize large collections, recycling compatible presentations without leaking subscriptions, state or animations. Maintain logical item identity and accessibility independently of instantiated visuals.

```text
 list "quests" {
     items: bind(player.quests)
     item_template {
         quest_entry { title: bind(item.title) }
     }
     empty_template { label { text: "No quests" } }
     loading_template { spinner {} }
     error_template { label { text: bind(player.quest_error) } }
 }
```

Conditional placeholder content may genuinely create/remove instances, unlike presentation variants. Support retain, recreate, lazy-retain and compatible collection recycling policies. Empty/loading/error templates present observable state; host owns asynchronous operations and network requests. Designer supports sample data, item templates, branch previews and collection-size/state testing. Sample data is separate from application data and optionally stripped from compiled resources. Model interfaces, template grammar and virtualization algorithms remain open.

## 16. Legacy conversion (decision 16, revised)

Legacy migration is strictly one-way through separate tools depending on `haxial-compat` and the modern resource/document APIs. Modern runtimes and editors MUST NOT require compatibility code or legacy-specific serialization constructs. Applies to HAP and FNT (S3.1E, D18/D30: the approved tool is `haxial-migrate`, covering HAP v1/v2 → HAP v3 and FNT v2 → FNT v3 with batch conversion and structured reports). Conversion of legacy embedded UI resources (%VUU/%MNU) is **deferred indefinitely** (S3.1E, D18); the S3.1D import mapping for them is a historical record only. Converted output is ordinary modern data. Unresolved information belongs in conversion reports or optional sidecars, not HUI provenance blocks. No reverse export requirement.

Converters preserve understood geometry and appearance without automatically modernizing layouts. Use evidence-backed mappings only; unresolved KLBL/TXTS behavior, opaque command codes and unknown KNTR fields must not acquire invented semantics. Structural conversion is not behavioral parity. Existing reverse-engineering blockers remain open. Tool scope and executable names are approved (S3.1E, D18/D30: `haxial-migrate`, `huic`); packaging details and exact mapping tables remain implementation work.

## 17. Compiled resources and direct loading (decision 17 and amendment)

HUIC uses HCF v1 with `%HUI`; initial HUI resource version 1 is the proposed encoding assignment. The text and compiled forms share semantics. Compilation must not execute handlers, instantiate widgets or require a graphics backend. Resolve dependencies, validate, prepare native resources, intern/deduplicate and encode deterministically. Deployment supports source plus assets, compiled with registered dependencies, self-contained eligible assets/components and executable embedding. Custom implementations, handlers and models still require host registration.

### 17.1 Proposed logical section divisions

| FourCC | Contents |
|---|---|
| META | Identity, revision, metadata |
| STRS | Shared UTF-8 strings |
| SCMA | Schema requirements |
| IMPT | Imports/dependencies |
| COMP | Component definitions and entry points |
| NODE | Node hierarchy |
| PROP | Typed properties |
| LAYO | Layout and placement |
| ACTN | Actions and shortcuts |
| BIND | Bindings and event connections |
| VARI | Adaptive variants and conditions |
| ANIM | Animations and tracks |
| LOCL | Localization |
| A11Y | Accessibility |
| RSRC | Embedded resource directory |
| DATA | Resource payloads |
| DBUG | Optional authoring/diagnostic metadata |

These are logical divisions, not frozen required-section flags or record layouts. HCF header, directory, alignment, codecs, checksums, version and unknown-section handling remain governed by HCF. Prefer fixed-width records where practical, explicit little-endian fields, checked offsets/counts, typed references and independently addressable pools. Never serialize Rust native structs, pointers, usize, implicit padding or enum layouts. Define exact record sizes, offsets, null/optional representations, type tags, reference namespaces, required sections and canonical ordering in a subsequent encoding review. Preserve opaque references conservatively when editing; do not relocate unknown dependencies blindly.

### 17.2 Validated binary views

```rust
let source = UiDocument::from_str(text)?;
let compiled = CompiledUiDocument::from_bytes(include_bytes!("main.huic"))?;
let first = ui.instantiate(&compiled)?;
let second = ui.instantiate(&compiled)?;
```

Names/signatures are illustrative. Distinguish owned editable `UiDocument`, immutable binary-backed `CompiledUiDocument` and mutable live instances. Both document representations expose a common read interface. `from_bytes()` MUST NOT reconstruct text, invoke the text parser or require materializing an entire owned document. Validate binary integrity and references before exposing safe access. Borrow UTF-8 strings, bitmap bytes and validated record views where practical; compressed sections require decoding. Avoid unsafe alignment assumptions and unchecked casts. Support caller-owned bytes, executable-embedded static bytes and memory-mapped backing where available without requiring a mapping dependency. Backing storage must outlive views; owned/shared backing API remains open.

Validated immutable resources are reusable across instantiations, with independent mutable state. Cache schema/resource preparation only within compatible registry and host contexts. A fresh process still needs appropriate binary validation; `from_bytes()` is not a promise of zero validation or zero allocations. Zero-copy is a requirement where representation permits it, not a claim that compressed data, runtime bindings or widget instances need no work.

### 17.3 Build profiles, roundtrip and reload

Development builds retain source locations, comments, authoring metadata and sample data where available. Production may explicitly strip nonessential authoring information, deduplicate and compress eligible sections. Neither changes behavior. Decompile to semantically equivalent HUI; stripped formatting/comments cannot be reconstructed. Preserve unknown content or diagnose conversion limits. Deterministic output given identical source, dependencies, schema definitions and options; omit machine paths/timestamps by default.

Optional development hot reload for both encodings validates/prepares before activation; failure leaves previous interface operational. Preserve compatible identities, state, focus, bindings, animations and user overrides. Selectively recreate incompatible nodes; do not require replacing the context. Exact transactional activation and state-transfer APIs remain open.

## 18. Conformance and implementation gates

The following are acceptance requirements, not claims of implemented tests.

| Area | Required verification |
|---|---|
| Encoding | Golden text/binary fixtures; deterministic builds; semantic equivalence; decompile/recompile; malformed UTF-8, truncation, offsets, overflow, compression and budget failures |
| Binary views | No text parser invocation; borrowed payload access; repeated instantiation; independent mutable state; safe backing lifetime; compressed/uncompressed parity |
| Identity | Duplicate rejection, scoped instances, reparent/dock stability, rename aliases and reference updates |
| Components | Cross-document imports, typed parameters/slots, missing libraries, dependency cycles and expansion budgets |
| Bindings/actions | Type errors, feedback prevention, deterministic propagation, cleanup, shortcut conflicts and parameter validation |
| Profiles | Restore defaults, removed/new targets, aliases, schema changes, monitor/DPI recovery, atomic save failure |
| Preservation | Unknown nodes/properties/sections, comments/order, unsupported versions, explicit stripping and opaque dependency warnings |
| Appearance | Explicit origin resolution, denied asset access, palette preservation, nine-slice and state override parity, bitmap/procedural/hybrid rendering |
| Animation | Step and tween tracks, bitmap crossfade alpha, palette animation, manual-clock determinism, pause/seek/repeat, reduced motion, CPU/GPU equivalence within defined tolerances |
| Localization/a11y | Fallback, plural/argument handling, RTL and nonmirrored content, state preservation, relationships and virtualized accessibility |
| Windows/layout | Required vs preferred placement, ownership/modality, independent documents, native/embedded migration, dock roundtrip, unknown manager policy, adaptive toolbar identity and no oscillation |
| Dynamic content | Stable keys, sorting/filtering, recycling cleanup, conditional lifecycle, empty/loading/error previews |
| Reload | Failed replacement retains old interface; compatible state and profile preservation |
| Compatibility | Modern dependency graph excludes compat (direct and transitive, incl. optional features, build/dev/platform-specific deps, audited per S3.1E D31, `authoring-architecture-v1.md` §17); one-way converters report ambiguity without invented behavior |

Use the existing Rust workspace policy (Rust 1.100+, edition 2024, resolver 3); no invented lower MSRV or license. Obtain approval for new direct dependencies under the standing dependency policy. Test debug/release, formatting, Clippy and rustdoc. Headless model tests precede backend integration. Do not claim Windows runtime verification from cross-compilation alone.

## 19. Remaining encoding/API review items

Before freezing v1 interoperability, specify formal HUI/HUL grammar and canonical serialization; exact binary record tables and section requirements; text representation of embedded assets and opaque binary records; type/reference/namespace encoding; schema migration contracts; binding and action dispatch ordering; adaptive condition priority and oscillation handling; animation composition, interpolation and clock semantics; resource resolution/packaging; localization message/catalog format; profile application and reload transactions; Rust API ownership and error contracts. These are not permission to reopen approved capabilities or silently reduce scope. Any proposed change to approved architecture requires owner review.

Next design work: the public HUI document API (C10; demand-side requirements in `authoring-architecture-v1.md` §3, §5, §6, §10, §11), per-editor detailed design, then the revised S3 implementation roadmap (C11). No crates are scaffolded by this specification.

## Appendix A — Decision traceability

| Decision | Section |
|---|---|
| 1 Dual representation and ownership | 2–3, 17 |
| 2 Purpose-built text | 3 |
| 3 Extensions and magic | 2, 17 |
| 4 Persistent identity | 4 |
| 5 Cross-document components | 5 |
| 6 Declarative bindings | 6 |
| 7 Unified profiles | 7 |
| 8 Schema versions and preservation | 8 |
| 9 Appearance, bitmaps, explicit origins | 9 |
| 10 Animation and bitmap tweening | 10 |
| 11 Localization/accessibility | 11 |
| 12 Windows/composition | 12 |
| 13 Layout and adaptive variants | 13 |
| 14 Actions and shortcuts | 14 |
| 15 Dynamic content | 15 |
| 16 One-way external conversion | 16 |
| 17 Compiled resources/from_bytes | 17 |
