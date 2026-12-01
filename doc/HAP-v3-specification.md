# Haxial Appearance Format — Version 3

**Status:** Draft for owner review · S3.1D (reconciled with the S3.1E authoring consolidation, 2026-11-30: bitmap terminology note §5, authoring architecture pointers §16–§17)  
**Container:** Haxial Container Format (HCF) v1  
**Extension:** `.hap` · **Magic:** `%HAP`  
**Implementation:** `haxial-ui`, using `haxial-resource` and `haxial-font`

## 1. Scope and decision status

HAP v3 supports traditional indexed bitmap skins, nine-slice artwork, procedural decorations and arbitrary combinations of these. All are first-class authoring workflows. Appearance determines presentation; widgets determine behavior. Desktop and game interfaces use the same resources, including future `haxial-bevy` integration with Bevy-owned rendering and input infrastructure.

Approved architecture includes named typed resources without a mandatory `haxial.` prefix; single-parent inheritance; effective-appearance references; native image data and resolution variants; brushes, gradients, decorations and nine-slices; typed widget schemas and state selectors; typed metrics; cursors and font references; embedded FNT; atomic activation; immutable runtime snapshots; runtime preference overrides; and independent geometry resizing and resolution scaling.

The exact wire encoding, enum values, identifier constraints, numerical rules, precedence details and validation policies below are **new proposals for review**. No dependency, license, implementation or repository change is authorized. This draft uses the supplied HCF v1 and FNT v3 documents; the latest repository revisions have not been independently verified.

## 2. Container and common encoding

Use HCF v1: `%HAP` at offset 0, `HCF\0` at offset 4, container version 1, resource version 3. HCF owns the 64-byte header, 48-byte directory, 8-byte section alignment, checksums, compression and unknown-section handling. Legacy HAP v1/v2 remains in `haxial-compat`.

| Section | Version | Required | Purpose |
|---|---:|---|---|
| META | 1 | Yes | Identity and metadata |
| COLR | 1 | No | Colors and aliases |
| IMAG | 1 | No | Images and variants |
| BRSH | 1 | No | Brushes |
| DECO | 1 | No | Decorations |
| STYL | 1 | No | Widget styles |
| METR | 1 | No | Metrics |
| CURS | 1 | No | Cursors |
| FONT | 1 | No | Font requests |
| EMBD | 1 | No | Embedded resources |
| DATA | 1 | Conditional | Native image and embedded byte pool |

META carries the HCF required bit. DATA must exist and carry the required bit when any local record references its bytes. Writers set the required bit on other sections whose contents are necessary to interpret the resource as intended; omission of a section from the schema-required set does not mean its contents are dispensable. Unsupported required sections fail; unknown optional sections follow HCF preservation rules. Omit empty optional tables. A color-only theme needs only META and COLR.

All integers little-endian, signed integers two's complement. No implicit padding. Reserved fields zero. All offsets into DATA refer to decoded bytes, not file offsets. Ranges half-open. MUST/SHOULD/MAY are normative within this proposed draft.

### 2.1 Common primitives

| Symbol | Encoding |
|---|---|
| S | u32 byte count followed by valid UTF-8 bytes; no padding or terminator |
| N | S, nonempty resource identifier, no U+0000 |
| O | S, empty means absent, otherwise N |
| F | i32 signed 26.6 fixed-point logical units |
| U | u32 normalized fraction, 0 through 65536 inclusive (divide by 65536) |
| R | u32 numerator, u32 denominator, both positive, reduced by gcd |
| Insets | four F values, left/top/right/bottom |
| Size | two F values, width/height |
| Point | two F values, x/y |
| RGBA | four u8 bytes R,G,B,A, sRGB color and straight linear alpha |
| Span | u64 offset, u64 length into DATA |

Strings follow FNT v3. Identifiers are case-sensitive exact UTF-8, no normalization. Lowercase dot-separated names recommended, not required. Built-ins use names such as `window.background`, `button`, `cursor.text`; applications may use their own namespaces. Identity is (resource type, identifier), so identical names in distinct sections are legal. No serialized runtime handles.

