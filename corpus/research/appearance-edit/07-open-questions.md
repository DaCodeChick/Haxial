# 07 — Open Questions and Blockers (AppearanceEdit.exe)

Sessions R0-A and R0-A.1, 2026-11-17.
R0-A.1 status: items resolved by the corpus + HAP-format work are struck through;
new questions from R0-A.1 are in §4.
**Session S1 (2026-11-18): state machine, skin install/dispatch, C-blob layout,
nine-slice runtime algorithm, painters — see §5 and docs 13–15.**

## High priority (format-critical)

1. ~~On-disk `.hap` layout is unconfirmed.~~ **RESOLVED** — 111-file corpus +
   2 built-in blobs; full spec in `04-hap-format.md`; inspector validates
   111/111 clean (`tools/research/hap_inspect.py`).
2. ~~Save-buffer builder not located.~~ **RESOLVED** — `hapSaveEntry`
   (`0x4033A0`) → `hapSerialize` (`0x402570`, v2 buffer: header + Block A +
   C/D/E/F/G) → file write; `hapLoadEntry` (`0x4036B0`) → `hapParse`
   (`0x402900`) for the load path. Field emission order documented in
   `04-hap-format.md` §4–§10.
3. **State-record field semantics** (the four u16 pairs after state+type in the
   built-in widget table) — still need the renderer consumer. (Note: R0-A.1
   showed the widget-descriptor region `0x4649xx`–`0x465xxx` is also the
   referent set of the v1 E volume map — possibly the same record type.)
4. **DDE usage** — still unresolved (search `DdeNameService`/
   `DdeCreateStringHandleW` callers).

## Medium priority

5. Byte-swapped fields in the built-in registry (`0x45F844` count, rec+0x0C,
   rec+0x10): still open. **New data point:** the on-disk HAP format uses BE
   for structural fields and LE for pixel/color data — the registry's in-memory
   byte-swaps may mirror the same convention (PROBABLE, unconfirmed).
6. ~~Menu/window instance names → `constructApp` init mapping: still open.~~
   **RESOLVED (S2 C3 + B2-remainder)** — instance names resolve through the
   window instance tables (1:1 with %VUU named instances, doc 17 §15); BPMN
   menus: payload word0 carries the %MNU record name directly (or 0 = empty
   runtime menu filled by app builders such as docMenuBuild). Doc 17 §8.6.
7. ~~`0x5657494E`/"VWIN" / `0x4D454E55`/"MENU" lookup context quirk: still
   open.~~ **RESOLVED (S2 B2-remainder)** — `builtinRecCmp` (0x4457C0)
   compares `bswap32(rec+0)`/`bswap32(rec+4)` (id and name, u32BE) against
   the code-constant arguments; `lookupBuiltInRec` returns size (u32BE
   @+0x0C) and absolute payload = offset (u32BE @+0x10) + 0x45F830.
   The "quirk" is the standard three-representation FourCC convention
   (doc 17 §4).
8. Bitmap/color model (DIB16/24/32, `SetDIBitsToDevice` caller): **partially
   resolved** — the file-side bitmap formats are fully specified (C/E bitmaps,
   %IKN 1/2/4/8/24bpp, %MSI 2/8/32bpp); the GDI drawing path is not.
9. 11 subsystem init functions in `constructApp`: still open.
10. ~~Main window WndProc (candidate `FUN_004038C0`): still open.~~
    **RESOLVED (S2 B2, doc 18)** — Haxial window WndProc = 0x40EB50, top-level
    WndProc = 0x40B590 (0x4038C0 was a wrong candidate).
11. ~~Formatters `FUN_00439CC0`/`FUN_00439D00`/`FUN_0043A610`: still open.~~ **RESOLVED (S1)** — 0x43A610 = `fmtByteCount` (K/M/G/T/P/E sizes); 0x439CC0 = `fmtSignedInt` (R0-A.3).
12. `FUN_00414BF0` terminal error handler / `FUN_00434420` record init: still
    open (note: `hapParse` error codes 0x10008/0x10009/0x1000A = bad
    version / bad magic / size-mismatch — now documented).
