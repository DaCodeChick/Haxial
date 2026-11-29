# 25 — S2 V3: lifecycle, ownership, and framework closure

**Batch:** S2 / Batch V / V3 (validation & closure)
**Date:** 2026-11-27
**Status:** COMPLETE (scoped closure — see §7 for explicit boundaries)

Scope: verify the editor's object lifecycles (window/document, widget, node
lists, appearance) and the ownership model to the level S3 (Rust
reimplementation) needs for correct architecture input (owner-approved
D7–D11 / researcher proposals D12–D16 in
docs/architecture/rust-workspace.md; numbering reconciled in S3.0). NOT an
exhaustive re-audit of every function (owner directive: no exhaustive RE of
unrelated application functionality required before S3).

## 1. Editor window lifecycle (CONFIRMED — 6-window census + bodies)

- **windowAlloc (0x408ED0, was FUN_00408ed0)**: `(name4cc, size,
  instanceTable*, count, flag, parent)` — allocates one editor window from its
  VWIN payload + instance table (C3 model: %VUU window tree). Caller census:
  **exactly 6** = the six VWIN windows — doku (docCreate 0x401000, "doku"
  FourCC + table 0x45F048 × 19, body-verified), prvw (0x401E30), and
  efik/emik/epxm/esik (the 4 remaining callers 0x405B00/0x407AD0/0x404EC0/
  0x406F40). The 6-window count matches the 6 VWIN payloads (C3) — CONFIRMED.
- **docCreate (0x401000)**: windowAlloc("doku", 0x1C0, dokuInstTable, 19, 0,
  name) → register callback (0x40B000 with 0x401300) → init sub-widgets
  (incl. LSTS via 0x4065A0, doc 19) → further setup (0x411290, 0x403F80,
  0x4049E0, 0x4056B0 — doc-model init chain).
- **windowCtor**: called from widgetAllocInit (windows are widgets — WIND is
  one of the 21 classes, doc 18), popupMenuShow, and the popup show/hide
  pair (0x451790/0x4517F0). Its auto-inferred COM signature (LPDROPTARGET/
  IDropTarget) is a Ghidra artifact of OLE IAT proximity — the real signature
  is Haxial (window, params). [Note: windowCtor's prototype is a known
  V5-audit item — corrected signature deferred until full body read.]
- **Window object list**: head 0x466350 (linked via node+0x00; hwnd at
  node+0xC — C3). Readers verified this batch: winMetricsResync (0x40F224) +
  0x40B498/0x40D5F6/0x40D678 (window management helpers). Insertion/removal
  goes through the generic node list utilities (§3) — the list head itself
  has no direct WRITE xrefs in the scanned set (PROBABLE: managed via the
  pop/push helpers with the head address passed as an argument).

## 2. Widget lifecycle (CONFIRMED — established sessions + V3 additions)

- **Instantiate:** VWIN payload → instance table → widgetInstantiate (class,
  rect, payload) → class ctor fills widgetBase (56B) + class tail → KNTR
  parent owns child array (child ptrs at widget+0x38, count at +0x3C; KNTR is
  the only class with childCountFn, doc 18).
- **Events/state:** widgetSendMsg (event dispatch), widgetStateSet
  (state word), widgetRefresh (invalidate), widgetHoverState (state bits
  0x02/0x04 — D-late CONFIRMED), paint via class+0x1C slot (B2).
- **Detach:** **docSlotDetach (0x401290, was FUN_00401290)** — indexed
  child-slot detach: arg1 object {+0x44 slot array (≤7), +0x5C bound};
  bounds-checked slot clear + cleanup (0x409230/0x409850/0x411CF0). Callers:
  createDocument, hapLoadEntry, 0x403930. [Mechanics CONFIRMED; slot
  semantics PROBABLE]
