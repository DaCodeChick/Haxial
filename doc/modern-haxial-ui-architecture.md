# Modern Haxial UI Architecture Specification

**Status:** Approved architectural direction; implementation interfaces pending validation  
**Revisions:** Reconciled with the S3.1E authoring architecture consolidation (2026-11-30): multiple-context clarification (§4), shared editing module pointers (§6.2, §9, §10, §11), preview verification row (§13), deferred-decisions update (§14). Reconciled with the S3.1E final ratification (2026-11-30): base preview independent of authoring features with visual tooling under `haxial_ui::edit` (§4, §13), foundational diagnostic contracts in `haxial-core` (§4). Authoritative authoring architecture: `authoring-architecture-v1.md`; workspace decisions D17–D35.  
**Scope:** Retained-mode UI framework, standard widgets, extension contracts, host integration and editor-facing capabilities.

## 1. Normative scope

MUST denotes a required architectural behavior; SHOULD denotes a preferred behavior subject to documented justification; MAY denotes an optional capability. This specification consolidates the design discussion, not a claim that these capabilities are implemented. Illustrative identifiers are not finalized Rust signatures. HCF v1, FNT v3 and HAP v3 are separate format specifications; this document does not redefine their binary encodings. Legacy compatibility is distinct from modern behavior.

## 2. Goals and boundaries

The framework MUST support traditional desktop applications, game HUDs, visual editors and headless testing through a common retained-mode widget architecture. Multiple native and embedded windows, docking, custom widgets, runtime layout editing, theme independence, accessibility and internationalization are foundational requirements. Built-in widgets MUST use public extension contracts wherever possible; equivalent third-party controls must not require private framework APIs.

Rust 1.100 or later, edition 2024 and workspace resolver 3 are the project baseline. Prefer safe Rust; isolate necessary unsafe code to platform and FFI boundaries. Do not introduce dependencies, licenses, lower toolchain requirements or new workspace members without applicable owner authorization. No async runtime, proprietary compiler or mandatory procedural macro is required for widget development.

### 2.1 Component boundaries

| Component | Responsibility |
|---|---|
| `haxial-core` | Shared backend-neutral primitives and contracts (incl. feature-gated `history`/`edit`/`animation` modules and the foundational `PropValue` contract — `authoring-architecture-v1.md` §2, D17) |
| `haxial-resource` | HCF container mechanics, not widget semantics |
| `haxial-font` | Font definitions, loading, glyphs, metrics and fallback |
| `haxial-compat` | Legacy formats and translation, not modern runtime identity |
| `haxial-ui` | Widget ownership, layout, interaction, styling, accessibility semantics (incl. feature-gated `edit`/`animation`/`clipboard` modules — `authoring-architecture-v1.md` §2, D17/D22/D24/D25) |
| `haxial-win32` | Native Windows integration and rendering |
| `haxial-wgpu` | GPU rendering and cross-platform host integration |
| `haxial-bevy` | Integration with existing Bevy rendering, windows, input and scheduling |
| `haxial-uiedit` | Visual UI design |
| `haxial-appearanceedit` | Appearance resource editing and previews |
| `haxial-fontedit` | Bitmap font editing |

Approved official executables (S3.1E, D18): the three editor applications above, plus the headless tools `haxial-migrate` (one-way HAP/FNT legacy migration; %VUU/%MNU migration deferred indefinitely) and `huic` (HUI compiler CLI: compile, decompile, validate, inspect, dependency enumeration) — `authoring-architecture-v1.md` §16.

The UI core MUST NOT require a native window, GPU device or platform event loop. Backend-specific types must not leak into portable widget contracts. Bevy integration must reuse the host's existing device, queue, windows and lifecycle rather than establish a competing runtime. Headless contexts must support layout and semantic testing.

## 3. Identity and registration

Modern widget identifiers MUST be descriptive, case-sensitive UTF-8 strings with no implicit Unicode normalization. Built-in names have no `haxial.` prefix. Third parties may use namespaces such as `audio.dial` or `inventory.slot`. FourCCs remain confined to legacy compatibility and binary container tags.

| Identity | Meaning |
|---|---|
| `WidgetTypeId` | Registered type, interned at runtime |
| `WidgetName` | Optional persistent developer-assigned instance name |
| `WidgetId` | Opaque generational runtime handle |
| `WindowId` | Window identity independent of widget identity |
| `SurfaceId` | Rendering/input surface identity independent of windows |

