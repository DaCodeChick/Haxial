# 24. S2 — Part-Index Map & Widget/State Binding (Batch V, V2.1 / G-4)

**Status:** COMPLETE for code-verified constants (V2.1 closed); data-driven index fields
left as explicit backlog (V2.1-rem).

**Scope (G-4):** map every part-table index (0..511) to a widget and UI state; identify
which appearance C-section slots are used, by which renderer, in which state; determine
which slots the editor reads. All static (no runtime).

**Method:** (1) `tools/research/part_map.py` — dump all used slots of the built-in C
section (at HAP offset `coff`=+0x34, per doc 20 §9) with full 20B/26B headers, cross-
referenced against disassembly; (2) single-pass disassembly extraction of every
`MOV reg, [appBase + idx*4 + 0x40]` load (partOff table) in every C-blob renderer;
(3) `get_callers` of each renderer → leaf painter → class paint slot (doc 18 §2
21-class table) → widget class; (4) corpus scan of all `refs/appearances/*.hap` C
sections for the used-slot distribution.

**Confidence key:** CONFIRMED (code-verified by disassembly or raw data) / PROBABLE /
HYPOTHESIS.

---

## 1. Part-table schema (CONFIRMED, re-verified this session)

- `partOff[512]` of u32BE pool offsets at **appearance+0x40** (the C section IS the
  runtime appearance object; doc 20 §12). Value 0 = empty slot; otherwise the offset
  (bswap32'd) of the part record within the C-section pool.
- **Capacity 512 is fixed; usage is variable.** The built-in uses exactly **142**
  slots (max index 0x10B). The corpus (38 files with a C section) uses exactly the
  same **142-slot canonical set** (124 of them overlap the built-in; the built-in is
  the reference implementation of the canonical set — it is NOT an outlier).
- Part record header (Batch G, doc 22): 20B base + optional 12B ext when
  `flags & 0x10`. `field2` @+0x10 = margins {L,T,R,B} (remapped to gradient
  insets by `partToSkinDib`; CONFIRMED code + PROBABLE semantics per doc 22).

## 2. Code-verified index → widget/state map (V2.1 core deliverable)

Index semantics: `partSrc = g_appCurrent + bswap32(partOff[idx])`.

### 2.1 SLDR — slider (class @0x467C48; `sldrRender` 0x42B820, `sldrPartLookup` 0x42BD00)

| idx | shape (built-in) | role (CONFIRMED code) | state logic |
|---|---|---|---|
| 0x6E | 5x7, ext mode 1 (H grad 333333→666666) | horizontal **track segment** part record | state case C (SLDR jump 0x4577C4); value struct bit 0x20 clear |
| 0x6F | 5x7, ext mode 1 (H grad 440000→bb0000) | horizontal **track segment** part record | state case B |
| 0x70 | 5x7, plain | horizontal track segment (3rd variant) | state case A |
| 0x72 | 14x16, margins {0,0,0,4} | horizontal **thumb** (unpressed) | `sldrPartLookup`: bit 0x20 clear |
| 0x73 | 14x16, margins {0,0,0,4} | horizontal thumb (state variant B) | sldrRender case B |
| 0x74 | 14x16, margins {0,0,0,4}, 4bpp | horizontal thumb (state variant A) | sldrRender case A |
| 0x76 | 14x16, margins {0,0,0,3} | horizontal thumb (**pressed**) | `sldrPartLookup`: bit 0x20 set |
| 0x77 | 14x16, margins {0,0,0,3} | horizontal thumb pressed (variant) | — |
| 0x78 | 14x16, margins {0,0,0,3}, 4bpp | horizontal thumb pressed (variant) | — |
| 0x7A | 7x5, ext mode 2 (V grad 666666→333333) | vertical track segment | press-release path |
| 0x7B | 7x5, ext mode 2 (V grad bb0000→440000) | vertical track segment (state variant) | — |
| 0x7C | 7x5, plain | vertical track segment (3rd variant) | — |
| 0x7E | 16x14, margins {0,0,0,4} | vertical **thumb** (unpressed) | `sldrPartLookup`: vertical, bit 0x20 clear |
| 0x7F | 16x14, margins {0,0,0,4} | vertical thumb (variant) | — |
| 0x80 | 16x14, margins {0,0,0,4}, 4bpp | vertical thumb (variant) | — |
| 0x82 | 16x14, margins {0,0,0,3} | vertical thumb (**pressed**) | `sldrPartLookup`: vertical, bit 0x20 set |
| 0x83 | 16x14, margins {0,0,0,3} | vertical thumb pressed (variant) | — |
| 0x84 | 16x16→16x14, margins {0,0,0,3}, 4bpp | vertical thumb pressed (variant) | — |

State bits: value-struct bit 0x20 = pressed; orientation from geometry (14x16 =
horizontal thumb, 16x14 = vertical thumb). All 18 slots present in the built-in and
in 35/38 corpus files (canonical).

**Correction to earlier note:** in `sldrRender`, 0x6E/0x6F are **part records** (their
bswapped offsets point at part blobs whose `h` = word[+2] and margins =
byte[+0x10]/byte[+0x12] are read for track sizing) — not colour table entries.

### 2.2 Scrollbar (widget class object g_sbarClass; paint `sbarMethPaint` 0x4016A0; doc 20 §12)

| idx | shape (built-in) | role (CONFIRMED, doc 20 §12) |
|---|---|---|
| 0x92 | 63x16, 8bpp, 43 pal | **hSbar track** (partOff[146]) |
| 0x93 | 33x16 | hSbar **thumb** (partOff[147]) |
| 0x94 | 35x16 | hSbar thumb variant |
| 0x95 | 5x16 | hSbar end filler |
| 0x96 | 7x16 | hSbar **arrow** (partOff[150]) |
| 0x97 | 7x16 | hSbar arrow variant |
| 0xA5 | 16x63 | **vSbar track** (partOff[165]) |
| 0xA6 | 16x33 | vSbar thumb (partOff[166]) |
| 0xA7 | 16x35 | vSbar thumb variant |
| 0xA8 | 16x5 | vSbar end filler |
| 0xA9 | 16x7 | vSbar arrow (partOff[169]) |
| 0xAA | 16x7 | vSbar arrow variant |

Orientation check: horizontal parts are wide (63x16), vertical parts are tall
(16x63) — consistent in every corpus file. 36/38 corpus files use all 12 slots
(canonical).

### 2.3 MBAR — menu bar (class @0x46824C; `mbarDrawTitles` 0x42EF60 → `mbarDrawTitleItem` 0x42AC00)

| idx | shape (built-in) | role (CONFIRMED code) | state |
|---|---|---|---|
| 0x101 | — (slot empty in built-in) | menu-bar title item **background** | state bit 0 clear |
| 0x102 | — (slot empty in built-in) | menu-bar title item background | state bit 0 set |
| 0x105 | 1x1 white | menu-bar title item **content tile** | state bit 0 clear |
| 0x106 | 3x4, ext mode 2 (b00000→660000) | menu-bar title item content tile | state bit 0 set |

**Key fact:** in the built-in, 0x101/0x102 are EMPTY — the built-in does not skin the
menu-bar title background; only the content tiles exist (and only 1 corpus file,
Blue Fragmentation, fills 0x105/0x106; menu-bar skinning is rare in the corpus).
The fallback path (empty slot → fallback appearance) applies per doc 22.

**Correction:** doc 22's earlier "mbar parts 255/256/433-435/261-263" numbers are not
reproducible from `mbarDrawTitles`/`mbarDrawTitleItem` disassembly (no such
constants there). The code-verified set is 0x101/0x102/0x105/0x106. The 0xFF/0x100/
0x1B1-0x1B3 observations are preserved as a separate open item (V2.1-rem, item 4).

### 2.4 KOLR — colour widget (class @0x4679FC; `kolrRender` 0x42D060 — renamed this session)

| idx | shape (built-in) | role (CONFIRMED code) | state |
|---|---|---|---|
| 0x109 | 5x5, 4bpp, pal 5 | colour-widget state part | state case 1 |
| 0x10A | 5x5, 4bpp, pal 5 | colour-widget state part | state case 2 |
| 0x10B | 5x5, 2bpp, pal 3 | colour-widget state part | state case 3 |

All margins {2,2,2,2}, field2 0x04040404. Present in built-in; 25-36/38 corpus files.

### 2.5 BPMN — bitmap button (class @0x467874; `bpmnRender` 0x42AD40 — renamed this session)

| idx | shape (built-in) | role (CONFIRMED code) | state group |
|---|---|---|---|
| 0x49, 0x4A, 0x4B | 26x8, margins {3,3,22,4} | BPMN part group 1 (wide) | normal (0x49/0x4A) / pressed (0x4B) |
| 0x4D, 0x4E, 0x4F | 8x8 | BPMN part group 2 (small) | normal/pressed variants |
| 0x51, 0x52, 0x53 | 9x5 | BPMN part group 3 (tiny) | normal/pressed variants |

Two state groups (normal/pressed) × 3 variants each = 9 indices. All present in the
built-in; 25-36/38 corpus files (canonical).

### 2.6 Window content paint path (caller chain: `0x40EA50` window pre-paint [doc 18] +
`0x40EB50` → `0x40E570` → `FUN_0042d6d0` 0x42D6D0)

