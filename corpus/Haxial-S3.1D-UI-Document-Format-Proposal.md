# S3.1D — Modern Serialized UI Document Format (Conceptual Proposal)

**Archived export of the S3.1D design-phase response, 2026-11-30.**
**Repository state at time of writing:** HEAD `d186fac` on `main` (working tree clean).
**Status:** Discussion draft for owner review — a conceptual proposal, not a formal
specification. No repository files were modified, no dependencies introduced, no
commits made.

**Labels used throughout:**
- **[A]** = approved requirement (source cited in the document).
- **[R]** = recommendation made in this proposal (needs owner decision).
- **[O-Qn]** = open item / conflict / trade-off, numbered for the decision checklist in §16.

---

## Provenance — inputs inspected

Repository preflight (all from committed state at HEAD `d186fac`, working tree clean):

- **Architectural inputs**: `modern-haxial-ui-architecture.md` (approved direction), `HCF-v1-specification.md` (draft for owner review; core owner-approved), `FNT-v3-specification.md` / `HAP-v3-specification.md` (drafts), `corpus/docs/architecture/{rust-workspace,s3-implementation-roadmap,s3-handoff}.md` (D1–D16, standing rules).
- **Legacy UI resources**: `corpus/research/appearance-edit/` docs 17/18/19 (the `%REZ`/`%VUU`/`%MNU` serialized UI resources, `widgetDesc`, 21-class registry, HOLD anchors, corner-form i16 geometry, `scaleQuad`, instance tables) and `data/vuu-trees.txt` (all six built-in window trees walked exactly).
- **Repo state**: workspace still contains only `haxial-core` + `haxial-compat`; `haxial-resource`, `haxial-font`, `haxial-ui` are reserved, not scaffolded.

This document is the S3.1D conceptual proposal for discussion. No repository files are touched.

---

# S3.1D — Modern Serialized UI Document Format (conceptual proposal)

## 1. Framing: three artifact classes

The modern UI architecture mandates a distinction the format must encode: **[A]** "Serialized UI documents and user layout profiles are distinct from HAP appearance resources. Persistent identity is name-based, not arena-handle-based. Workspace presets, user HUD layouts and default restoration must survive application restarts." (§11); **[A]** "Runtime handles must not be serialized as persistent identities" (§3).

**[R3]** I propose three distinct artifact classes with distinct lifecycles:

| Class | Owner | Mutability | Contents |
|---|---|---|---|
| **UI document** (authored) | developer, version-controlled, shipped with the app | changed only by author/editor | structure: windows, widget trees, typed properties, layout managers, components, actions, bindings, localization, a11y, appearance refs, default dock arrangement |
| **Layout profile** (user) | end user, app-owned, written at runtime (debounced) | changes with user activity | realized window geometry, realized dock tree, per-named-widget geometry overrides (HUD editing), user-persistent widget properties (schema-declared), selected tab / auto-hide state |
| **Transient runtime state** | runtime only | never serialized | focus, hover, press, open popups, in-progress editing, selection, and all generational handles (`WidgetId`, `WindowId`, `SurfaceId`) |

Rationale: the document is *source* (authored, diffed, reviewed); the profile is *state* (small, user-owned, silently written). Mixing them (e.g. profiles as sections inside the document) would make an immutable shipped artifact mutable on every user action and breaks diff/merge tooling. **[O-Q7]** The architecture separately names "docking presets" (§5.1) and runtime-layout-editing "named profiles" (§6.2) — I recommend **one unified layout-profile artifact** covering both (a HUD layout *is* geometry overrides plus dock arrangement). Please confirm.

Surfaces: `SurfaceId` is inherently runtime (GPU surface, DIB, offscreen buffer). The document declares **windows** (logical); the host maps windows→surfaces, including embedded frames on shared surfaces and headless contexts. **[O-Q20]** I recommend a window-level placement *preference* (`native | embedded | any`, default `any`) — the architecture assigns neither to the document nor to the host explicitly.

## 2. Container decision: text authoring format, not HCF (v1)

**[A]** HCF is a *common binary serialization architecture* for resources; "Future resource types **may** adopt HCF without modifying its fundamental structure" — permissive, not mandatory (HCF §1). **[A]** The architecture doc deliberately declined to assign "a new file extension or HCF resource tag" (§11), leaving encoding to this design phase.