Duplicate type registrations MUST be rejected. Runtime handles must not be serialized as persistent identities. Stale handles must never resolve to a different live widget. Persistent names support lookup, designer references and layout restoration; name scoping and collision rules remain to be specified.

## 4. Ownership and lifecycle

A `UiContext` owns an arena of widget instances. A process may host multiple `UiContext`s (owner-approved, S3.1E; `authoring-architecture-v1.md` §10.1, D25); each context is thread-affine and the host schedules ticks. **Base preview capabilities are independent of authoring features** (multiple independent thread-affine contexts, immutable-resource sharing, incremental updates, offscreen rendering are ungated framework-base capabilities); **visual preview tooling** belongs under `haxial_ui::edit` (S3.1E final ratification, `authoring-architecture-v1.md` §10.2, D25). **Foundational structured diagnostic contracts belong in `haxial-core`, independently of feature gates** (S3.1E, D33). Parent and child links use handles rather than pervasive `Rc<RefCell<T>>`. A widget has at most one parent, ordered children and no cyclic ancestry. Multiple root trees are supported. Destroying a widget destroys its descendants; detachment is distinct from destruction. Reparenting preserves identity and internal state.

Common structural data includes identity, hierarchy, layout constraints and computed geometry, state, appearance selection and overrides, invalidation flags and widget-specific behavior/data. The exact storage representation is not prescribed.

Lifecycle: create, attach, measure, arrange, paint, update/event processing, detach or destroy. Measurement, arrangement and painting repeat as invalidated; painting is not a prerequisite for receiving all events. Detached widgets may be retained and reattached.

Structural changes requested during active traversal MUST execute at defined safe synchronization boundaries. Creation, destruction, reparenting, child reordering and window/popup changes must not invalidate active traversal. Ordinary property changes need not all be deferred. UI mutation occurs on the context's owning thread; background workers may submit commands or data updates. Widgets are not unnecessarily required to implement `Send + Sync`. Exact callback borrowing, reentrancy and command scheduling require prototypes.

## 5. Windows, surfaces and docking

A context MUST support multiple independent native windows and multiple embedded movable/resizable window frames on a shared surface. Closing one window must not implicitly terminate the application or destroy unrelated windows. Native and embedded windows support HAP decorations, independent positioning, sizing, activation, stacking, focus subject to activation, modal/modeless dialogs, owned tool windows, runtime creation/destruction and per-window appearance overrides. Native surfaces may have independent DPI. Backends expose capability limitations explicitly.

All four edges and four corners MUST support resizing by default for resizable windows. Corners take precedence over edges; hit thickness is independent of visual border thickness. Enforce size constraints and maintain pointer capture during resizing. Directions may be disabled independently; invisible resize regions are valid. A decorative bottom-right grip is optional, not the sole resizing mechanism. Expose reusable `resize_grip` behavior. Use horizontal, vertical and both diagonal resize cursors as appropriate.

### 5.1 Docking

`dock_area` manages a workspace; `dock_panel` hosts dockable content. `splitter` and `tab_view` are reusable outside docking. Docking supports nested horizontal/vertical splits, tab groups, floating embedded/native windows, auto-hide edge tabs, drag targets and placement previews, cross-window docking within compatible contexts, per-panel restrictions and keyboard alternatives. No arbitrary fixed nesting depth is imposed; resource safety limits may apply.

Docking and undocking MUST preserve widget identity and content state through reparenting, including document state, undo history, selection and scroll position. Workspace layouts and named presets persist by stable names, not runtime handles, independently of HAP. Support restoration of defaults. Docking indicators, headers, splitters, tabs and frames are themeable. Complete docking implementation may follow basic layout and widgets, but core architecture must accommodate it from the start.

## 6. Layout

Layout managers are interchangeable and extensible through public APIs, independent of container type. Changing a manager does not destroy children.

| Manager | Behavior |
|---|---|
| `absolute` | Explicit coordinates and dimensions; legacy layout compatibility |
| `horizontal`, `vertical` | Sequential arrangement |
| `grid` | Rows, columns and spanning cells |
| `form` | Label/control arrangements |
| `anchor` | Parent-relative edges, center and offsets |
| `overlay` | Overlapping children in stacking order |
| `flow` | Sequential wrapping |
| `split` | Resizable regions |
| `dock` | Docking workspace |