13. String class table @ `0x467D10` ("forbidden byte" rules): still open.
14. ~~Hash/map structure using `0x466984`/`0x466988` and `0x4683D4`
    (`FUN_00445530`).~~ **PARTIALLY RESOLVED** — `0x4683D4` is the embedded
    HAP v2 default blob B (`gBuiltinHapEvilChiaroscuroB`, 5 xrefs incl.
    `0x4455E3`); the "hash map" interpretation is likely wrong or refers only
    to `0x466984`/`0x466988`. Re-examine `FUN_00445530` as a blob consumer.

## Blocked / needs user input

- ~~No `.hap` samples~~ — **111 samples received** (`refs/appearances/`), all
  v1; 11 `.fnt` fonts (`refs/fonts/`); inventory in `08-corpus-inventory.md`.
- **No v2 `.hap` corpus sample** — the only v2 material is the two built-in
  blobs extracted from the exe. A v2 file saved by AppearanceEdit 1.400 would
  confirm the write path end-to-end.
- **No Haxial runtime/client executable** — the v1 E row-map question (§4.1
  below) needs it.
- Running the original exe is not part of this session (research-only).

## 4. New questions from R0-A.1

1. **v1 E row→widget map in other builds/runtime.** The 1.400 built-in map
   (rows 0/99–106) matches no corpus data (rows 1–95). Do older editors or the
   runtime use a dynamic map? (Blocks faithful v1 icon rendering.)
2. **%MSI Wmin/Hmin** (`+0x0C`/`+0x0D`) — strict-lower-bound constraint only;
   rendering role unknown (scalable glyph slot?).
3. **Option-list content** (header nibbles → doc+0x78+0x38 item list) — which
   editor setting is persisted (value 0x11 default)?
4. **v1 writer missing** — this build only writes v2 E (`[count][table]`);
   how were v1 192-row files produced (older build)?
5. **Embedded blob A** (`0x466DD4`, no xrefs) — purpose (build-time source?
   DDE payload? unused duplicate?).
6. **F/G section consumers** — how the runtime renders ink (%IKN) records and
   %MSI glyphs (volume widget?); the editor-side objects (doc+0x38, doc+0x3C)
   are not yet mapped to widgets.
7. **C preamble** (64 zero bytes) — reserved?
8. **doc+0x1B8** (header 0x08) — always 0 in all 123 files; semantics unknown.
9. **~~Timestamp semantics~~** — RESOLVED: last-save (A+8/A+12) is rewritten on
   every save (`hapSaveEntry` overwrites doc+0x1B0/0x1B4 with the current
   FILETIME and refreshes label doc+0x74); previous-save (A+0/A+4) persists
   from the file. See `04-hap-format.md` §5.

## Suggested next sessions (in priority order) — *superseded*

Pre-R0-A.2 list; item 2 (renderer pass / SetDIBitsToDevice caller) and the
color-model half of the renderer work were resolved in R0-A.2. Replaced by
the post-R0-A.2 next-stage plan at the end of this file (§6).

## 5. R0-A.2 status (2026-11-18)

### Resolved this session
- **Color byte order** (was: "0x00BBGGRR" label): on-disk bytes are
  `[00][RR][GG][BB]` (BE u32 0x00RRGGBB); GDI DIB pixel = bswap32 of the
  native load = 0x00BBGGRR. Confirmed by raw corpus bytes + OpenKDX
  cross-check. `04-hap-format.md` §7.3 corrected.
- **Nine-patch (9-slice) model**: C-blob extended header (flags&0x10) =
  [u32 colour][capL,capT,capR,capB][insetL,insetT,insetR,insetB]; verified on
  18/18 built-in v2 blobs (cap arithmetic, [L,T,R,B] order); v2-only feature
  (0/4101 v1 corpus blobs). Editor UI fields match exactly. §6 + 11 §2.
- **Rendering architecture**: only GDI import = SetDIBitsToDevice; composited
  32bpp top-down DIB blits, no scaling/alpha/GDI text. Render functions named
  (`winBlitDib`/`dcBlitDib`/`widgetBlit`/`labelPaint`). 11 §1.
- **Flag semantics**: 0x7C..0x81 are encoding selectors, always
  `01 01 01 01 00 00` in v1 corpus; presence = non-zero section length
  (80/111 E_size=0, 73/111 C_size=0). `04` §4 corrected.