### 2.2 Record framing

Except META and DATA, every section begins with u32 record count, then records `[u32 body_length][body bytes]`, with no padding. Each body starts with N identifier, followed by the fields listed for that section in order. The first field begins at body offset zero; subsequent offsets equal the sum of preceding encoded field sizes. Every record must consume its body exactly. Tables sorted by identifier UTF-8 byte order, unique within a section. Nested arrays begin with u32 count unless explicitly fixed-size. All lengths and counts checked before allocation. A tagged union is u8 tag followed immediately by its specified payload; unknown tags fail decoding of the section, not silently ignored. Boolean u8 is 0 or 1 only. Optional typed values use u8 presence then value if present. Empty optional references use O instead.

## 3. META — metadata

Exactly seven consecutive S strings, no table header: appearance identity (N), display name (nonempty), author, copyright, license, description, revision label; then O parent identity. Identity is a stable logical name, not a filesystem path. Empty parent means no explicit parent; built-in default still applies. Parent lookup is delegated to the host registry, never arbitrary file access or network retrieval. Asset licensing metadata does not authorize redistribution.

## 4. COLR — colors

Body after N: tagged color expression. Tag 0 = RGBA literal; tag 1 = N color reference. This same expression encoding (Color) is used in other sections. Resolve aliases against effective appearance; reject cycles. No implicit conversion of missing colors to black.

## 5. IMAG — images

Body after N: Size logical dimensions (positive), u32 variant count (positive), then variants in ascending rational scale order, unique scale. Variant fields in order:

| Field | Type |
|---|---|
| Resolution scale | R |
| Width, height | u32 each, positive |
| Pixel format | u8 |
| Palette count | u16 |
| Palette | count × RGBA |
| Pixels | Span |

| Format tag | Format | Bits/pixel |
|---:|---|---:|
| 1 | Mask1 | 1 |
| 2 | Mask2 | 2 |
| 4 | Mask4 | 4 |
| 8 | Mask8 | 8 |
| 17 | Indexed1 | 1 |
| 18 | Indexed2 | 2 |
| 20 | Indexed4 | 4 |
| 24 | Indexed8 | 8 |
| 32 | RGB8 | 24 |
| 33 | RGBA8 | 32 |

These are HAP-local tags, not Rust enum layout or FNT discriminants. Terminology (S3.1E, D23): tag 32 "RGB8" is 24-bit RGB (referred to as RGB24 in the authoring architecture) and tag 33 "RGBA8" is 32-bit RGBA (RGBA32); wire tag names are unchanged. Rows top-down, pixels left-right, packed MSB first, stride ceil(width × bpp / 8), no row padding, unused low bits zero. Span length exactly stride × height. Indexed palette count 1 through 2^bpp; all indices valid. Non-indexed palette count zero. Masks represent linear coverage, zero transparent, maximum opaque. RGB8 opaque sRGB; RGBA8 straight alpha. Mask rendering requires a tint (brush color or explicit widget paint color). PNG import/export is editor functionality, not mandatory runtime decoding.

Physical dimensions equal logical dimensions × scale rounded to nearest integer, ties upward; reject zero results. Variant selection defaults to nearest scale, ties toward higher scale, with exact/at-least/at-most policies available. For at-least/at-most with no qualifying variant, choose nearest endpoint. Filtering is independent: 0 nearest neighbor, 1 linear. Geometry resizing never changes the resource's nominal logical dimensions.

## 6. BRSH — brushes

Body after N: tagged union below. Brush references are N in BRSH. Color expressions use §4. All drawing is clipped to destination unless explicitly defined otherwise by decoration shadows. Empty bounds draw nothing.

| Tag | Kind | Payload in order |
|---:|---|---|
| 0 | Empty | none |
| 1 | Solid | Color |
| 2 | LinearGradient | gradient common, U x0,y0,x1,y1 |
| 3 | RadialGradient | gradient common, U center_x,center_y,radius_x,radius_y |
| 4 | Image | image paint (below) |
| 5 | NineSlice | nine-slice payload (§7) |
| 6 | Layered | array of (N brush, U opacity) |