Widgets support minimum/preferred/maximum dimensions, fixed and content-derived sizing, expansion, relative sizing, stretch weights, aspect constraints, margins and alignment. Containers support content padding and spacing. Measure desired size under supplied constraints, then arrange actual bounds top-down. Width-dependent measurement (wrapped text) must work. Exact constraint solving and rounding rules are deferred.

`Visible` paints and participates in layout; `Hidden` does not paint but reserves space; `Collapsed` does neither. Invalidate measurement for size-affecting changes, arrangement for position changes and painting for visual-only changes. Propagate invalidation as needed and cache unaffected subtrees. Logical coordinates and UI scale are distinct from physical DPI.

### 6.1 Placeholder

`placeholder` preserves legacy HOLD's named geometry-anchor concept while participating in modern layout. It reserves space when empty, is normally invisible unless styled, accepts replaceable dynamic content and arranges that content within constraints. Its own identity persists when populated. The designer displays an identifiable outline and name. It is distinct from `spacer`, which reserves empty layout space rather than hosting content.

### 6.2 Runtime layout editing

Applications may enable unlock/move/relock editing, with no ongoing editing-related processing required when unused. Eligible widgets or groups can move, resize, scale, change anchors, visibility and stacking; support grid/widget/edge snapping, individual locks, undo/redo and individual or global reset. Developers independently control permissions and can expose a composite as one editable unit.

Editing respects the layout manager: absolute coordinates, anchor offsets, sequential reordering, grid cells/spans, split ratios, docking or overlay stacking. Custom managers expose editing behavior. Normal interaction resumes when locked. Named profiles persist by stable names and remain independent of appearance. Shared editing infrastructure serves game HUDs, desktop workspaces and the visual editors; applications choose editing UI and exposed capabilities. The shared editing infrastructure is provided by the feature-gated modules `haxial-core::history`, `haxial-core::edit` and `haxial-ui::edit` (`authoring-architecture-v1.md` §2, §4; D17, D20); editing features are disabled by default and transactional editing supports coalescing, cancellation, rollback and saved-state checkpoints with flexible history representations.

## 7. Input, events and actions

Backends normalize pointer, keyboard (physical/logical keys, modifiers, repeat), Unicode text/IME, multitouch, pen (pressure/tilt/eraser/proximity), gamepad buttons/axes/navigation, internal and external drag/drop and window lifecycle events. Unsupported platform capabilities are explicit.

Routed events support capture, target and bubble phases. Stop propagation and prevent default behavior are independent. Widgets expose semantic events such as `clicked`, `check_changed`, `value_changed`, `editing_finished`, `text_changed`, `submitted`, `selection_changed`, `item_activated`, `close_requested` and `closed`. Semantic activation is independent of input device. Typed signals and managed connections are supported without mandatory macros. Ordering is deterministic; disconnection is safe; widget-owned subscriptions are cleaned up. Reentrant dispatch must have defined behavior; no mandatory global bus.

Distinguish native activation, keyboard focus, hover, pointer capture, gamepad navigation focus, focus scopes and modal restrictions. Support tab/reverse traversal, directional navigation, restoration and programmatic focus. Directional navigation works with anchored/absolute layouts. Pointer capture persists outside bounds and releases when a widget is destroyed, detached, disabled or otherwise ineligible.

Reusable actions have identifiers such as `document.save`, enabled/visible/checked state and invocation from menus, toolbar buttons, shortcuts, controllers or code. Associated controls stay synchronized. Shortcut scopes include application, window, focus scope and widget. Hosts receive input consumption information so gameplay and UI can coexist; passive HUDs must not indiscriminately consume input.

## 8. Standard widget inventory

The inventory is a target capability set, not a first-release implementation mandate. Identifiers are descriptive and may be refined with owner approval.