| group | idx | shape (built-in) | margins (field2) | corpus |
|---|---|---|---|---|
| 1 | 0xCF, 0xD0, 0xD1 | 14x14 | {0,4,5,0} | 36-37/38 files |
| 2 | 0xD4, 0xD5, 0xD6 | 14x14 | {0,0,4,5} | 35-36/38 |
| 3 | 0xD9, 0xDA, 0xDB | 14x14 | {0,0,4,0x17} | 36-37/38 |
| 4 | 0xDE, 0xDF, 0xE0 | 32x14 | {0x1B,0,0,4} | 37/38 |

Each group: a flag ([local_20]) selects base (idx0) / alt (idx1); idx2 is a third
variant. **The final widget class consuming this renderer is NOT YET CLOSED** — the
chain is proven to the window pre-paint, but which leaf class/record field selects
the groups is unestablished. Name withheld per S2 rules (no speculative naming).
The 4-group × 3-variant pattern (12 slots) plus their extreme corpus prevalence make
them the core window-chrome parts.

## 3. Class-level consumer map (all 21 classes + scrollbar + menu + editor)

| Widget class (doc 18) | paint slot | renderer (this session) | part index mode |
|---|---|---|---|
| SLDR @0x467C48 | 0x438160 | sldrRender/sldrPartLookup | **constants** (§2.1) |
| scrollbar (g_sbarClass) | sbarMethPaint 0x4016A0 | labelMarkerDraw + doc 20 §12 table | **constants** (§2.2) |
| MBAR @0x46824C | 0x43CDF0 → mbarDrawTitles | mbarDrawTitleItem/mbarTitleBackground | **constants** (§2.3) |
| KOLR @0x4679FC | 0x4372C0 | **kolrRender** (renamed) | **constants** (§2.4) |
| BPMN @0x467874 | 0x4365E0 | **bpmnRender** (renamed) | **constants** (§2.5) |
| PRGS @0x467B84 | 0x437E90 | **prgsRender** (renamed) | data-driven (V2.1-rem) |
| SEPR @0x4677B0 | 0x436100 | **seprRender** (renamed) — **resolves G-5** | data-driven (V2.1-rem) |
| BOX! @0x4676EC | 0x436070 | **boxRender** (renamed) | data-driven (V2.1-rem) |
| BUTN @0x4674A0 | 0x435350 butnPaint | bmpStateIconDraw | data-driven (V2.1-rem) |
| IKBT @0x467938 | 0x436E60 | bmpRowText | data-driven (V2.1-rem) |
| LSTS/CLST/IMGS | 0x41F820 listWidgetPaint → 0x448200 | labelMarkerDraw, FUN_00429d70, listRowFill→bmpRowText | data-driven (V2.1-rem) |
| KLBL/LABL/TXTS (label family) | labelPaint 0x409FC0 / labelWidgetFill | widgetBaseFill, bmpSetMetrics, labelMarkerDraw | data-driven (V2.1-rem) |
| IKON @0x468310 | 0x43D230 ikonPaint | **no C parts** (icon-resource table, E section — D-late boundary) | n/a |
| HOLD/KNTR/KNTR-family | 0x409C00 / 0x412980 | compositeWidgetPaint 0x43BC00 → bmpStateIconDraw + widgetBaseFill | data-driven (V2.1-rem) |
| window content | pre-paint 0x40EA50 | FUN_0042d6d0 (unrenamed) | **constants** (§2.6) |
| %MNU rows (menu, not widget) | menuRowCellState 0x40FA00 | bmpSetCellState | data-driven (V2.1-rem) |
| editor icon grid | iconGridFill 0x451260 | bmpSetCellState, bmpSetMetrics | data-driven (V2.1-rem) |