Gradient common: u8 interpolation (0 linear-light, 1 sRGB), u32 stop count, array of (U position, Color). At least two stops; nondecreasing positions, equal positions allow hard transitions, last stop at exact duplicate position wins. Extend endpoint colors outside range. Linear endpoints distinct; radial radii positive. Coordinates normalized to destination bounds; radial distance is elliptical, centered at specified point. Interpolate premultiplied color and linear alpha in selected color space, convert to target representation for source-over compositing. No repeat gradients in v1. Layered brushes paint first to last with source-over; cycles forbidden.

Image paint: N image, u8 mode (0 fixed, 1 stretch, 2 tile, 3 mirror tile), u8 filter, U anchor_x, U anchor_y, optional Color tint. Fixed mode uses nominal logical size and anchor alignment; stretch fills bounds; tile and mirror tile repeat nominal size with origin anchored at destination top-left (anchor fields zero for stretch/tile/mirror). Clip partial tiles. Tint required for masks, forbidden for non-mask images in v1. Linear filtering interpolates premultiplied color/coverage to avoid transparent-edge halos.

## 7. Nine-slice brushes

Nine-slice payload: N image, u8 filter, optional Color tint, Insets destination border thickness (nonnegative), u32 slice variant count, then records (R scale, u32 left,top,right,bottom source insets). Exactly one source inset record per image variant, sorted by scale. Insets measured in physical source pixels; sums must not exceed source dimensions. Then exactly nine region descriptors in row-major order (top-left through bottom-right).

| Region tag | Mode | Payload |
|---:|---|---|
| 0 | Empty | none |
| 1 | Fixed | none |
| 2 | Stretch | none |
| 3 | Tile | none |
| 4 | MirrorTile | none |
| 5 | Solid | Color |
| 6 | Brush | N brush |

Source rectangles are formed from slice boundaries; destination rectangles from border thickness. Fixed uses source size divided by variant scale, anchored to the corresponding outer edge for corners/edges and centered on unconstrained axes. Clip to region. Stretch fills region; tile/mirror tile repeat source logical size, starting at region top-left. Source-dependent modes with empty source draw nothing. Solid/Brush need no nonempty source. Mask tint rules as image paint. If destination width/height is less than opposing border sum, shrink those borders proportionally on that axis, center becomes zero. Compute shared boundaries once to avoid cracks; raster rounding uses common edges. Corners retain dimensions whenever bounds permit. Content padding and external margins are style/layout properties, not source slices. DPI scaling and geometry resizing remain independent.

## 8. DECO — procedural decorations

Body after N, in order:

- O background brush; empty draws no background.
- Four F corner radii (top-left, top-right, bottom-right, bottom-left), nonnegative.
- Insets border thickness, nonnegative, then four Color border expressions in left/top/right/bottom order.
- U overall opacity; u8 clip-content Boolean.
- u32 shadow count, then shadow records: u8 kind (0 outer, 1 inner), Point offset, F blur radius (nonnegative), F spread (signed), Color.

Decorations evaluate against current bounds, not a pre-rendered fixed-size bitmap. Borders are inside bounds; shrink opposing thicknesses proportionally if undersized. Normalize corner radii by the minimum of 1 and the ratios of each side length to its adjacent radius sum (ignore zero sums). Inner radii derive from outer radii minus adjacent border thickness, clamped at zero. At corners, adjacent border colors meet along the line joining outer and inner corner vertices. Paint outer shadows in listed order, background clipped to outer shape, inner shadows in listed order, borders, then widget content. Overall opacity applies to the decoration group, not widget content. Clip-content controls descendant clipping to inner shape. Shadows do not affect layout size but do affect visual bounds. Proposed blur reference: Gaussian sigma = blur radius / 2, truncated at 3 sigma, zero radius means hard edge; spread expands outer mask or contracts inner opening before blur. Backends may approximate subject to agreed conformance tolerances; exact raster tolerances remain a renderer milestone decision.

## 9. METR — typed metrics

Body after N: tagged value.