| Family | Identifiers |
|---|---|
| Structural | `view`, `container`, `placeholder`, `spacer`, `frame`, `group_box`, `separator`, `splitter`, `scroll_area`, `tab_view`, `stack_view`, `dock_area`, `dock_panel` |
| Windows/overlays | `window`, `dialog`, `popup`, `tooltip`, `popover`, `resize_grip` |
| Buttons/selection | `button`, `icon_button`, `toggle_button`, `menu_button`, `split_button`, `checkbox`, `radio_button`, `switch`, `combo_box` |
| Text/value | `label`, `text_field`, `text_area`, `rich_text`, `spin_box`, `slider`, `range_slider`, `dial`, `color_picker`, `date_picker`, `time_picker`, `shortcut_editor` |
| Data | `list`, `column_list`, `image_list`, `tree_view`, `table_view`, `property_grid` |
| Navigation | `menu_bar`, `menu`, `tool_bar`, `status_bar`, `breadcrumb`, `navigation_bar` |
| Visual | `image`, `icon`, `progress_bar`, `scrollbar`, `canvas`, `spinner`, `meter` |

This table contains 59 identifiers including the later resize grip; the earlier conversational count of 61 was incorrect. Dialogs accept arbitrary widget content. Convenience utilities include message/confirmation, text/numeric input, file/directory, color/font and progress/cancellation dialogs. Native or Haxial-rendered variants may be selected where available.

### 8.1 Legacy mapping

| Legacy | Modern counterpart |
|---|---|
| VUU! / WIND / KNTR | view / window / container |
| TXTS | Text controls; exact behavior mapping to be verified |
| LSTS / CLST / IMGS | list / column_list / image_list |
| BUTN / IKBT / BPMN | button / icon_button / menu_button |
| LABL / KLBL | label / unresolved KLBL distinction |
| BOX! / SEPR | frame / separator |
| KOLR / PRGS / SLDR | color_picker / progress_bar / slider |
| TIKB / HOLD | checkbox / placeholder |
| MBAR / IKON | menu_bar / icon |

Legacy scrollbars become first-class modern controls. Legacy serialized resource tags are not modern widget types. The mapping is conceptual, not a promise of binary or pixel parity. KLBL and exact text-family behavior remain evidence-closure tasks.

### 8.2 Data models and delegates

Separate application data, views and delegates. Multiple views may share one model without duplicating underlying data. Support sorting, filtering, selection, editing and custom item rendering as applicable. Virtualize large collections; a million rows must not require a million widget instances. Delegates supply measurement, rendering, interaction and editing. Virtual accessibility nodes must be possible. Stable item identity and model notification APIs remain to be designed.

### 8.3 Checkbox

Support unchecked, checked and indeterminate values, independently styled with interaction states. Binary and tri-state interaction modes are distinct from value representation. Programmatic indeterminate state is supported even when users cannot cycle into it. Exact cycling order is deferred.

### 8.4 Scrollbar

Horizontal and vertical controls support independent visibility and placement policies, proportional thumb behavior, pointer capture and keyboard interaction. Arrow arrangements include single arrows at opposite ends, paired decrement/increment arrows at both ends (classic Haxial), paired arrows at either end and no arrows. Each arrow has its own direction, hit region, state and style; holding supports configurable repetition. Theme defaults may be overridden by application/user preferences.

| Visibility | Behavior |
|---|---|
| Always | Visible even without overflow |
| AsNeeded | Visible when content overflows |
| OnHover | Visible on hover over scrollable region |
| OnInteraction | Visible during scrolling, dragging or hover, then hides |
| Never | Hidden while scrolling remains functional |

| Placement | Behavior |
|---|---|
| Reserved | Permanently reserves space |
| Dynamic | Reserves space when logically required |
| Overlay | Never consumes content layout space |

Defaults: AsNeeded, Dynamic, system preference following disabled, arrows theme-defined, fade animation disabled. Except Never, keep visible during drag, keyboard focus or active manipulation. User preferences cover each axis, placement, arrows, thickness, fade duration/hide delay and optional system preference following. Transient visibility must not itself cause layout shifts. Exact overflow negotiation between axes and transient-mode eligibility require detailed algorithms.

## 9. Appearance and rendering

Separate widget behavior, semantic appearance, rendering commands and backend execution. Theme changes must not reset widget state or replace implementations. HAP v3 named resources, typed styles, semantic parts, metrics and independent state selectors govern presentation. Support bitmap, nine-slice, procedural and hybrid rendering equally; procedural geometry is recomputed for bounds rather than stretching a fixed raster.