- **Destroy:** **nodeDestroy (0x40C270, was FUN_0040c270)** — node subtree
  destroy with handler fan-out (0x414E00/0x40CD10/0x4469A0/0x4471F0/
  0x41BCA0); callers include menuDestroy, popupMenuClose, popup
  show/hide pair, window paths.

## 3. Node list model (CONFIRMED — V3 new)

Two magic-tagged node types and two generic list utilities:

- **nodeListPopDispose (0x408720, was FUN_00408720)**: pops [head]; if
  node magic `[node] == 0x5655D881`, destroys via nodeDestroy(&node+0xC).
  **28 callers** across parse/IO/dialog paths (hapLoadEntry, hapSaveEntry,
  fileDialogCreateOpen/Close, vuuPayloadParse, createDocument, ...) — a
  work/queue list utility, NOT document-specific.
- **nodeNotify (0x40C5C0, was FUN_0040c5c0)**: `(node, msg)` dispatch;
  checks `[node+8] == 0xF0168873` (mismatch → hError log 0x10019, line 0x57,
  file 0x500), then handler fan-out (0x40B360/0x414D80/0x4469A0/0x40CD10/
  0x414E00). **22 lifecycle callers** (appearanceLoadInstall,
  appearanceResetDefault, windowCtor, createDocument, file dialogs,
  hapLoadEntry).
- Magics: 0x5655D881 (queue/parse node, disposed on pop) and 0xF0168873
  (notifiable node). Semantic labels beyond "magic-tagged node" are
  UNKNOWN (no string/resource corroboration) — names withheld accordingly.

## 4. Appearance lifecycle (summary — established in Batch E; references)

- Load: appearanceLoadInstall (0x402FA0) → hapParse (0x402900) →
  hapLoadEntry (0x4036B0) → section map C/D/E/F/G (doc 20 §9) →
  skinInstall (0x428C70) → post-install winMetricsResync (0x40F220) +
  cursorCacheReset (0x41D390).
- Runtime: g_appCurrent (0x466954) / g_appFallback (0x466950); partOff[512]
  @ appearance+0x40; absent-part fallback chain [styleCtx+0x34] (doc 17
  §18.5); 131 vs 512 resolved (512 = fixed capacity, doc 20 §11).
- No new findings this batch (not reopened per owner directive; no
  contradictory evidence).

## 5. Ownership model (CONFIRMED classification)

| Object | Owner | Lifetime |
|---|---|---|
| Appearance (C..G sections) | process-global (g_appCurrent/g_appFallback) | process, swapped by load/reset |
| Widget classes (21) | static .data (class objects) | process |
| Editor windows (6) | app (window list 0x466350 + windowAlloc owners) | process (editor lifetime) |
| Widgets | parent (KNTR child array; window owns root KNTR) | until parent dispose |
| Menus/popups | menuObj (164B) / popup owners; nodeDestroy on close | transient |
| Node-queue nodes | producer (parse/IO paths) via nodeListPopDispose | transient |
| Skin DIBs / preview DIBs | caller (partToSkinDib returns DIB; caller frees) | per preview refresh |
| Fonts (4 embedded + g_appFont) | static .data / process global | process |

**Key S3-relevant facts:**
1. The original uses **process-global ownership** for the active appearance
   (two globals, no context object). Per owner directive (D-late): the modern
   Rust implementation is NOT required to reproduce process-global ownership —
   this is recorded as an architectural input, not a constraint.
2. Windows are **widgets** (WIND class via widgetAllocInit) — one unified
   object model for windows and widgets.
3. Two **magic-tagged node** families with generic pop/notify/destroy
   utilities — the parse/IO pipeline and the UI pipeline share node-list
   plumbing.
4. The editor and the rendered UI share the **same widget engine** (the
   editor's own chrome is skinned by the appearance under edit — live
   re-skinning via skinApply + winMetricsResync).

## 6. E3 backlog triage (from doc 20 §13)