| Tag | Type | Payload |
|---:|---|---|
| 0 | Length | F |
| 1 | Size | Size |
| 2 | Insets | Insets |
| 3 | Duration | u64 microseconds |
| 4 | Ratio | R |
| 5 | Scalar | F (dimensionless) |

Consumer schema validates range and units. Signed lengths allow offsets; size and padding consumers reject negative values. No implicit conversion between types. Example identifiers: `scrollbar.width`, `window.titlebar.height`, `layout.spacing.small`.

## 10. STYL — widget styles

Body after N: N widget schema identifier, u32 schema version (positive), u32 rule count, rules. Schema defines supported semantic parts, property names, types, required defaults, state dimensions and invalidation categories. No executable code, CSS or arbitrary shader in HAP. Built-in schemas and third-party schemas are registered by runtime/editor; their full inventories are separate widget architecture work.

Rule encoding: N part identifier (use `self` for root), u64 required Boolean states, u64 excluded Boolean states, u8 check selector, i32 priority, u32 property count, then properties. Required/excluded masks disjoint. Check selector 0 any, 1 unchecked, 2 checked, 3 indeterminate. Boolean bits 0 hovered, 1 pressed, 2 focused, 3 disabled, 4 selected, 5 active, 6 expanded, 7 read-only, 8 invalid; bits 9–31 reserved; 32–63 schema-defined extensions. Unknown bits rejected for known schema. Rules may target any valid combination; widget behavior determines actual reachable states.

Property encoding: N property name then tagged value:

| Tag | Payload |
|---:|---|
| 0 | Explicit clear (no payload; only where schema permits) |
| 1 | Color |
| 2 | N image |
| 3 | N brush |
| 4 | N decoration |
| 5 | N metric |
| 6 | N cursor |
| 7 | N font |
| 8 | F length |
| 9 | Size |
| 10 | Insets |
| 11 | u8 Boolean |
| 12 | U opacity |
| 13 | u32 schema-defined enum |
| 14 | S text |

Properties unique and sorted by name. Rules sorted by part, required mask, excluded mask, check selector, priority (numeric ascending). Duplicate rule keys forbidden. A base rule has zero masks and check selector any. For each property, match selectors, then choose greatest specificity (popcount required + excluded + one for explicit check state), then greatest priority, then highest inheritance layer. Identical selectors across layers merge per property. Equal-rank overlapping rules assigning different values to the same property in the same layer are invalid; overlap exists if required/excluded masks do not contradict and check selectors intersect. Clear suppresses inherited value only where schema permits. Higher-layer base rules do not automatically defeat more specific inherited rules; use matching selectors or runtime override policy when needed. This precedence choice is proposed explicitly for review.

Unknown custom schema: retain records for editing; activation may ignore styles for unregistered widgets, but must reject if a required active widget depends on that schema. Known schema with unsupported version fails for active widgets. Semantic validation checks effective styles against registered schemas. Invalidation categories include paint, measurement/layout, cursor and visual bounds; state-dependent metric changes must trigger appropriate invalidation.

## 11. CURS — cursor resources

Body after N: O image, Point hotspot in logical units, u8 system semantic. System semantic tags: 0 unspecified, 1 default, 2 text, 3 pointer, 4 wait, 5 move, 6 resize horizontal, 7 resize vertical, 8 resize NWSE, 9 resize NESW, 10 forbidden, 11 crosshair. At least image or semantic required. Image variants inherited from IMAG; require RGBA8 for native cursor images in v1. Hotspot nonnegative and within logical image bounds, rounded to nearest physical pixel with ties upward and clamped within variant. No image means hotspot zero. Native and software rendering use same resource. Legacy AND/XOR inversion cannot always be represented by RGBA; importer reports approximation rather than claiming exact conversion. Animation deferred.

Runtime separates cursor source (themed preferred or system forced) from presentation (native preferred or software). This refines the earlier three-policy proposal so software rendering can coexist with source selection; system-native cursor imagery need not be available for software rendering. Global and per-semantic overrides supported. System forced ignores themed image and uses native semantic cursor; unsupported semantic falls back to native default. Software policy requires available image or host-provided equivalent, otherwise explicit fallback to native or error per host policy.