Distinguish layout, content, visual and hit bounds. Shadows do not intercept input by default; hit regions may exceed painted geometry. Custom hit testing may be nonrectangular. Appearance metrics may influence measurement and interaction geometry.

| Widget | Example semantic parts |
|---|---|
| Button | background, border, label, icon, focus |
| Checkbox | indicator, checkmark, label |
| Slider | track, fill, thumb, ticks |
| Dial | body, indicator, arc, ticks, label |
| Text field | background, text, selection, caret, placeholder |
| Window | frame, title bar, title, controls, resize regions |
| Dock panel | header, content, controls, docking indicator |
| Table | header, row, cell, selection, grid lines |

Resolve part states independently (e.g. active window with hovered close control). State selectors use HAP's required/excluded states, specificity and explicit priority rules; reject ambiguous conflicts according to HAP semantics. Registered custom widgets supply typed schemas and defaults so existing themes remain usable.

Increasing override precedence: built-in defaults; registered widget defaults; inherited HAP; selected HAP; application overrides; window/subtree overrides; individual widget overrides; user runtime preferences. Scope and resource applicability must be defined; do not flatten all resources into arbitrary property bags. Immutable appearance snapshots activate atomically after validation; failed activation retains prior appearance. Backend caches belong to backends. Invalidate measurement, arrangement, paint, visual bounds or cursor as appropriate. System cursors/fonts and user scaling preferences remain supported.

Portable rendering supports rectangles, rounded rectangles, lines/polylines, circles/ellipses, arcs, paths, gradients, images, text, clipping, transforms and opacity. Optional specialized backend extensions must not be required for ordinary custom controls. Exact command representation and capability/fallback contracts are deferred.

Optional time-based transitions support hover fades, progress changes, expansion, popups, docking previews, indeterminate indicators and smooth scrolling. Theme durations/easing and global disabling/reduced motion are supported. Instantaneous classic appearance remains valid. Exact easing schema and scheduling are deferred; coordinate any format additions with HAP specification. Animation layering — `haxial-core::animation` algebra, `haxial-ui::animation` playback (single engine), `haxial-ui::edit` timeline controls, feature-gated and enabled by default in `haxial-ui` — is consolidated in `authoring-architecture-v1.md` §9 (S3.1E, D24).

## 10. Extension architecture

Custom widgets can define typed properties, persistent state, measurement, layout, paint, hit testing, input, semantic events, appearance schema, accessibility, serialization and editor metadata. Support composite, custom-painted and hybrid widgets. Built-ins and third parties use the same contracts. Layout managers and item delegates are extensible too.

Registry entries expose construction and supported schemas/capabilities. Registered names are namespaced when appropriate. Default appearance resources are supplied by the extension. Specialized collections (audio, game, chart, editor, media) may be separate crates; names and workspace membership are not authorized by this document. A basic dial is standard; specialized audio waveform/spectrum controls are extensions.

Compile-time Rust crate registration is supported. Future dynamically loaded plugins use a versioned C ABI rather than unstable Rust trait-object ABI. ABI version negotiation, allocation ownership, callback lifetime, unloading and failure isolation require separate design before implementation. Do not treat arbitrary native plugins as sandboxed. Authoring-side extension points (custom property editors, canvas tools, validators, interpolators/easings, preview providers; in-process Rust registration initially; binary ABI deferred) are consolidated in `authoring-architecture-v1.md` §13 (S3.1E, D29).

## 11. Editor and persistence contracts

The UI designer discovers registered types, display names, categories, palette icons, descriptions, typed editable properties/ranges/defaults, sizing, events/actions and design-time previews. Custom property editors are supported. Unknown/uninstalled widget types must retain identifiers, properties and layout information on load/save, with a missing-widget placeholder rather than silent deletion.

Serialized UI documents and user layout profiles are distinct from HAP appearance resources. Persistent identity is name-based, not arena-handle-based. Workspace presets, user HUD layouts and default restoration must survive application restarts. The modern UI document encoding, versioning, property schema evolution and unknown-data roundtrip rules require a separate specification. This document does not assign a new file extension or HCF resource tag.

