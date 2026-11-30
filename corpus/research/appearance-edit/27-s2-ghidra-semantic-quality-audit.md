# 27 — S2 V5: Ghidra semantic quality audit (part 1)

**Batch:** S2 / Batch V / V5
**Date:** 2026-11-28
**Status:** PART 1 COMPLETE (mutation batch applied + read-back
verified; nineSliceStretchH re-decompile verified clean; remaining
decompiler re-checks nonblocking)

Scope: fix known bad Ghidra state, audit the parameter/local quality of the
V2.1–V3 renamed functions, apply the styleCtx region map, and close the
nine-slice helper typing gap. No new subsystem RE.

## 1. windowCtor (0x40BFA0) — inferred COM signature CORRECTED

Ghidra had auto-inferred `LPDROPTARGET windowCtor(IDropTargetVtbl * ..., ...)`
— a COM method misattribution. Evidence against: the body allocates a 0x120
(288B) zeroed object (memAllocZeroed), seeds default fields
(+0x68=0x32, +0x6A=0x32, +0x6C=0xFA0, +0x6E=0xFA0, +0x70=2 — PROBABLE
default geometry/ID), calls 0x40B9C0(initBuf, arg3, arg5), stores the
`outerObj` back-pointer at result+0x48, and returns result. The call site
(widgetAllocInit 0x408670, 0x4086AE) passes (alloc, 28B init record, a3, a4,
a5) and stores the return at [alloc+0xC]. arg4 is NEVER read in the build
(reserved).

New prototype (read-back verified):
`void * windowCtor(void * outerObj, void * initBuf, void * arg3, undefined4 arg4, void * arg5)`

## 2. dibSamplePixel (0x4444A0) — full decode + typing

Argument order CORRECTED to **(dib, x, y)** (prologue register analysis +
guard + address math): bounds `x < dib->w`, `y < dib->h`; pixel address =
`dib->pixels + y*dib->stride + x*bpp/8`. Bpp dispatch table **0x45A160**
(idx = bpp−1, 32 entries): 32bpp raw; 16bpp bswap16 + 555→888 via LUTs
0x479B48/0x479BC8/0x479C48; 8/4/2/1bpp palette index with
`index >= palCount → 0` (transparent/invalid); 1bpp MSB-first. Return =
native colour dword (0x00BBGGRR) or 0.

Prototype (read-back verified): `uint dibSamplePixel(hapBitmapObj * dib, uint x, uint y)`

**hapBitmapObj field application** (rename_structure_field, read-back
verified in re-decompilation — `dib->bpp/palCount/palette` render):
f8→`bpp` (+0x08), f10→`palCount` (+0x10), f1c→`palette` (+0x1C). Existing
typed fields `w/h/stride/pixels` (+0/+4/+0xC/+0x18) confirmed compatible
(bmpGetWH w/h + magic@+0x44 cross-check). The descriptor IS hapBitmapObj
(72B, magic 0xF4DA120B @+0x44).

## 3. nineSliceStretchH/V (0x4291B0/0x4292B0) — mechanism verified, names KEPT

Body comparison (43 instructions each, exact twin with mirrored axes):

- **nineSliceStretchH (0x4291B0)** — column source: loop i over
  rowCount: `color = dibSamplePixel(srcDib, srcX, y0+i)` then
  `hlineAlpha(surface, hlineX0, y0+i, hlineX1, color)`. Stretches a
  1-column × N source strip to (hlineX1−hlineX0) × N (one sampled pixel per
  dst row).
- **nineSliceStretchV (0x4292B0)** — row source: loop i over colCount:
  `color = dibSamplePixel(srcDib, x0+i, srcY)` then
  `vlineAlpha(surface, y0+i, vlineY1, vlineX, color)`. Stretches an N × 1
  source strip to N × (vlineY1−y0) (one sampled pixel per dst column).

The S1 names encode the **line-primitive convention** (H uses hlineAlpha, V
uses vlineAlpha) — confirmed consistent with the bodies; names kept.
Doc 22 §9.6's "name deferred" note superseded: the names predate V2.3 and
are mechanism-verified now.