## 12. FONT — font references

Body after N: u32 candidate count (positive), candidates in preference order. Candidate: u8 source (0 built-in, 1 embedded, 2 host packaged, 3 system), S source identity, S family (nonempty), u16 weight (1–1000), u16 width percentage (positive), u8 slant (0 normal, 1 italic, 2 oblique). Embedded identity is N in EMBD; packaged identity is a host registry key, never a path. System identity empty. Then F logical size (positive), u8 strike policy (0 exact, 1 nearest, 2 at least, 3 at most), u8 scaling policy (0 none, 1 nearest, 2 linear). Ordered candidates form fallback chain; haxial-font owns selection, glyph fallback and text processing. No implicit scalable-font implementation requirement. Embedded FNT uses its own HCF validation. Font availability is host-dependent; required active styles must resolve a usable font or explicit host fallback.

## 13. EMBD and DATA

EMBD body after N: four literal ASCII magic bytes, Span. v1 supports `%FNT` with complete FNT v3 container bytes. Verify embedded magic and versions; unknown embedded types may be preserved but not consumed by a required reference. No recursive HAP embedding in v1. Embedded assets remain subject to licensing.

DATA is raw byte pool, no header. Every nonempty span must lie within decoded DATA. Exact span sharing allowed, partial overlaps forbidden. Canonical writer visits IMAG in identifier/variant order then EMBD in identifier order, appends each distinct payload once, reuses exact identical bytes, no padding or unreferenced bytes. Empty spans are not valid for positive image dimensions or embedded resources. Compression is HCF section-level; no extra per-image codec. Unknown optional sections may refer to DATA; preservation rules below take precedence over canonical rebuilding when such references cannot be proven safe.

## 14. Inheritance and runtime overrides

Resolve built-in default, explicit parent chain from oldest to youngest, selected appearance, application overrides, then runtime preferences. One explicit parent per appearance; reject identity cycles, missing explicit parent and duplicate conflicting registry identities. Ordinary resources replaced atomically by type/name; styles merge as §10. References resolve against effective resources, so inherited brushes see child color overrides. Detect cycles in effective color/brush graphs and any future reference graph requiring acyclicity. Missing optional references are only those explicitly encoded absent; nonempty dangling references fail for consumed resources. Empty brush and explicit style clear suppress inherited visuals.

Runtime preferences are not serialized into HAP: system cursor globally or individually, system font override, font scale, UI scale, disable shadows, disable transparency. Apply after style resolution; host controls availability and precedence within preference settings (individual cursor override wins global). Positive finite scale values required. Font scale changes font sizes and triggers remeasurement; UI scale changes logical-to-physical transform, independent of monitor DPI. System fonts use host typography requests while preserving semantic roles. Disable shadows removes shadow paint and bounds. Proposed disable-transparency semantics: composite translucent decoration backgrounds over an opaque host-selected backdrop and suppress decorative group opacity; do not turn glyph coverage, image masks or cursor transparency into opaque rectangles. Host must define backdrop and disclose unsupported accessibility overrides. Preferences do not rewrite source appearance.

## 15. Validation, activation and caching

Stages: HCF structure and integrity; HAP record decode; parent resolution; effective resource/reference/schema validation; immutable snapshot preparation; atomic activation. A failure leaves current appearance untouched. Use checked arithmetic for offsets, lengths, dimensions, stride, fixed-point scaling and counts; configurable limits for decoded bytes, record counts, image pixels, embedded fonts, graph depth, gradient stops, layers and shadows. Reject malformed UTF-8, reserved values, duplicate identifiers, invalid enum values, out-of-range normalized values, invalid spans and cycles. Never perform implicit filesystem/network access from identifiers. Resource resolution and backend preparation failures must be reported with section/name/field context. Backend caches keyed by snapshot identity, resource and relevant scale; platform handles and GPU resources never serialized. Activation must coordinate layout, paint, cursor and visual-bounds invalidation. Old snapshots remain valid while referenced. Diagnostic identifiers follow the approved `HAP` namespace convention (`authoring-architecture-v1.md` §11.1, S3.1E D33).