- **Section directory framing**: 6 slots @ 0x2C..0x58 confirmed; OpenKDX's
  13-slot @ 0x0C framing disproven by built-in v2 `01 01` scale nibbles.
  cross-reference/00 §1.
- **Block A r3 display role**: "Creator" (info-tab screenshot).
- `FUN_00434420` (item 12) = `memZero` (renamed this session).

### New / carried questions
- **DIB builder (skin→32bpp expansion)**: palette + transparent-index +
  9-slice expansion functions in the 0x425xxx–0x42E3xx neighborhood
  (`FUN_00425C30` fill?, `FUN_00426610` text raster?, `FUN_0042A170`
  flagged text, `FUN_0042E370`/`FUN_0042DC90`/`FUN_004459E0` clip helpers) —
  UI-layer milestone.
- **Remaining 4 widget painters** (0x410960, 0x43BC00, 0x4514C0, 0x446770) —
  button/tick/scroll/list geometry math; adaptive scrollbar rules.
- **D 54-role table**: which role index each widget consumes (color grid
  screenshot `colors.png` = visual reference).
- **C-blob ext header**: semantics of the u32 colour (white/black in
  samples — backing/"transition underneath"?), and the inset group (one
  odd sample pair (5,0,5,0)/(0,5,0,5)).
- **`labelPaint` helper IDs**: `FUN_0040CE90` (line split), `FUN_004093E0`
  (resource select: type 7, modes 0/1/2/6), `.fnt` font rasterizer location.
- Carried: DDE (item 4), subsystem inits (9), WndProc (10), formatters (11),
  string class table (13), state-record fields (3), registry byte-swaps (5).

## 5. Session S1 resolutions (2026-11-18)

- **Widget state model — RESOLVED**: `widgetStateSet` (0x4093E0): u16 state
  @+0x0D, bits 0x01/0x02/0x20 (active/hilited/disabled), constraint rules,
  virtual notification via (widget+4) vtable+0x5C. Hilite writer:
  `buttonHoverSet` (0x43BDD0). Doc 13 §3.
- **Appearance install/dispatch — RESOLVED**: `skinInstall` (0x428C70)
  populates the fixed global section-pointer block (0x466950–0x4669B1) from
  the v2 HAP directory; v2-only; entry `appearanceLoadInstall`/`appearanceResetDefault`.
  D-role lookup `styleColorGet` (54 roles + built-in fallback); ink blit core
  0x44DFE0; paint methods template-dispatched ({fn, arg} tables in .data).
  Doc 13.
- **C-blob layout + 9-slice runtime — RESOLVED** (corrections to R0-A.2):
  caps in base header, palette before pixels, ext block @+0x14; edges =
  per-pixel replication, centre = solid fill / ext content fill. Doc 14.
- **Screenshot backlog — 11 of 22 examined in S1** (17/22 total; doc 15,
  doc 10 updated): all 8 remaining `ui-builtintheme/` screens (boxes,
  colorchooser, hscrollbars, listlabelcolors, menu, popupmenu, sliders,
  tickbuttons) + `app-builtintheme-blank/{colors,mouseicons,icons}.png`
  (D-role grid → `gColorRoleNames`; named %MSI/G cursor set; general named
  icon list matching pstr table @0x4626D0). 5 remain (icon/file-icon/info
  list views; corroborative only — name tables already recovered from the
  binary, doc 16).
- **Formatters — RESOLVED**: `fmtByteCount` (0x43A610), `fmtSignedInt`
  (R0-A.3).
- **fileClose registry — RESOLVED**: 0x41A300 unlinks two registry keys
  (0x4668D8/0x4668E8) on close when rec[6] set.

## 5.1 New S1 open items

1. **RESOLVED (S2 B2, doc 18)** — WM_PAINT → per-child paint call site:
   WndProc 0x40EB50 → chrome `FUN_0040E570` → slot 0 (pv+0x10, default
   `labelPaint` 0x409FC0) with (windowObj) → `textWidgetGetRect(pv)` fetches
   the dirty rect (pv is an extended hapTextObj) → **`[rootChildClass +0x1C]`**
   (rootChild = windowObj+0x08, set by `windowChildAttach` 0x40A830) = the
   per-child paint entry; `kntrPaint` 0x412980 recurses over the child array
   @kntr+0x38 (count @+0x3C), dispatching `[childClass +0x1C]` per visible
   child (mode@+0x34 & 0x08). Events: keys → slot 1 (0x40A170) →
   [childClass +0x38/+0x3C/+0x40]; press(11)/release(12) → slot 2 (0x40A2E0)
   → [childClass +0x28/+0x30].