Prototypes (read-back verified):
`void nineSliceStretchH(hapBitmapObj * surface, uint hlineX0, uint dstY0, uint hlineX1, hapBitmapObj * srcDib, uint srcX, uint srcY0, uint rowCount)`
`void nineSliceStretchV(hapBitmapObj * surface, uint dstX0, uint vlineY1, uint vlineX, hapBitmapObj * srcDib, uint srcX0, uint srcY, uint colCount)`
(nineSliceStretchV previously carried a generic `int param_1..8` prototype —
regression fixed.) Call-site region mapping (which edge/center region uses
which helper) remains PARTIALLY derived per doc 22 §9.6 — left nonblocking.

## 4. styleCtx region map (0x46691C, 204B) — consumer census

Method: exhaustive raw-.text scan for all LE immediate encodings of
0x46691C+disp (disp 0..0xCC), each hit mapped to its containing function.
**Note:** +0xCC hits (0x4669E8, FUN_0044AD20/0x44AD80) are OUTSIDE the
204B region — separate adjacent global, not a styleCtx field.

| Offset | Addr | Consumer functions (verified) | Identity | Status |
|---|---|---|---|---|
| +0x00 | 0x46691C | 36 sites: skinInstall (writes address as pointer target), labelMarkerDraw, boxRender, styleColorGet, bmpSetMetrics, listRowStripFill, widgetBaseFill, … | `styleCtx` — the 204B style-context object base (passed as pointer; fields accessed at offset) | **Named (new)** |
| +0x04/08/0C | 0x466920-28 | FUN_00434650/00434780/004347F0 | unknown record fields | deferred (consumer map) |
| +0x10/14 | 0x46692C-30 | FUN_0043BB90/0043BBE0 | unknown | deferred |
| +0x18/1C | 0x466934-38 | FUN_0041BD30/0041BF50/0041C2B0 | unknown | deferred |
| +0x20/24/29 | 0x46693C-45 | FUN_0043BB10/0043BB70 (+0x29 byte access) | unknown | deferred |
| +0x28/2C | 0x466944-48 | FUN_0040B4B0/0040B590 (window cluster), mainMessageLoop, FUN_0043BB00 | unknown (window manager state PROBABLE) | deferred |
| +0x34 | 0x466950 | skinInstall (write) | g_appFallback | already correct |
| +0x38 | 0x466954 | 26 sites: ALL paint functions (sldrRender, mbar*, bpmnRender, bmpRowText, boxRender, …) | g_appCurrent | already correct |
| +0x3C | 0x466958 | skinInstall (write of EAX) | unknown | deferred |
| +0x44 | 0x466960 | styleColorGet (read) | colour lookup state (PROBABLE) | deferred |
| +0x48/4C | 0x466964/68 | inkSlotDraw | gIkonSec / gIkonSecSize | already correct |
| +0x50/54 | 0x46696C/70 | inkNameLookup | gInkFSec / gInkFSize | already correct |
| +0x68/6C | 0x466984/88 | FUN_00445530 | unknown | deferred |
| +0x70 | 0x46698C | fontSelect (read), skinInstall (write) | g_appFont | already correct |
| +0x74 | 0x466990 | fontSelect (byte read), skinInstall (write) | font companion (byte-width value) | deferred |
| +0x75/76 | 0x466991/92 | scaleQuad cluster (byte reads) | gScaleNum / gScaleDen | already correct |
| +0x78/7A | 0x466994/96 | FUN_0042E9C0 / FUN_0042B0F0 | unknown | deferred |
| +0x7C/8E | 0x466998/AE | bpmnRender | BPMN state fields | deferred |
| +0x94/96 | 0x4669B0/B2 | labelMarkerDraw, FUN_00449E70 | unknown | deferred |
| +0xB8/BA | 0x4669D4/D6 | tikbRender | TIKB state fields | deferred |
| +0xC0/C4/C8 | 0x4669DC-E4 | FUN_0040B590/0040D460/0040EB50 (reads), earlyInit (writes) | window-manager tail state | deferred |

### Incident (mutation discipline)

The first naming pass used the MCP `rename_label` responses' old-name
reports to catch that 6 addresses already carried established S2 names:
g_appCurrent (0x466954), g_appFallback (0x466950), gIkonSec (0x466964),
gIkonSecSize (0x466968), gInkFSec (0x46696C), gInkFSize (0x466970). The
rename pass had momentarily written stale R0-A.2-era names (gStyleRec/
gStyleDef/gInkTbl/gInkCount/gInkNameTbl/gInkNameCount); **all 6 were
restored and verified in the same session**. Lesson recorded: always check
the old-name field of rename responses before accepting a rename; the
pre-rename probe for this region was skipped because the MCP disassembly
tool renders raw addresses regardless of symbol state (verified against
known-named gMainWindow).