## 16. Deterministic serialization and editor round trips

Canonical ordering follows HCF and the table rules above. Preserve exact identifier bytes, zero reserved fields, canonical reduced ratios and packed padding. No implicit normalization. Determinism assumes same semantic input, compression configuration and codec version. Preserve unknown optional sections and metadata per HCF. Because unknown sections may reference known records or DATA offsets, an editor must not silently relocate/delete potentially referenced data: retain original DATA prefix and offsets when feasible, append new payloads, and preserve unknown bytes; otherwise refuse the unsafe save or require explicit user authorization to discard unsupported content. Such preservation saves may be noncanonical at resource level and must be reported as such; readers accept unreferenced DATA bytes but still reject partial overlap among known spans. No claim of semantic preservation for unknown references to edited known records; warn before potentially incompatible edits. Mutable editor models publish validated immutable preview snapshots (authoring architecture: transactional editing with flexible history representations and validated immutable snapshot inputs to isolated preview contexts — S3.1E, `authoring-architecture-v1.md` §4, §10).

AppearanceEdit should offer bitmap/palette/mask editing, draggable nine-slice boundaries and region modes, gradient stop editing, procedural borders/radii/shadows, layered brushes, live widget states, resizing and DPI previews, custom widget schema integration and legacy import. Bitmaps preserve the authoritative native representations of §5 (Indexed 1/2/4/8, masks 1/2/4/8, RGB24, RGBA32 — no RGBA8 normalization; explicit conversion and explicit lossy operations), with the shared authoring infrastructure, preview contexts, validation/save policy, and saving/recovery consolidated in `authoring-architecture-v1.md` (S3.1E, D23–D27). No mandatory flattening of procedural artwork. Native HAP v3 output supports traditional, procedural and hybrid themes equally.

## 17. Legacy migration and implementation boundaries

`haxial-compat` reads legacy HAP and exposes evidence-backed resources; conversion maps legacy numeric slots and color roles to semantic names through an explicit mapping table. The approved one-way conversion tool is `haxial-migrate` (S3.1E, D18/D30: batch conversion, structured reports, headless). Preserve indexed colors and transparency, translate supported slice/gradient modes, map metrics and cursor semantics, and report unknown slots, unsupported modes and lossy AND/XOR conversion. Do not fabricate meanings for unresolved legacy fields. Original legacy files remain unchanged. Exact visual parity requires renderer testing against authorized corpus assets, not just successful conversion. Built-in defaults must be complete for registered built-in widgets; asset redistribution rights remain unresolved separately.

`haxial-resource` owns HCF and common string encoding; `haxial-font` owns font sources and selection; `haxial-ui` owns appearance semantics, schemas and invalidation; backends own drawing and caches. `haxial-bevy` reuses Bevy infrastructure. No mandatory GPU, native widget controls, CSS engine, embedded scripting or new dependencies are implied.

## 18. Conformance and open review items

Required tests: minimal color-only theme; complete image-based theme; procedural and hybrid frames; all pixel formats and odd packed widths; alpha/tint correctness; fractional DPI variants; nine-slice undersized and zero bounds; gradient duplicate stops and transparent endpoints; layered cycles; decoration resizing and shadow bounds; selector conflicts and cross-layer precedence; custom schemas; cursor overrides and hotspot scaling; embedded FNT and fallback; inheritance cycles and effective aliases; preference invalidation; malformed counts/spans/UTF-8; unknown optional preservation; deterministic round trip; atomic activation failure. Compare software and GPU outputs using agreed tolerances, including actual Windows runtime tests when available. Do not claim unexecuted tests passed.

Review specifically: record framing and tags; normalized gradient geometry and interpolation; proportional undersized borders; shadow reference and renderer tolerance; selector precedence across inheritance; separate cursor source/presentation policies; transparency override semantics; unknown-section editing safeguards; DATA conditional requirement. Exact built-in widget schemas, resource names beyond examples, backend raster tolerances, resource limit defaults and dependency choices remain future work. This document is a design draft, not an implementation report.