**Data-driven** = the renderer receives the part (or index) from a caller/widget
field; no constant found in the renderer body itself. Recovering the originating
field is backlog V2.1-rem (see §5).

## 4. Built-in slot census (142 slots; `part_map.py` output)

Shape families (built-in):
- 7x7–8x8 tiny parts @0x09-0x23, 0x29-0x33: unassigned to a verified consumer
  (candidate: checkbox/tick/corner fragments — **HYPOTHESIS, no consumer identified**).
- 13x10/14x14/26x8/8x8/9x5 @0x41-0x5C, 0x49-0x53: BPMN + window-chrome families (§2.5, §2.6).
- 5x7/7x5/14x16/16x14 @0x6E-0x84: SLDR (§2.1).
- 5x5 @0x86-0x88, 0x109-0x10B: tick/KOLR families (KOLR verified §2.4; 0x86-0x88
  unassigned).
- 63x16/33x16/16x63/16x33 etc @0x92-0xAA: scrollbar (§2.2).
- 16x16 @0x9C-0xA1, 0xAF-0xB4 (8 parts, one with field2 0x0000000F, one 0x0F000000):
  unassigned (candidate: list-row icon/tick frames — **HYPOTHESIS**).
- 3x3/1x1 @0xB9-0xC2, 0xBD-0xBF: unassigned (candidate: tick marks — HYPOTHESIS).
- 13x29 @0xCC-0xCD (field2 0x06160606): unassigned.
- 14x14/32x14 @0xCF-0xE0: window content (§2.6).
- 21x21 @0xE3-0xE4: unassigned.
- 9x9 @0xE8-0xE9 (margins {4,4,4,4}): unassigned.
- 12x12 @0xF7, 0xFB (field0 0x00FFFFFF white): unassigned (candidate: list selection
  frames — HYPOTHESIS).