AppearanceEdit consumes semantic schemas for editing and previews, supports multiple windows/dockable panels and uses shared runtime widgets. The shared authoring architecture for all three editors (capability-based adapters, transactional history, identity/selection, properties, clipboard, bitmaps, animation, preview, validation/saving/recovery, workspaces, extension points, tools) is consolidated in `authoring-architecture-v1.md` (S3.1E); per-editor detailed design follows that document, and the public HUI document API design is the next separate task.

## 12. Accessibility and internationalization

Expose semantic role, name, description, value, state, actions and relationships for interactive controls, including custom widgets. Accessibility tree need not equal widget tree; exclude decorative internals and expose virtualized items. Support keyboard navigation, focus indicators, adjustable hit regions, keyboard alternatives to drag/resize/dock, reduced motion, high contrast, independent font/UI scaling and remappable actions. Platform integration targets Windows UI Automation, macOS NSAccessibility, Linux AT-SPI, host-provided game accessibility and inspectable headless semantics. Actual platform support requires runtime validation.

Use Unicode throughout. Support LTR/RTL, bidirectional text, complex-script shaping, grapheme-aware cursor/selection, IME, fallback fonts, localized numbers/dates/times and locale-aware sorting where applicable. Runtime language changes preserve UI identity and state. Logical start/end coexist with physical left/right; automatic mirroring is configurable for controls with physical direction semantics.

Font loading/glyphs/metrics/fallback belong to font infrastructure; shaping, segmentation, bidi and line breaking belong to text processing; editing, selection, caret and navigation belong to UI; native IME and rendering belong to backends. Do not reinvent complex Unicode algorithms unnecessarily. Candidate libraries require separate evaluation and approval; none are authorized here.

## 13. Verification requirements

The following acceptance scenarios translate the architectural requirements into testable outcomes; exact test harnesses and milestone allocation remain open.

| Area | Required demonstration |
|---|---|
| Identity | Stale handles rejected; duplicate types rejected; reparenting preserves identity |
| Ownership | Cycle rejected; recursive destruction; detach/reattach; safe mutation during dispatch |
| Windows | Multiple native and embedded windows; independent closure; all eight resize directions |
| Docking | Split/tab/float/auto-hide; cross-window reparent; persistent layout restoration |
| Layout | All manager families; wrapped text; visibility states; incremental invalidation |
| HUD editing | Unlock/move/resize/relock; permissions; undo; profile restore independent of theme |
| Preview | Multiple contexts per process; base preview independent of authoring features (visual tooling under `haxial-ui/edit`); isolated thread-affine preview contexts; shared immutable resources; incremental updates; design/interaction modes; offscreen rendering |
| Input | Capture/target/bubble; cancellation; pointer capture; keyboard/gamepad; host consumption |
| Widgets | Tri-state checkbox; classic paired arrows; all visibility/placement policies |
| Data | Large virtualized model; shared views; custom delegates |
| Extensions | External dial or equivalent built solely with public contracts; editor discovery |
| Appearance | Bitmap/procedural/hybrid; independent part states; atomic theme change preserves state |
| Persistence | Unknown custom widget survives designer roundtrip |
| Accessibility | Semantic tree, keyboard alternatives, virtual items and platform integration tests |
| Text | Mixed-direction text, grapheme editing, shaping, IME and runtime localization |

Headless tests do not establish native backend correctness. Cross-compilation does not substitute for runtime tests. Win32, wgpu and Bevy integration require representative host validation. Legacy visual parity requires separate corpus and screenshot evidence.

## 14. Deferred decisions and implementation gates

Before freezing public APIs, prototype arena access, heterogeneous storage, typed properties/signals, reentrancy, thread ownership, cross-surface reparenting, layout constraints, text processing and renderer capabilities. Resolve persistent name scopes, exact widget behavior and legacy KLBL/TXTS mapping. The serialized UI documents are specified by HUI v1 (encoding draft); the plugin ABI remains to be specified separately. Reconcile HAP transition/override requirements with the committed format specification before adding binary fields. The editor architecture is consolidated in `authoring-architecture-v1.md` (S3.1E); the public HUI document API design and the S3 milestone revision remain open before assigning implementation work.

No dependency selection, implementation milestone order, ABI, binary encoding, repository mutation or license change is authorized by this specification alone. Any material deviation from approved requirements must be reported and submitted for owner approval rather than silently substituted.