## 5. Parameter/local audit — V2.1–V3 renamed functions (16)

Per-function completion gate applied. Result: **7 changed & verified,
3 already correct, 6 deferred** (each with recorded reason).

| Function | Params audited | Outcome |
|---|---|---|
| listRowStripFill | 5 | already correct (V2.1-rem prototype stands) |
| tikbPartResolve | 1 | already correct |
| windowAlloc | 6 | already correct |
| miscPartStateFill | 3 | **changed**: stateWord identified (doc 24 §8.1 "[arg2]"); arg1/arg3 neutral + deferred |
| nodeDestroy | 1 | **changed**: `node` (doc 25 §3: nodeDestroy(&node+0xC) call form) |
| nodeListPopDispose | 1 | **changed**: `head` (pops [head]; magic 0x5655D881 check) |
| nodeNotify | 2 | **changed**: `node, msg` ([node+8]==0xF0168873 check) |
| tikbRender | 3 | **changed**: arg3 = stateWord (code-verified pass-through to tikbPartResolve); arg1/arg2 deferred (partBlitAt flow, identities unresolved) |
| tikbPaint | 2 | **changed**: arg1 type corrected int→int* and named `widget` (reads [widget+0x36]/[+0x3C] within 56B widgetBase); arg2 deferred |
| winChromePaint | 5 | **changed**: auto-inferred HWND/HDC types REMOVED (call site passes pointers to stack structures, not handles); arg5 = winObj (PROBABLE, from winPrePaint dispatch arg1); arg1-4 neutral |
| winPrePaint | 2 | deferred — arg1 = window widget PROBABLE (paint dispatch), call site not re-verified this batch |
| winContentParts | 3 | deferred — arg3 = object pointer (uses [arg3+0x10]); object identity unresolved |
| editorCellPaint | 3 | deferred — arg1 null-checked object pointer; identity unresolved |
| textPartWidgetPaint | 6 | deferred — arg2 integer range-checked (value−1 ≤ 6, PROBABLE index); rest unresolved |
| labelMarkerDraw | 3 | deferred — arg3 = pointer-to-partPtr PROBABLE ([arg3] deref); full identities unresolved |
| docSlotDetach | 2 | deferred — roles in doc 25 §1/§2; per-arg typing not re-derived this batch |

Local variables: not re-audited beyond prototype-level evidence (the V2.1–V3
batches applied the function-level semantics; decompiler-local naming for
these small functions was never claimed as complete — classified
**deferred**, nonblocking for S3).

## 6. V5 part-1 totals

- Prototypes changed & read-back verified: **11** (dibSamplePixel,
  nineSliceStretchH, nineSliceStretchV, windowCtor, nodeDestroy,
  nodeListPopDispose, nodeNotify, miscPartStateFill, tikbRender, tikbPaint,
  winChromePaint)
- Structure field renames: **3** (hapBitmapObj bpp/palCount/palette)
- Data symbols: **1 new** (styleCtx), **6 restored after same-session
  regression** (net zero)
- Comments: **11** (4 set, 7 appended with parameter mapping)
- Incidents: 1 (styleCtx rename overwrote established names — caught via
  response old-name field, fully restored, verified)

## 7. Deferred / open (carried to V6/final)

- nineSliceStretchH re-decompilation regression check: **DONE** (full body
  verified — both cursors advance in lockstep, guard + sample + hline calls
  match the byte-level analysis; all 8 parameter names render).
  nineSliceStretchV re-decompile still pending in the decompiler queue —
  nonblocking (exact twin of H verified by disassembly comparison;
  prototype read back). windowCtor decompile pending similarly.
- styleCtx unknown offsets (17 addresses, §4 deferred rows)
- winPrePaint / winContentParts / editorCellPaint / textPartWidgetPaint /
  labelMarkerDraw / docSlotDetach parameter identities
- TSLC assembly table 0x466DD4 (Batch E partial)
- font data block 0x45B7E0 (V2-FDB backlog)
- hapParse doc-model internals (doc 25 §6)
- gOncePtr (R0 backlog — role check only, if cheap)