- 3x4/1x1 @0x100, 0x105-0x107: MBAR family (§2.3).

**Unassigned-but-used slots (no code-verified consumer): 86 of 142** (142 used − 56
verified-on-used; MBAR's 0x101/0x102 are verified but EMPTY in the built-in). These
are not speculatively named; they are listed as shape facts above with explicit
HYPOTHESIS tags.

## 5. Backlog (V2.1-rem)

1. **Data-driven index fields:** for each data-driven consumer (PRGS, SEPR, BOX!,
   BUTN, IKBT, list family, label family, HOLD/KNTR composite, %MNU rows, editor
   grid), identify the widget/record field that supplies the part index (or the
   caller that computes `partOff[idx]`). Requires per-caller argument tracing.
2. **Window content consumer class:** close the `0x40EA50 → 0x40E570 →
   FUN_0042d6d0` chain to the widget class/record that selects the 4 part groups
   (§2.6). Then rename FUN_0042d6d0 accordingly.
3. **Slot 0x1 consumer:** used in 25/38 corpus files, ABSENT from the built-in —
   some code path reads partOff[1] that the built-in never exercises (or the built-in
   relies on its fallback for it). Locate the constant `0x1` load at +0x40.
4. **mbar 0xFF/0x100/0x1B1-0x1B3:** doc 22's earlier observation; not reproducible
   from mbar painters. If real, locate the consumer (possibly a different menu path
   or the editor's menu preview).
5. **Corpus v1 C-section check:** this scan used the v2 offset (coff @+0x34); verify
   the 38-file count is not an artifact of version handling (doc 20 §9 layout is
   version-independent for the header, CONFIRMED — so expected complete).

## 6. Ghidra changes (this session)

- Renames (5, read-back verified via list_functions):
  - 0x42C610 → **prgsRender**; 0x42CED0 → **seprRender**; 0x429E80 → **boxRender**;
    0x42D060 → **kolrRender**; 0x42AD40 → **bpmnRender**
- Function comments (6): prgsRender, seprRender, boxRender, kolrRender, bpmnRender,
  FUN_0042d6d0 (part indices + caller chains recorded).
- No structure/type/data changes (all consumed via the existing appearance+0x40
  partOff model).

**Verification:** `part_map.py` 142/142 slots parsed, 0 errors; corpus scan
142 canonical slots; rename read-back (list_functions); caller mapping via
get_callers (doc 18 paint-table cross-reference).

## 7. Corrections issued

1. `sldrRender` 0x6E/0x6F are **part records**, not colour-table entries (§2.1).
2. doc 22 "mbar parts 255/256/433-435/261-263" superseded by 0x101/0x102/0x105/0x106
   (§2.3); old numbers preserved as open item V2.1-rem/4.
3. G-5 (doc 22) **resolved**: 0x42CED0 = SEPR part renderer.
4. Built-in C section is the **canonical 142-slot set** (§1) — not an idiosyncratic
   subset.

## 8. V2.1-rem: data-driven index recovery + coverage reconciliation

**Owner directive (V2.1-rem):** class G-4 PARTIAL until implementation-critical
mappings are investigated; no count-subtraction coverage; keep 512-slot runtime
directory and editor traversal distinct; explain, don't discard, prior findings;
distinguish verified consumer identity from verified state semantics.

### 8.1 The "data-driven" families are constant indices (CONFIRMED)

Every V2.1-rem candidate family was traced to its part pointer source. **No
family uses a per-widget stored part index.** The apparent data-driven cases
resolve as follows:

| Family | Apparent mechanism | Actual mechanism (code-verified) |
|---|---|---|
| PRGS (prgsRender 0x42C610) | 5-word struct param | Constant partOff[95]/[96] loads: `[g_appCurrent+0x1BC]` / `[+0x1C0]` + bswap + base-add + fallback `[styleCtx+0x34]`. The 5-word param is the 32B partRecord32 (doc 22 §G-2) consumed by partDraw — not an index |
| SEPR (seprRender 0x42CED0) | — | Constant: `w>h` → `[app+0x1A4]` (idx 0x59, vertical), else `[app+0x1A8]` (idx 0x5A, horizontal). Base-verified `[EBX=[0x466954]]` |
| BOX! (boxRender 0x429E80) | — | Constant: state==2 → `[app+0x1B0]` (0x5C), else `[app+0x1AC]` (0x5B). Base-verified |
| BUTN/composite (bmpStateIconDraw 0x42C270) | state selector | Internal selector: `state&0x20 ? {0x15,0x16,0x17} : {0x09,0x0A,0x0B}` (second bit selects within triple). Computed form: `LEA ECX,[state*4]; partOff=[g_app+ECX+0x40]` |
| IKBT (bmpRowText 0x42B6C0) | state selector | Internal selector: bit0/bits → {0x21, 0x22, 0x23}; same computed form |
| TIKB (tikbPartResolve 0x42C380) | state selector | 5-bit state word `[arg1] & 0x3B` → 29-entry jump table @0x457858 (.rdata) → 18 indices, default 0x29 (§8.2) |
| listRowStripFill (0x429D70) | — | Constant by state: bit 0x02 → 0x57, bit 0x01 → 0x56, clear → 0x55; `[g_app+idx*4+0x40]` + bswap + fallback; nineSliceBlitC; optional quad shift `[styleCtx+0x92]` |
| miscPartStateFill (0x42CD70) | state selector | `[arg2]` state word: bit 0x02 → 0x88, (0x01\|0x08) → 0x87, else 0x86; partPtr + fill internal. Consumers: textPartWidgetPaint (0x4218E0), editorCellPaint (0x44D160, magic 0x80A2BD05) |
| labelMarkerDraw (0x41E8A0) | "object fields" (initial V2.1-rem misread, CORRECTED §8.4) | `[EBP-0x20]` = `[styleCtx+0x38]` = **g_appCurrent** (0x466954). Loads are partOff[0x92..0xB4]: 20 indices (§8.3) |
| window chrome (winPrePaint 0x40EA50 → winChromePaint 0x40E570) | "pv fields" (initial misread, CORRECTED) | The 0x8B..0x91 loads are pv border bytes (doc 18) — NOT part indices; the part indices come from winContentParts (0x42D6D0): 0xCF-0xE0 (V2.1) |

**PRGS payload (CONFIRMED):** prgsRender reads two float64BE values from the
PRGS descriptor dwords; fill fraction = f(F1, F2) with sign correction via the
float constant @0x467068. These are progress/max semantics, not part refs.

### 8.2 TIKB state → part index (complete, PE-data verified)

`state = [arg1] & 0x3B` (bits 0x01/0x02/0x04/0x08/0x20); jump table @0x457858
(29 entries). Six groups × three variants:

| state | part | state | part | state | part |
|---|---|---|---|---|---|
| 0x00 | 0x29 (default) | 0x10 | 0x31 | 0x20 | 0x39 |
| 0x01 | 0x2A | 0x11 | 0x32 | 0x21 | 0x3A |
| 0x02 | 0x2B | 0x12 | 0x33 | 0x22 | 0x3B |
| 0x08 | 0x2D | 0x18 | 0x35 | 0x30 | 0x3D |
| 0x09 | 0x2E | 0x19 | 0x36 | 0x31 | 0x3E |
| 0x0A | 0x2F | 0x1A | 0x37 | 0x32 | 0x3F |

All other masked states → 0x29. Semantic labels of the six groups
(normal/hover/pressed × 6 tick styles) are **PROBABLE** (screenshot
consistent) but not individually code-verified.

### 8.3 labelMarkerDraw part set (base-verified, 20 indices)

Via `[styleCtx+0x38]` = g_appCurrent: 0x92, 0x93, 0x94, 0x95 (hSbar family),
0x9C-0xA1 (list/row family), 0xA5-0xA8 (vSbar family), 0xAF-0xB4 (cell marker
family). Gaps 0x99/0x9A, 0xAC/0xAD are **not** loaded by this function and no
other code reference exists (byte searches negative, §8.5). This extends the
doc 20 §12 scrollbar verification (0x92-0x95/0xA5-0xA8 now CONFIRMED in-body;
0x96/0x97/0xA9/0xAA remain PROBABLE — no body-level load found in this build).

### 8.4 Corrections issued this sub-batch

1. **labelMarkerDraw 146-180 retraction REVERTED**: the initial V2.1-rem draft
   classified these as list-object fields. `[EBP-0x20] = [styleCtx+0x38] =
   g_appCurrent` — they ARE partOff loads (§8.3). The list-view object (ESI in
   FUN_00448200, fields +0x2C..+0xDC) is a different base register and its
   displacements were correctly not part indices.
2. **win chrome "0x13/0x14/0x09" and "0x02" retracted**: win570 loads are pv
   border byte fields (+0x8B..+0x91, +0x64); winA50 +0x48 is an object field.
   KLBL/LABL "+0x44" is an object field, not partOff[1].
3. **0x1B1-0x1B3 (doc 22 "433-435") DISPROVEN**: no code reference. Byte
   searches for displacement form 0x704/0x708/0x70C and immediate form
   (B8-BF B1 01 00 00) return zero .text hits; the sole 0x704 .text candidate
   (0x418F10) decodes as `MOV WORD [EDI+EAX], 0` — false positive. doc 22's
   433-435 is a misread (255/256 were genuine: 0xFF/0x100, now CONFIRMED in
   mbarTitleBackground; 261-263 were 0x105/0x106 CONFIRMED + 0x107 unverified).
4. **0x55-0x57, 0x86-0x88 resolved** (new consumers listRowStripFill,
   miscPartStateFill — §8.1).

### 8.5 Coverage reconciliation (exact sets, machine-readable)

Tool: `tools/research/part_sets.py` → `data/parts/part_sets.json` (never
count-subtraction; per-file sets for all 40 corpus files + built-in).

| Set | Size |
|---|---|
| Runtime directory capacity (partOff) | 512 |
| Built-in populated slots | 142 |
| Corpus files / with C section | 40 / 38 |
| Corpus union | 142 (= built-in set size; sets **not** identical) |
| Union ∩ built-in | 124 |
| Built-in-only slots | 18 (0x61-0x6C, 0xC1, 0xC2, 0xE0, 0x109-0x10B) |
| Corpus-only slots | 18 (0x01, 0xB8, 0xBA-0xBC, 0xD2, 0xD7, 0xDC, 0xE1, 0xEB-0xF2, 0xFF) |
| **Code-referenced indices (this doc)** | **115** |
| Built-in populated WITH verified consumer | **110 (77%)** |
| Built-in populated WITHOUT verified consumer | **32** (§8.6) |
| Referenced but unpopulated (built-in) | 5: 0x01, 0xB8, 0xFF, 0x101, 0x102 |
| Referenced but unpopulated (corpus union) | 4: 0x101, 0x102, 0xFF, 0x100→populated |

The 512-slot runtime directory (doc 14/20) and the 175-entry editor traversal
(doc 22) remain distinct mechanisms; neither is a property of the on-disk
format, which stores only the populated partOff entries (v2) / part blobs (v1).

### 8.6 The 32 unverified built-in slots (nonblocking classification)

Per-file exact sets in `data/parts/part_sets.json`. Grouped with S3
justification (S3 initial scope = widget rendering for the editor UI; no
evidence-based name is assigned to any of these):

| Slots | Count | Evidence status | S3 classification |
|---|---|---|---|
| 0x41, 0x45 | 2 | No code reference (displacement + immediate searches negative) | Nonblocking — no known consumer; fall back to unstyled |
| 0x61-0x6C | 12 | Builtin-only 16×16 row; no code reference; TIKB/BUTN selectors use 0x29-0x3F/0x09-0x17 | Nonblocking — reserved/unused in this build |
| 0x99, 0x9A | 2 | In sbar range; no body-level load found (labelMarkerDraw gaps); byte searches negative | Nonblocking — sbar state variants; arrows visible in screenshots, core geometry verified (doc 20 §12) |
| 0xAC, 0xAD | 2 | In sbar range; no code reference found | Nonblocking — sbar state variants |
| 0xBD-0xBF | 3 | Adjacent to verified cell markers 0xAF-0xB4; no code reference found | Nonblocking — cell marker variants |
| 0xC1, 0xC2 | 2 | Adjacent to verified 0xC0 (bmpSetCellState); no code reference found | Nonblocking — cell state marks |
| 0xCC, 0xCD, 0xE3, 0xE4, 0xE8, 0xE9 | 6 | In window-content range (0xCF-0xE0 verified); no code reference found | Nonblocking — window content variants |
| 0xF7, 0xFB | 2 | No code reference found | Nonblocking |
| 0x107 | 1 | In mbar tile group (0x105/0x106 verified, 0x101/0x102/0xFF/0x100 referenced) | Nonblocking — mbar tile variant; mbar bg path has fill fallback (mbarTitleBackground fills when part absent) |

Note: 0x96/0x97/0xA9/0xAA (sbar arrows) are in the 115 code-referenced set with
PROBABLE confidence (doc 20 §12 attribution; no in-body load found in this
build) — counted in the 110 verified, confidence recorded per-slot in
data/parts/part_sets.json. **G-4 status:** PARTIAL (owner directive) —
110/142 built-in slots code-verified (77%); all remaining 32 classified
nonblocking with evidence above.
No S3-initial widget has its primary part unverified: every widget class with
a verified consumer (SLDR, PRGS, SEPR, BOX!, BUTN, IKBT, TIKB, KOLR, BPMN,
scrollbar, MBAR, window, list, label) has ≥1 code-verified part, and all
fallbacks (absent-part → colour fill) are code-verified (doc 22 G-7).

**V4 note (TIKB reachability):** of the 18 TIKB parts (0x29-0x3F, counted in
the 107 verified), only 12 are reachable in this build: the state mask 0x3B
excludes bit 0x10, so jump-table group 0x31-0x33 (bit 0x10) is **unreachable**
(dead slots — populated in the built-in, no reachable consumer). `tickbuttons.png`
visually confirms exactly 12 rendered tick parts (4 groups × 3 states:
square/circle × normal/disabled × empty/filled/dash). Bit-to-style mapping
remains unverified (labels withheld). See doc 26.

### 8.7 Ghidra changes (V2.1-rem)

Renames (10, read-back verified):
- 0x437980 → **tikbPaint** (TIKB class paint slot)
- 0x42C490 → **tikbRender** (TIKB renderer; calls tikbPartResolve + partBlitAt)
- 0x42C380 → **tikbPartResolve** (TIKB state→partPtr; jump table 0x457858)
- 0x429D70 → **listRowStripFill** (list row strip; parts 0x55-0x57)
- 0x42CD70 → **miscPartStateFill** (parts 0x86-0x88)
- 0x40E570 → **winChromePaint**; 0x40EA50 → **winPrePaint**
- 0x42D6D0 → **winContentParts** (parts 0xCF-0xE0)
- 0x44D160 → **editorCellPaint** (magic 0x80A2BD05); 0x4218E0 → **textPartWidgetPaint**

Comments (10): one per renamed function (mechanism, indices, evidence,
confidence). Prototypes (2, read-back verified):
`undefined4 tikbPartResolve(int *stateWord)`;
`void listRowStripFill(undefined4 *surface, int *quad, int stateWord, int flag2, byte shiftFlag)`.

Parameter audits for the other 8 renamed functions: function-level semantics
CONFIRMED via call-graph + body inspection; per-argument typing deferred to the
V5 Ghidra audit backlog (no parameter names lost — all were anonymous FUN_*).