2. D role → widget-element mapping (which of the 54 roles paints which
   element, per painter).
3. Runtime layout of embedded blob B (0x4683D4) beyond +0x52/+0x60/+0x64;
   blob-B assembly table (0x466DD4, 84 pointers; contains a "TSLC" string at
   +0xE8 — unrelated to the CLST list class, see 17 §6).
4. E-section runtime ink object layout (only byte length tracked globally);
   .fnt → ink pipeline.
5. C-blob `field0`/`field2`/`field4` semantics; secondary-mode (flags
   2/4/8) extra-row content + consumer.
6. ~~`gStyleStrA/B` (0x466974/7C) and `gOncePtr` (0x46698C → 0x47B324) purposes.~~ **RESOLVED (Batch F, 2026-11-24, doc 21)**: gStyleStrA/B = gInkF/gInkF2 (E2); gOncePtr = **g_appFont** — default font blob pointer (Myoklonika, fntMyoklonika @0x47B324), set by skinInstall tail with g_appFontInit (0x466990).
7. Post-install hooks 0x40F220 / 0x41D390.

## 5.2 Session S2 resolutions (2026-11-20 → 2026-11-21)

- **%MNU menu format + runtime menu subsystem — RESOLVED (S2 B2-remainder,
  doc 17 §8)**: complete header/item/blob/menuObj layouts (disassembly-
  verified), flags24 semantics, BPMN→%MNU association for all 9 BPMN nodes,
  full open/select/toggle/dispatch/destroy lifecycle, corpus walk EXACT for
  all three built-in menus (47 items, zero leftover). "exam" menu is
  unreferenced sample data **from %VUU/BPMN** (corrected 2026-11-24: it IS
  referenced by the prvw preview constructor via mbarAttachBuiltInMenu ×3 —
  doc 17 §8.6/§17). Menu command dispatch to app messages closed via
  widgetMsgBubble → class+0x9C.
- **%VUU window trees — RESOLVED (S2 C3, doc 17 §15)**: all six windows
  walk exact; 209 records / 89 instances; instance tables 1:1.
- **%REZ header/record + widgetDesc layouts — code-verified (S2 B/A3)**;
  CLST/LSTS identified as list/column-list classes (S2 A3).
- **Paint dispatch — RESOLVED (S2 B2, doc 18)**: see 5.1 item 1.
- **C1 widget-base re-audit (2026-11-21, doc 17 §16; Batch D 2026-11-22)** —
  state word is u16 @+0x34 (S1 "+0x0D" **superseded**; artifact of the
  same pointer-display misread); bit 0x01 one-way-clearable via
  widgetStateSet; +0x2C = instance code, +0x30 = flags, **both stored
  bswap32** (raw-bytes-verified 2026-11-22 — resolves old open item (e);
  same convention as class tags); descriptor mode is **u16BE** decoded via
  the LE-load + `SHL 8 | SAR 8 | OR | MOVZX WORD` swap idiom (same idiom
  as the four geometry i16BE fields; resolves the interim §16.2 "raw LE"
  misdecode — shift count 0x18 = 24); widgetInstantiate arg order is
  (parent, desc, totalSubtreeBytes, arg4, windowObj, instTable, instCount,
  sizeOut) per §15.1 — interim §16.2 "(desc, parent, bufLen)" corrected.
  State bit map: 0x01 active (bit 0), 0x02 hilited (bit 1, writer
  untraced), 0x08 visible (bit 3, kntrPaint filter), 0x10 enabled (bit 4,
  prvw disabled pairs clear it), 0x20 (bit 5, OR'd by CLST/LSTS ctors,
  consumer pending). buttonHoverSet manages button-internal element words,
  not the widget state. Still open: (a) widget-level hilite (0x02) writer;
  (b) detach counterpart of [parentClass+0x88] attach (suspect +0x8C);
  (c) list-widget dtor: verify listView/listModel ownership release;
  (d) widgetInstantiate arg4/arg5-arg8 exact roles (arg5-8 = windowObj/
  instTable/instCount/sizeOut per §15.1 instance-registration step, to be
  re-verified against a call site).