Evaluation:

| Criterion | HCF binary | Human-readable text |
|---|---|---|
| Primary consumer | runtime (fonts/appearances are data) | people: authors, designers, reviewers, VCS, editor |
| Payload character | opaque binary pools (pixels, bitmaps) — HCF's strength | almost entirely structured small metadata — HCF's advantage evaporates |
| Unknown-content preservation | heavy machinery (HAP v3 §16 had to invent DATA-prefix preservation rules to avoid silently relocating referenced bytes) | **structural**: retain the unknown node's raw source span, re-emit verbatim — byte-exact lossless roundtrip by construction |
| Diff/merge/localization tooling | binary diffs | native |
| Determinism for VCS | built-in canonical byte layout | achievable: canonical serialization with preserved order + attached comments, normalized whitespace **[O-Q10]** |
| Precedent | HAP/FNT are *editor-generated resources* | legacy `%VUU`/`%MNU` were binary because they were **embedded in the executable's `.data`**, not because authoring favored binary — a constraint we are explicitly not carrying |

**[R1] Recommendation: the v1 canonical encoding is a purpose-specific human-readable UTF-8 text format; the document *model* is specified encoding-agnostically; an HCF-based binary encoding of the same model remains possible later (trigger conditions: asset embedding, very large documents, integrity-check needs) but is not designed now.** Do not pick YAML/JSON/TOML — a purpose-specific syntax (no new dependency, full control of grammar, comments, ordering, and raw-span preservation) is **[R1b]**. Coexistence in v1: **no** — one encoding avoids dual-format drift; a future binary is a *second encoding of the same model*, not a competing format.

Honest counter-arguments: text parsing is more code than reusing `haxial-resource`; no integrity checksum (acceptable — authored, version-controlled content); no compression (documents are small). If you prefer uniformity above all, the alternative is an HCF resource type (e.g. magic `%UID`) with the same model — I can spec that instead, but I recommend against it for v1.

**[R2] Extensions (owner decision, deferred by the architecture doc):** `.hud` for UI documents (Haxial UI Document), `.layout` for layout profiles. Text detection via a mandatory first-line header marker (the text analogue of `%HAP`/`%FNT` magic).

**Dependency note:** the text format intentionally *mirrors* the value vocabulary of the HAP v3 draft (N/O/S strings, F26.6 lengths, insets, RGBA, references) so cross-format references stay coherent — but it depends on no HCF *draft* detail. If HAP v3's draft changes in your review, the text value grammar follows the reviewed form.

## 3. Identity model

**[A]** Widget type identifiers: descriptive, case-sensitive UTF-8, no implicit normalization, no `haxial.` prefix on built-ins, third-party namespaces allowed (§3). **[A]** Identity table: `WidgetTypeId` (registered/interned), `WidgetName` (optional persistent instance name), `WidgetId`/`WindowId`/`SurfaceId` (runtime handles, never serialized) (§3). **[A]** "Persistent identity is name-based" (§11). **[A]** "name scoping and collision rules **remain to be specified**" (§3).

**[R4] Recommended scoping rules** (fills the approved gap):

- `WidgetName` is **unique across the whole document** (all windows, all component instances), optional — anonymous widgets are common.
- Document-global (not parent-scoped) because a core approved behavior is reparenting that **preserves identity** — docking undocks a panel across windows; a parent-scoped qualified name would change on every reparent and break every reference (bindings, a11y relations, layout-profile entries).
- Case-sensitive, no normalization, no U+0000; the text syntax defines a token pattern with quoting for any other UTF-8.
- **Name is the persistent identity; no per-node UUID.** The architecture says name-based identity; a UUID would add per-node bytes with no current consumer (rename = token replace, editor-assisted). **[O-Q3]** If you want refactoring-robust rename tracking for `haxial-uiedit`, that's the argument for an optional stable ID — I recommend deferring it.
- Uniqueness is **per document**. Composition of multiple documents in one `UiContext` is a runtime policy (rename/scope/reject) — the format cannot and should not govern it. **[O-Q14]**

## 4. Document model (v1 outline)

Top-level sections, in canonical order (order fixed = deterministic):