| Item | Status after V3 |
|---|---|
| gStyleStrA/B | RESOLVED earlier (gInkF/gInkF2, inkNameLookup results) |
| gOncePtr | OPEN — one-shot init pointer table @0x47B324; not S3-critical (init bookkeeping); classified nonblocking, deferred |
| 0x40F220 / 0x41D390 | RESOLVED earlier (winMetricsResync / cursorCacheReset) |
| 0x401000 / 0x401290 | RESOLVED (docCreate / docSlotDetach — §1/§2) |
| 0x408720 (doc dtor adjacency) | RESOLVED (nodeListPopDispose — generic, §3) |
| 0x40C5C0 (notify) | RESOLVED (nodeNotify — §3) |
| hapParse full decode (doc-model side) | OPEN — editor document model (resource tree) beyond the section map; nonblocking for S3 (file format side is complete, docs 04/20); deferred |
| 26 g_appCurrent consumer-site matrix | SUPERSEDED — doc 24 §8 coverage (115 code-referenced indices, 110/142 verified) covers the consumer identities at higher precision |
| Blob B runtime layout / TSLC assembly | OPEN — TSLC assembly table 0x466DD4 role partial (Batch E); nonblocking, deferred |
| styleCtx unfilled fields (+0x00..+0x33, +0x70, +0xBE..+0xC7) | OPEN — consumer-site semantics partial (styleCtx 204B structure exists, Batch E); nonblocking, deferred to V5 audit |
| font data block 0x45B7E0 (backlog V2-FDB) | OPEN — font name pstrs + mixed runs; nonblocking, deferred |

## 7. Ghidra changes (V3)

Renames (5, all previously anonymous FUN_*; read-back verified):
0x408ED0 → **windowAlloc**; 0x401290 → **docSlotDetach**; 0x408720 →
**nodeListPopDispose**; 0x40C270 → **nodeDestroy**; 0x40C5C0 → **nodeNotify**.
Comments (5): one per rename (mechanism, magic values, caller census,
confidence). No structures, prototypes, or data changes (roles are
function-level; per-argument typing for the 5 functions deferred to V5 audit
backlog — no parameter names lost, all were anonymous).

## 8. Explicit boundaries (what V3 deliberately does NOT cover)

- windowCtor full body / corrected prototype (V5 audit).
- Per-argument typing of the 5 renamed functions (V5 audit).
- hapParse editor-document-model internals (nonblocking — §6).
- TSLC assembly semantics, gOncePtr, styleCtx unfilled fields, font data
  block (nonblocking — §6).
- Window list insertion site (managed via helpers with the head passed as
  argument; not worth dedicated tracing for S3).
- Provider-vtable globals 0x48D30C–0x48D31C (runtime-filled; dynamic
  analysis only — blocker stands).

## 9. S3 framework closure notes

1. **Single widget engine** (windows ⊂ widgets) — the Rust toolkit should
   model window-as-widget, not two separate hierarchies (matches original).
2. **Appearance = swappable global resource** with part-index directory
   (512 slots) + absent-part fallback — the Rust equivalent can be a
   per-context Arc rather than process-global (D7 input; original's
   process-global is NOT a requirement).
3. **Part rendering contract** (docs 22/24): 142-slot canonical schema,
   1/2/4/8bpp palette pixels, 9-slice with 1:1 corners + repeat/stretched
   edges + sampled-pixel center, ext gradient insets, tiled flag —
   implementation-ready at the structure level (V2.2/V2.3).
4. **Text = two font paths**: legacy bitmap (bmpTextDraw family) + s2-font
   (fontCtxObj + inkBlitCore via bmpInkBlit) — the Rust reimplementation's
   native-compat path must handle the .fnt v2 format (doc 21); modern font
   import is a separate future concern (Batch F boundary preserved).
5. **Node plumbing** (queue pop/notify/destroy with magic tags) is
   original-internal; no obligation to reproduce the magic-tagging in Rust.