- **menuDestroy thread closure + MBAR sub-object mechanism — RESOLVED
  (2026-11-24, doc 17 §17)**: the suspected "mid-function call to
  0x40FD20" was a hand-decode arithmetic error; the call at 0x42EE8C targets
  menuDestroy entry 0x40FCC0 normally (capstone-verified from file bytes).
  menuDestroy is a slot-destructor: `menuDestroy(uint *slot)` — zero slot →
  return, bad magic → zero slot, else full recursive teardown (menu2/surface/
  listModel/subObj/name/itemArray/menu) with the slot zeroed last.
  mbarSubObj (192 B, magic 0x455E0FD3) fully mapped: +0x04..+0x14 widget
  snapshot, ref/geom/emptyMenu/cmd cb pairs @+0x18..+0x34, activeMenu
  @+0x38, selIdx u8 @+0x3C, cnt u8 @+0x3D (cap 0x20), itemArray[32] @+0x40.
  MBAR chain: mbarWidgetInit → mbarSubObjCtor + 3 register helpers;
  mbarAttachBuiltInMenu (creates built-in menu + appends bar slot);
  mbarPopupShow (slot click: close old, destroy active, geometry cb,
  popupMenuShow or create+populate empty menu); previewMbarCmdHandler
  (item activation → cmdCb with 0x2C-byte event). 10 renames + 10
  prototypes + 12 comments + mbarSubObj struct replacement, read-back
  verified. New open items: mbarSlotGeometry (0x42EB30) decode (D3),
  refFn/emptyMenuCb writers, prvw setup helpers 0x402280/0x401A20/0x401BB0.
- **Owner-approved Rust workspace architecture — RECORDED (2026-11-21)**:
  `docs/architecture/rust-workspace.md` (haxial-core contracts crate,
  backend crates wgpu/sdl/win32, haxial-ui public crate with optional
  backend features, haxial-import → **haxial-compat** rename, no compat→
  core dependency without demonstrated need). Design decisions, not RE
  findings.
- **Font & text pipeline — RESOLVED (Batch F, 2026-11-24, doc 21)**:
  .fnt v2 on-disk format (64B header — size field is u32BE, correcting the
  corpus-inventory LE note; faceCount = blob+0x07 u8; faces @0xB8+i*0x54;
  16B glyph rows; inline + external 1bpp pools); **text encoding = UTF-8**
  (utf8ReadChar 0x43B6F0 = full strict decoder, 0xFFFD fallback) — legacy
  single-byte encoding question closed by code; metrics derive from glyph
  records (ascent = ref-rec byte0, height = byte0+byte1, no separate
  metrics table); inkBlitCore full loop (direct row = base + cp*16,
  fontGlyphSearch binary search cp≥0x100, default row 13, budget guard,
  1bpp MSB-first → 1bpp surface → 32bpp DIB; no GDI text APIs); S2 runtime
  font object (magic 0x6ABA021A @+0x30, +0x34/+0x38 retain refs into
  serialized data); 4 embedded fonts (Myoklonika/Grand Mal/Panitaka/
  Tonik-klonik) + g_appFont default via skinInstall; fontServiceTable
  module-service registry (font services 0x0045B814+) explains the missing
  xrefs on "While loading font file: ". Remaining: F-1..F-8 backlog (doc
  21 §12) — loader/constructor, row-array base origin, service dispatcher,
  pool-glyph w/h source, wrapping, per-appearance font selection.

## 6. Next-stage plan (post-R0-A.2, 2026-11-18)

**Stage S1 — UI layer: widget geometry and DIB construction (Ghidra +
corpus)**
1. DIB builder: decompile the 0x425xxx–0x42E3xx neighborhood
   (`FUN_00425C30`, `FUN_00426610`, `FUN_0042A170`, clip helpers
   `FUN_0042E370`/`FUN_0042DC90`/`FUN_004459E0`) — confirm palette +
   transparent-index + nine-slice expansion into 32bpp buffers; name and
   type the pipeline (extend `hapBitmapObj` consumers).