1. **Header** — format marker, `version: major.minor`, document identity (N), metadata (title, author, copyright, license, revision — mirroring HAP/FNT META discipline; license text describes the asset, grants nothing).
2. **`appearance`** — default appearance resource reference (by identity, resolved via host registry — **[A]** HAP v3: "Parent lookup is delegated to the host registry, never arbitrary file access"; same rule applies) + application-level override block.
3. **`components`** — reusable component/template definitions (§9).
4. **`actions`** — named action definitions (§7).
5. **`windows`** — window definitions, each: name (N), title (localizable), size constraints (min/max, resizable-edge capabilities may be disabled **[A]** §5), modal/owned relations between windows, placement preference **[O-Q20]**, window-level `appearance` override **[A]**, override blocks, and the root widget tree. Multiple windows **[A]** §5.
6. **`localization`** — locale string tables (§10).
7. Layout profile is a *separate document kind* (same text family): header + profile name + window geometries + dock tree + per-widget overrides (§8).

**Widget node** (every node, uniform):

```
widget  [name <N>]            // type = WidgetTypeId (UTF-8)
  layout { … }                      // layout-property bag, interpreted by the PARENT's manager
  property <name> =  …       // typed, schema-defined values
  override { … }                    // appearance override block (§6)
  a11y { … }                        // accessibility metadata (§10)
  … children …
```

**[A]** Standard inventory of 59 identifiers (§8) constrains *built-in* types; unknown names are not invalid — they are *unregistered* (§5 below).

Illustrative snippet (non-normative syntax, shown only to make the model concrete):

```
# HAXIAL UI DOCUMENT 1.0
document "appearance-edit.preview"
version 1.0

appearance "haxial.default"

action "document.save"
  label @"doc.save.label"
  shortcut { keys "ctrl+s", scope application }

window "preview"
  title @"win.preview.title"
  size { min 320x240, max 4000x4000 }
  layout-manager absolute
  widget container name "root"
    layout { x 0, y 0, width 360, height 340 }
    widget tab_view name "tabs"
      layout { x 0, y 20, width 360, height 320 }
      widget view name "misc"
        widget label
          text @"lbl.name"
        widget text_field name "name-field"
          layout { x 110, y 10, width 260, height 26 }
        widget slider name "scale-x"
          value 50
          on value_changed -> handler "on_scale_x"
```

## 5. Typed properties, schemas, and lossless preservation of unknown types

**[A]** "Registered custom widgets supply typed schemas and defaults so existing themes remain usable" (§9); custom widgets "define typed properties, persistent state, … appearance schema, … editor metadata" (§10); **[A]** "Unknown/uninstalled widget types **must retain identifiers, properties and layout information** on load/save, with a missing-widget placeholder rather than silent deletion" (§11).

Model: the **widget schema** (property names/types, event names, part names, state dimensions, a11y defaults, which properties are *user-persistent*) lives in the **runtime registry** (registered by widget implementation crates), **not** in the document — the document carries property *values by name*. This is consistent with HAP v3 STYL, which stores a schema identifier + schema version *because HAP is a resource*; the document is source and is validated by the editor at authoring. **[O-Q13]** Note the asymmetry explicitly; I believe it is defensible (resources validate against schemas at load; documents retain-and-warn).

Value grammar (text): string, integer, fixed-point length (`12`, `12.5` → F26.6), boolean, enum by registered name, reference (appearance/font/action/component/widget/image/brush by N), list, color literal. **[R6a]** Geometry uses **F26.6 logical units** (the HAP v3 `F` primitive) in **offset+size form** — legacy i16BE and corner form are deliberately **not** carried (§11).

**[R11] Preservation/forward-compat policy** (the heart of the approved lossless requirement):

- **Unknown widget type** → parse the *envelope* (type, name, layout bag, child structure) + **retain the node's raw source span**; runtime shows a missing-widget placeholder (designer: outline + name + "missing" marker; app: space-preserving invisible node by default, policy-definable). Roundtrip re-emits the raw span **verbatim** → byte-identical unknown content.
- **Unknown property on a known widget** → retain raw, warn, never fail, never coerce.
- **Known property, value type no longer matching schema** (schema evolved) → retain raw, warn; the widget implementation is the only consumer of the value.
- **Unknown top-level section** → retain raw, warn.
- **Syntax errors / structural errors (duplicate names, broken references, malformed trees)** → reject the document with line:column diagnostics. Authored content must be *clean*; only *unknownness* is tolerated.