2. Remaining 4 `widgetBlit` painters (0x410960, 0x43BC00, 0x4514C0,
   0x446770) — button/tick/scroll/list geometry math; adaptive scrollbar
   rules (arrows dropped below threshold, per `vscrollbars.png`).
3. D 54-role table: per-widget color-role indices (cross-check against
   `app-builtintheme-blank/colors.png` swatch order).
4. ~~C-blob ext-header residues: u32 colour role (backing/transition?),
   inset-group semantics on the (5,0,5,0) samples; `labelPaint` helpers
   (`FUN_0040CE90`, `FUN_004093E0`) and the `.fnt` rasterizer.~~
   **RESOLVED (Batch G, doc 22)** — field0 (+0x08) = clear/fill colour
   (100 distinct corpus values; 3 consumer families), field2 (+0x10) =
   margins {L,T,R,B} (scrollbar-family concentration), ext block
   (+0x14..+0x1F) = mode + 2×3B gradient colours + insets; label/text
   pipeline resolved in Batch F (doc 21). Residues → G-1..G-9 (doc 22 §10).
5. Semantic-enrichment pass over S1 scope (prototypes, structs, comments —
   same discipline as `09` §1).

**Stage S2 — Remaining evidence closure**
5c. **Batch V — V1 font pipeline closure COMPLETE (2026-11-27).**
   V1 results: F-1 RESOLVED negative (no .fnt loader in this build — dead
   string 0x45A288, no ".fnt" extension string, built-in-only font refs,
   g_appFont written only by skinInstall). F-3 RESOLVED with CORRECTION
   (Batch F "fontServiceTable" was a misread — no ID-dispatched font
   service registry; doc 21 §8 superseded). F-4 RESOLVED (0x444600 =
   paletteNearest; 0x44E470 = fontCharWidthCore). F-8 RESOLVED (HAP has no
   font section — application-level font choice). **F-2 RESOLVED with MAJOR
   CORRECTION** (doc 21 §1.2/§1.3/§14.6): .fnt = count x 24B face blocks
   (size variants: ascent/descent/rowCount/rowBase) + D x 16B row tables
   {key=cp, poolOff @+4, w, h, xOff, yOff, adv @+0xC} + per-face pixel pool
   densely packed in row order (block size ((w+7)>>3)*h); fntParseFace
   walks face blocks (reqHeight = requested height 12/15); default row 26;
   Batch F naive model (single 256-row table @0x10C, +0x0C dual-use,
   inline pixels, 4B extended alignment) DISPROVEN — fnt_inspect.py
   rewritten, 15/15 fonts revalidated. F-5/F-6 RESOLVED (doc 21 §14.7):
   fontCtxObj (magic 0x8521B2D1, 200B) structure created;
   fontMetricsGet/fontTextDraw/labelWidgetFill fully named; cell-grid
   renderer decoded (renderer callback @+0x50). V1 Ghidra: 6 named
   prototypes, 6 comments, 1 structure (all read-back verified). F-7
   (multi-line wrapping) deferred to V2+. **NEXT: V2.1 part-to-widget/state
   mapping (175 entries) + G-1..G-8.**

5b. ~~C-blob rendering pipeline (Batch G).~~ **DONE (doc 22)** — full
   header/ext/flags semantics, renderer family, DIB engine, editor part
   pipeline; backlog G-1..G-9. Remaining S2 open items: G-4 (175-entry
   part→widget table), SLDR max/value runtime anomaly, Batch V audit.
6. ~~Examine the unexamined screenshots...~~ **11 done (S1)** — 17/22
   total; doc 15 §3–§7, doc 10. 5 list views remain (corroborative; name
   tables already recovered from the binary, doc 16).
7. State-record fields (item 3) + widget-descriptor blocks `0x4649xx`–
   `0x465xxx` (volume-map referents) — u16 metric meanings.
8. WndProc/menu dispatch (item 10) + DDE (item 4) + subsystem inits (item 9)
   — editor framework completeness.
9. Capture a real v2 save (hand-assemble from the spec if no VM is
   available) to close the write-path validation loop.

**Stage S3 — Rust re-implementation design (out of scope until S1/S2 done)**
10. Design the modern appearance format + toolkit around the confirmed
    general model: six-slot directory, on-disk `[00,R,G,B]` colors, 9-slice
    C records, composited 32bpp DIB rendering, bitmap-font text — with
    OpenKDX interop notes (cross-reference/00 §8) as input, not as the sole
    authority.
11. Runtime cross-check once a non-editor Haxial client capture is
    available (v1 E rows 1–95, F/G consumers, option nibbles).

---

## S2 final closure (2026-11-28, Batch V)

All open questions raised during S2 carry a final classified state in
**doc 23 (23-s2-evidence-closure-and-readiness.md) §2**: 25 CLOSED, 4 PARTIAL
(nonblocking, evidence-recorded), 2 PRESERVED OPEN per owner directive (SLDR
render term; +0x34 pointer/count discrepancy), 1 OPEN explicitly out of S3
scope (hapParse doc-model internals). See doc 23 for the authoritative
closure matrix and implementation-readiness assessment.

---

## S3.0a closure (2026-11-28) — doc 28

S3.0a (Win32 platform integration audit) closed with 8 open questions
resolved (doc 28 §15 / s30a-worklist disposition list) and the following
**nonblocking** items carried forward. [S3.0a.1: the milestone labels
below ("S3.1 candidate", "S3.5 candidate", "S3.1 cross-reference") are
reclassified as **deferred research** — they are not requirements of any
S3.x milestone (doc 28 §14.2/§15); item 5 is now RESOLVED.]

1. **appEventDispatch** (0x43BB90, styleCtx +0x10/14 sink) — body not
   decoded; inputs fully specified (key-tail 0x30B blocks, New Window
   requests; DDE-pending command routing if the DDE path is live at
   runtime). Deferred research (relevant to S3.3 event routing; not an
   S3.3 requirement). (Was S2 deferred census item — now
   context-complete.)
2. **FUN_0044AD80 / FUN_00447010** — key-command dispatcher + 40-entry
   accelerator set (id 0x77); app-UI level, not backend-critical.
   Deferred research.
3. **Posters of extended mouse messages 0x203–0x209** — in-process,
   PROBABLE menu/tray tracking layer; not found in the audited
   PostMessageW set. Deferred research.
4. **g_threadBridgeEnabled/Tid writers** — no **discovered** direct
   stores in .text (S3.0a census); an indirect store or an absent
   arming path cannot be excluded statically; runtime state
   **unverified**. [S3.0a.1: S3.0a's "dormant either way" conclusion
   re-framed; doc 28 §11.5.] Deferred research.
5. ~~**FUN_0041CC50/0x41D0B0** — second clipboard pair format IDs~~ —
   **RESOLVED (S3.0a.1):** CF_BITMAP (8) with DIB payload (doc 28
   §11.1).
6. **windowActivateUpdate** (0x40BE80) body — activate bookkeeping.
   Deferred research (cosmetic relevance to S3.3 focus handling; not an
   S3.3 requirement).
7. **DDE topic strings vs documented KDX protocol** — direct literal
   comparison, plus the advertisement-topology question (topic handles
   created, but DdeNameServiceW called with hszTopic = NULL; doc 28
   §11.2). Deferred research (the strings are literals in the binary).
8. **lateApiResolve** (0x40AB40) — the 7 GetProcAddress targets not
   individually extracted (startup-chain resolver; no backend impact).
   Deferred research.
9. `FUN_0040D1C0` (second SetCapture/ReleaseCapture pair) — drag-session
   helper details (S2-adjacent). Deferred research.
10. **NEW (S3.0a.1):** IShellLinkW slot-19 argument semantics in
    `shellLinkResolvePath` (binary arg split (0, 3) vs canonical
    SetRelaunchInfo; nonblocking — app-convenience path, excluded from
    modern scope, doc 28 §11.3/§15).
11. **NEW (S3.0a.1):** DDE runtime liveness — no runtime capture in this
    study (doc 28 §11.2/§15). Out of initial S3 scope.

**PRESERVED OPEN (owner directive, unchanged by S3.0a): the SLDR
thumb-position render-formula discrepancy** (max/value code-CONFIRMED
vs v1 screenshot showing a mid-track thumb). No S3.0a evidence bears on
it; runtime capture remains the resolution path.