## 6. Layout managers and layout-specific child properties

**[A]** Ten managers (`absolute`, `horizontal`, `vertical`, `grid`, `form`, `anchor`, `overlay`, `flow`, `split`, `dock`), interchangeable, extensible through public APIs, independent of container type; "Changing a manager does not destroy children" (§6); full sizing model (min/preferred/max, expansion, stretch, aspect, margins, alignment, padding/spacing) and `Visible`/`Hidden`/`Collapsed` (§6).

**[R6] Structural split** (recommendation):

- **The parent** declares its `layout-manager` plus **manager configuration** (grid: column/row definitions; split: orientation; flow: wrap + spacing; dock: workspace config).
- **Each child** carries a **layout-property bag** in its own node, interpreted by the *parent's* manager: `absolute` reads `x/y/width/height`; `horizontal/vertical` read `stretch/expand/alignment`; `grid` reads `column/row/column-span/row-span`; `anchor` reads `anchor/offsets`; `overlay` reads stacking order/alignment; `split` reads `size`; `form` reads label/control role + row.
- Rationale: one shared property namespace, manager-interpreted, is what makes "change manager without destroying children" work — children keep their bag; the new manager reads what it understands and the rest is retained (and re-emitted) untouched. A parent-side per-child table would duplicate child state and break reparenting.
- Custom managers (registered at runtime) read the same bag. Unknown manager name → retain; fallback behavior is **[O-Q15]** (I recommend: designer reports an error; runtime falls back to `absolute` if the bag has geometry, else a "layout unavailable" placeholder).

## 7. Actions, signals, and declarative event bindings

**[A]** "Reusable actions have identifiers such as `document.save`, enabled/visible/checked state and invocation from menus, toolbar buttons, shortcuts, controllers or code. Associated controls stay in sync. Shortcut scopes include application, window, focus scope and widget" (§7); **[A]** 11 named semantic events (`clicked`, `check_changed`, `value_changed`, `editing_finished`, `text_changed`, `submitted`, `selection_changed`, `item_activated`, `close_requested`, `closed`) (§7); **[A]** "Typed signals and managed connections are supported without mandatory macros. Ordering is deterministic; disconnection is safe; widget-owned subscriptions are cleaned up. No mandatory global bus" (§7).

Model: signals/connections are the **runtime API** (Rust, per the architecture). The **format** carries:

1. **Action definitions** — named document entities: `label` (localizable), `shortcut { keys, scope }` (portable key spec, e.g. `ctrl+shift+s` — *not* legacy VK codes), `icon` (appearance ref), initial `enabled/visible/checked` state. The action is a runtime entity; the app or the framework provides its *behavior* ("invocation from code" **[A]**).
2. **Declarative bindings** (v1, **[R8]**):
   - `on <event> -> <action>` — invoke a named action (menu items, buttons, etc. reference actions; "associated controls stay in sync" falls out: the control renders the action's label/state).
   - `on <event> -> handler "<name>"` — a **named handler the host application must provide**; the document declares the contract, the runtime types the payload from the event's semantic type, and a missing handler at runtime is an explicit error. This is the clean document/app boundary: the document is declarative; behavior lives in the app or in built-in action semantics.
3. **Excluded from v1 [O-Q6]**: pure data bindings (`on slider.value_changed -> set label.text = …`) and string-template values. They are useful but pull the format into expression-language territory; recommend deferring (the editor can generate equivalent handler code if ever needed).
4. **Menus**: `menu`/`menu_bar` are widgets whose child model is a typed **item list** (per the menu schema): item = label (localizable) + optional icon + optional **action reference** + separator/tickable/static states + optional own shortcut. This generalizes legacy `%MNU` (id/value2 command codes → action references or handler placeholders; u16BE accelerator → portable key spec).

## 8. Docking, floating panels, tabbed workspaces

**[A]** `dock_area`/`dock_panel`/`splitter`/`tab_view`; nested splits, tab groups, floating (embedded/native), auto-hide edge tabs, drag targets/previews, cross-window docking, per-panel restrictions, no fixed nesting depth; "Workspace layouts and named presets persist **by stable names, not runtime handles, independently of HAP**. Support restoration of defaults" (§5.1).

**[R9] The key decision: one dock-tree grammar, used in two places.**

A **dock tree** is a recursive structure of: `split (orientation, ratio, children…)`, `tab-group (ordered tabs)`, `panel "<name>"`, `floating (panel name + window geometry)`, `auto-hide (edge, panel name)`, with panel references **by name** (never handles — **[A]**).

- The **UI document** declares *dock intent*: which panels exist (a `dock_panel` is a named widget whose content is any subtree, possibly a component instance), per-panel restrictions (which `dock_area`s accept it), and the **default dock tree** per `dock_area`.
- The **layout profile** stores the **realized dock tree** (user-arranged splits/tab order/floats/auto-hide/selected tab).
- Startup: use the profile if present for this app+profile name, else the document's default; "restore defaults" = discard profile, use document.
- Cross-window docking: the realized tree may place a panel in a different window than the authored default; reparenting preserves identity/content state **[A]** §4/§5.1.
- `tab_view` outside docking is the same widget used as a container (tabs = titled children); the grammar overlap is intentional.

This satisfies "presets persist independently of HAP" **[A]**: docking state lives in the profile, never in `.hap`.

## 9. Reusable components and templates

**[A]-adjacent**: the architecture mandates composite/custom widgets and editor discovery (§10) but does not specify document-level templates — treat this whole section as **[R12, new]**.

- A **component** is a named, parameterized widget subtree defined in the document's `components` section: typed **parameters** (name + type + optional default), a root subtree, and declared **ports** (stable names for internal nodes the outside world may reference).
- **Instantiation**: a node whose `type` is a component name, with `params { … }`. Component names live in the same identifier namespace as widget types (built-in components, if ever, un-prefixed; third-party namespaced).
- **Name scoping**: names *inside* a component definition are **component-scoped** (two instances may both contain `ok-button`). External references (bindings, a11y relations, profile entries) must use **ports**; internals get mangled instance-qualified names for debugging. This is the standard template approach and it protects the document-global uniqueness rule (§3). **[O-Q4]**
- **v1 scope: components are same-document only.** Cross-document component libraries (a document importing components from another) are deferred — the host-registry reference mechanism would exist, but I recommend not designing the library format now **[O-Q9]**.
- Components compose with custom widget types (a component's root may be a registered custom type) and with placeholders (`accepts` may name a component).

## 10. Localization and accessibility

**[A]** "Use Unicode throughout. Support LTR/RTL… Runtime language changes preserve UI identity and state. Localized numbers/dates/times and locale-aware sorting" (§12); **[A]** a11y: "semantic role, name, description, value, state, actions and relationships… Accessibility tree need not equal widget tree; exclude decorative internals and expose virtualized items" (§12).

**[R13] Localization model**: localizable string *properties* (label/title/placeholder-text/a11y name+description) take a **string key**; a `localization` section holds per-locale tables mapping key→text. Key rules = widget-name rules (document-global, stable, case-sensitive). Base locale = the locale of the inline default text; missing locale falls back to base, then to the key itself (flagged at design time). Runtime language is a **runtime/user setting, not in the document** (the document declares which locales it carries). Because identity is structural (names/handles), language change preserves identity/state **[A]** automatically. **[O-Q8]** Key policy: I recommend **explicit keys with editor-generated defaults** (auto-key from default text on first authoring) — implicit-only keys are fragile for refactors.

- Locale-aware numbers/dates and locale-aware sorting are **runtime services** (app/host provides); the format only guarantees per-locale strings and stable identity.
- Optional document/window-level `direction: ltr|rtl` base direction (mirroring: runtime-configurable **[A]** §12).

**[R14] A11y model**: most a11y data is *derived at runtime* from the widget type's schema (role from type, value from state, name from label property). The document carries the **overrides and relations**: `a11y { role = …, name = @key, description = @key, hidden = true (excluded from the a11y tree — decorative), label-for = <widget name>, described-by = …, controls = … }`. Virtualized items are a data-widget/delegate concern (runtime), with a schema-declared marker; the format does not enumerate virtual children.

## 11. Placeholders and dynamically supplied content

**[A]** "`placeholder` preserves legacy HOLD's named geometry-anchor concept… reserves space when empty, is normally invisible unless styled, accepts replaceable dynamic content and arranges that content within constraints. Its own identity persists when populated. The designer displays an identifiable outline and name. It is distinct from `spacer`" (§6.1).

**[R7]** Model: `placeholder` is a **container with 0..1 content children** plus an optional `accepts` constraint (validated at runtime insertion; surfaced to the editor). The document may contain prototype content (design-time display); the runtime may replace or clear it. Named placeholders are what the *application* finds to inject content — the direct modern successor of the legacy HOLD anchors (prvw's `sbhd/sbhs/…` named anchors that the app rewrote with bound scrollbar objects, doc 17 §18.2/§19.5). `spacer` remains a leaf reserving layout space (`stretch` or fixed size), hosting nothing.

- General dynamic content (list/tree/table items, tab pages built at runtime) follows the same principle: the document declares the container + optional **item template** (component instance); the model/delegate **[A]** §8.2 populates at runtime — a million rows never become a million authored nodes.

## 12. Appearance references and scoped overrides

**[A]** HAP v3 governs presentation (named resources, typed styles, semantic parts, state selectors); override precedence **[A]**: "built-in defaults; registered widget defaults; inherited HAP; selected HAP; application overrides; window/subtree overrides; individual widget overrides; user runtime preferences" (§9); atomic activation **[A]**; runtime preferences **not serialized into HAP** (HAP v3 §14 — same boundary for the document: user prefs live in the profile/runtime, not the document).

**[R10]** Model:

- `appearance "<identity>"` may appear at: document root (= **application overrides** level), window (= **window** level), and any other node (= **subtree** level — **[O-Q11]**, the precedence chain names "window/subtree overrides" but only per-window override is separately called out in §5; I recommend allowing it at any node with nearest-ancestor-wins). The host registry resolves identities (no paths, no network **[A]** HAP v3 META rule).
- `override { <property> = , … }` blocks map to the chain's override levels: at a node = **individual widget override**; an explicit subtree-scoped form = **window/subtree override**. Values use the HAP STYL property-value vocabulary in text form.
- **v1 restriction [R10b]**: document overrides are plain property assignments **without state selectors** (no required/excluded masks). State-dependent presentation stays in HAP STYL where the selector machinery already exists **[A]** HAP v3 §10. **[O-Q12]** Exact merge semantics (self vs subtree scoping, how document overrides compose with STYL rules) must be defined in the formal spec — the chain order is approved, the intra-level merge is not yet pinned down anywhere.

## 13. Versioning, validation, forward compatibility

- **[R15a] Versioning**: header `version: major.minor`. Major = potentially incompatible (reader may refuse with a clear error); minor = additive (new sections/properties; older readers retain-and-warn). This mirrors the three-level HCF versioning *philosophy* (container/resource/section) in text form without adopting its mechanics.
- **[R15b] Staged validation** (HCF/HAP-style layering): (1) header + syntax (reject on error, line:column); (2) structure: tree well-formedness, name uniqueness, reference resolution (reject); (3) schema validation against registered schemas: property types/ranges, manager properties, dock-tree validity, template port consistency (unknowns → retain+warn per §5); (4) semantics: cycles, conflicting shortcuts, placeholder/`accepts` mismatches (reject).
- **[R15c] Deterministic canonical serialization** for VCS/CI: fixed section order, children order and property order **preserved as authored** (the parser keeps token order), comments **attached to their owning construct** and preserved, whitespace normalized. Roundtrip is idempotent at the level of (order, comments, content) but not necessarily byte-exact for arbitrary hand-formatting. **[O-Q10]** If you require full byte-exact roundtrip for arbitrary authoring, the alternative is a raw-span-preserved model (heavier parser); I recommend the attached-comments model for v1.
- No integrity checksums in the text format (authored, VCS-tracked content); a future binary encoding would inherit HCF's CRC-32C.

## 14. Layout profile content (the user artifact)

**[R16]** A layout profile is a small document of the same text family: header (kind: layout-profile, version), profile name, then per window: realized geometry (position/size, native vs embedded as actually placed), the **realized dock tree** (shared grammar, §8), auto-hide state, selected tab, and **per-named-widget overrides**: layout-bag values the user changed (HUD editing: moved/resized/anchored widgets — the approved §6.2 runtime-editing "named profiles persist by stable names") plus **user-persistent properties** — which widget properties are user-persistent is **schema-declared** (the architecture already requires custom widgets to define "persistent state" **[A]** §10; extending that declaration to all schemas is a small addition I'm making explicit). Everything else (focus, hover, scroll *inside* a transient view, handles) is out of scope — never serialized.

- Profiles are per-user, per-application-identity, per-profile-name (docking "named presets" = multiple profiles); stored where the host puts user data; written debounced; absence = document defaults (default restoration **[A]**).

## 15. Legacy UI resource import

The legacy serialized UI resources are the six `%VUU` window payloads + three `%MNU` menus embedded in the executable (doc 17; `data/vuu-trees.txt`), plus per-window compiled instance tables. There is **no legacy UI file format on disk** — so import is a **one-time authoring tool** producing `.hud` files a human reviews, in the spirit of FNT v3 §13 (import into a modern model, validate, serialize; document the mapping; report ambiguities; never fabricate meanings).

Mapping (each row: legacy → modern, with the evidence basis):

| Legacy (CONFIRMED, docs 17/18/19) | Modern | Notes |
|---|---|---|
| `VWIN` root + window-own block (client quad `{cW,cH,maxW,maxH}`, title pstr) | `window` def (size/max, title) | outer geometry all-zero in corpus → no initial position |
| `widgetDesc` class FourCC | widget type via the approved mapping table (arch §8.1) | `KLBL` vs `LABL` distinction is **unresolved** **[A]** → map both to `label`, record original tag as a comment; `TXTS` behavior mapping "to be verified" **[A]** → import as `text_field`/`label` with explicit note; `BOX!`→`frame` per the approved table |
| Corner-form i16BE quad `{x1,y1,x2,y2}` | offset+size F26.6 `{x1,y1,x2−x1,y2−y1}` | lossless widening; mechanical; degenerate quads documented |
| Instance FourCC + per-window instance table | document-global `name` (verbatim: `naam`, `vers`, `sbhd`…) | 4-char limit dropped; no table indirection |
| mode bits (visible 0x08 / enabled 0x10) | initial `visible`/`enabled` properties | per doc 17 §16.1 |
| `KNTR` (only container with children; tabs) | `tab_view` (absolute positioning otherwise) | KNTR's 12-byte payload field C semantics **unknown** → discard with report (no fabricated meaning) |
| `HOLD` named anchors (0 payload in corpus) | `placeholder` (named, geometry from quad) | direct successor — §6.1 of the architecture literally preserves this concept |
| `SLDR` payload (value, max, ticked) | `slider` initial `value`/`max` properties | format import is unaffected by the **SLDR thumb-formula blocker** — the value is initial state, not a behavioral claim (standing rule preserved) |
| `BPMN` payload → `MENU` ref → `%MNU` items | `menu_button` + `menu` items | item flags (separator/disabled/tickable/static/icon, doc 17 §8.2) → item states; title pstr → localizable label; **command id/value2 (opaque codes) → placeholder action names + raw code retained as comment** (no invented semantics); accelerator u16BE VK → portable key spec via the existing 116-entry VK table (`corpus/data/win32/event-translation.json`) |
| `%MNU` icon index → appearance `%IKN` | icon appearance-resource reference | requires the explicit slot→identity mapping table (HAP v3 §17 legacy-migration approach) |
| pstr strings (length-authoritative, possible BOM/garbage tail) | UTF-8 text | decode policy explicit; record undecodable bytes per AGENTS.md |

**Deliberately not carried into the modern format**: FourCC identity and its three-representation confusion; i16BE geometry range/endianness; corner form (representation, converted); BE structural endianness; pstr; instance-table indirection; in-exe distribution; "version 1 only, no evolution story"; the conflated 16-bit state word (modern: independent typed properties per the D16 state model); opaque command ids (→ named actions); single-container reality (→ 10 managers); absence of profiles/localization/a11y/templates/schemas.

Import limitations (stated, per the standing rules): runtime-built content (HOLD pages hosting runtime `CLST` lists) becomes placeholder + app-built content, as in the modern model; exact `TXTS`/`KLBL` behavior is an evidence-closure task, not something the importer guesses; no behavioral parity claims — structural import only.

## 16. Architectural conflicts, trade-offs, and open items

**Conflicts/gaps found in the approved material:**

1. **[GAP, approved]** Name scoping/collision rules "remain to be specified" → **[R4]** proposes document-global.
2. **[GAP, deliberate]** No extension/HCF tag assigned (arch §11) → **[R2]** proposes `.hud`/`.layout`.
3. **[TENSION]** HAP v3 STYL stores a *schema version* per style record; the UI document would store none (registry knows the current schema; unknowns retained). I believe this asymmetry is correct (resource vs source) but it is an explicit design choice → **[O-Q13]**.
4. **[TENSION]** The architecture lists "window/subtree overrides" in the precedence chain but only "per-window appearance overrides" in §5 → **[O-Q11]**.
5. **[TENSION]** Docking presets (§5.1) and HUD editing profiles (§6.2) are named as separate persistence concepts → **[R3/R16]** unify them into one layout-profile artifact → **[O-Q7]**.
6. **[NOTE]** HCF v1 / FNT v3 / HAP v3 are all still *drafts pending your review*. The text-format proposal deliberately depends only on the **owner-approved** portions (HCF §1 list; the FNT/HAP approved-architecture paragraphs) and on shared *conventions* that will be re-confirmed against whatever form those drafts take after review.
7. **[NOTE]** Crate placement **[O-Q19]**: I recommend the **document model + text encoding in `haxial-core`** (backend-neutral contract, consumed by `haxial-uiedit`, `haxial-appearanceedit`, apps, and the runtime — analogous to shared geometry, D7; not a utility grab-bag, D1), with **registry-based semantic validation and runtime instantiation in `haxial-ui`**. No crate is scaffolded by this design.
8. **[TRADE-OFF]** Text vs binary is decided by authoring workflow, not uniformity (§2). If the owner values a single serialization family more, the HCF-alternative keeps all of §3–§14 (the model is encoding-agnostic) and changes only §2 and §13 mechanics.
9. **[TRADE-OFF]** Roundtrip fidelity: order+comments preserved, whitespace normalized (**[R15c]**) vs full byte-exactness (heavier parser) → **[O-Q10]**.
10. **[PRESERVED]** The SLDR discrepancy and all doc-23 preserved-open items are untouched by this design; import never promotes them.

**Decision checklist for you (each maps to a recommendation above):**

| # | Question | My recommendation |
|---|---|---|
| Q1 | v1 encoding | Human-readable text, model-first, HCF binary deferred as a possible second encoding (R1) |
| Q2 | Extensions | `.hud` + `.layout` (R2) |
| Q3 | Name scoping / UUIDs | Document-global unique, name = identity, no UUID (R4) |
| Q4 | Component naming | Definition-scoped internal names + declared ports (R12) |
| Q5 | Action behavior boundary | Document declares + binds; app/framework provides handlers (R8) |
| Q6 | v1 binding forms | event→action, event→named handler only; data bindings deferred (R8) |
| Q7 | Profile unification | One layout-profile artifact for docking presets + HUD editing (R16) |
| Q8 | Localization keys | Explicit, editor-generated (R13) |
| Q9 | Cross-document components | Deferred (R12) |
| Q10 | Roundtrip fidelity | Order + comments preserved, whitespace normalized (R15c) |
| Q11 | Subtree appearance refs | Allow at any node (R10) |
| Q12 | Document override expressiveness | Plain property assignments, no state selectors in v1 (R10b) |
| Q13 | Schema-version asymmetry (HAP vs document) | Accept the asymmetry as documented |
| Q14 | Multi-document composition | Runtime policy, out of format scope |
| Q15 | Unknown layout manager fallback | Designer: error; runtime: `absolute` if geometry present, else placeholder (R6) |
| Q19 | Crate placement | Model+encoding in `haxial-core`, validation/instantiation in `haxial-ui` |
| Q20 | Window placement preference | `native \| embedded \| any`, default `any`, host decides |

## 17. Suggested next steps (no action taken)

1. You review/decide Q1–Q20 above (particularly Q1, Q2, Q3, Q7 — they shape everything downstream).
2. On approval, I write the **formal specification** (document model + text encoding + validation rules + conformance tests + import mapping table), as a review draft in the same style as the FNT/HAP v3 specs — still no implementation.
3. Implementation (crates, parser, editor integration, import tool) would be a separately authorized milestone, paired with the `haxial-resource`/`haxial-ui` work, and the import tool validated against the six built-in trees in `data/vuu-trees.txt` as ground truth.

Per the standing directive for this design phase, no repository file was modified, no dependency added, and nothing was committed.
