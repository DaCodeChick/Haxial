# 23 — S2 evidence closure and implementation readiness (FINAL)

**Batch:** S2 / Batch V (final)
**Date:** 2026-11-28
**Status:** COMPLETE — S2 closure document

This is the S2 verdict document. It reconciles every open question raised
across S2 (batches A1–G, D-late, E, F, V) into a final classified state and
assesses implementation readiness for S3 (the Rust reimplementation). It is
the authoritative closure record; per-batch documents retain the detailed
evidence.

## 1. S2 scope recap (owner-approved)

Understand AppearanceEdit.exe (Haxial 1.400) well enough to reimplement the
Haxial skinnable UI toolkit in Rust: architecture, string/FourCC
representations, `.hap` v1/v2 file format, part/skin resource model, widget
model + state semantics, font/text pipeline, rendering pipeline,
appearance lifecycle. Explicitly NOT in scope: Rust implementation, final
modern `.hap` format design, exhaustive RE of unrelated application
functionality (owner directive), pixel-perfect equivalence claims.

## 2. Evidence closure matrix (all S2 questions, final state)

| # | Question / open item | Final state | Evidence |
|---|---|---|---|
| 1 | %REZ registry + 21 widget classes + class registry layout | **CLOSED (CONFIRMED)** | docs 17/18 (A1–A3); class registry 196B, KNTR-only childCountFn |
| 2 | Widget record model (%VUU 40B fixed + payload + children) | **CLOSED (CONFIRMED)** | doc 17 §3; 6/6 windows walk EXACT (209 records) |
| 3 | FourCC three-representation convention | **CLOSED (CONFIRMED)** | doc 02 + doc 17 (raw bytes / ASCII spelling / LE32 value) |
| 4 | CLST/LSTS + all remaining FourCC pairs | **CLOSED** | doc 17 (A3+B): TSLC=CLST class tag, etc. |
| 5 | %MNU full format + lifecycle | **CLOSED (CONFIRMED)** | doc 17 §8; corpus walk EXACT; 33 renames, 9 prototypes |
| 6 | BPMN payload + mapping | **CLOSED (CONFIRMED)** | doc 17; 9 part indices |
| 7 | menuObj (164B) + mbarSubObj (192B) + mbar slots | **CLOSED (CONFIRMED)** | docs 17/18; 0x101/0x102 + 0x105/0x106 + 0xFF/0x100 |
| 8 | HAP v1/v2 section map (A–G) + C-blob part format | **CLOSED (CONFIRMED)** | docs 04/20; partRecord32 full 32B layout code-CONFIRMED (V2.2) |
| 9 | partRecord32 residuals (G-1..G-8) | **CLOSED** | doc 22 §9.5 (V2.2): G-7/G-3/G-1/G-6/G-8 resolved, G-2 deferred (role confirmed) |
| 10 | Part-index → widget/state map (G-4) | **PARTIAL (owner directive, FINAL)** | doc 24 §8: 115 code-referenced, **110/142 verified (77%)**, 32 classified nonblocking with per-group evidence; every S3-initial widget has ≥1 verified part + verified fallback |
| 11 | TIKB 18-state jump table + reachability | **CLOSED (CONFIRMED)** | doc 24 §8.2; V4: 12 visible parts, 0x31-0x33 dead slots (mask 0x3B) |
| 12 | 9-slice rendering arithmetic (V2.3) | **CLOSED (structure CONFIRMED)** | doc 22 §9.6: corners 1:1+alpha, edges repeat/stretch, center stretch/solid-fill; degenerate-size per-region rects PARTIALLY derived — **nonblocking** (region topology + mode selection sufficient) |
| 13 | Stretch helpers (nineSliceStretchH/V) | **CLOSED (CONFIRMED)** | doc 27 §3 (V5): column-source hline / row-source vline fillers; prototypes applied |
| 14 | dibSamplePixel + hapBitmapObj descriptor | **CLOSED (CONFIRMED)** | doc 27 §2 (V5): (dib,x,y), bpp dispatch 0x45A160, fields bpp/palCount/palette applied |
| 15 | SLDR geometry + state bits | **CLOSED except render term** | docs 19/20: geometry CONFIRMED; state bits 0x02/0x04 = widgetHoverState; **render term max/value code-CONFIRMED but contradicted by v1 screenshot** — **PRESERVED runtime-unverified (owner directive)**; SLDR thumb-position formula NOT implementation-ready |
| 16 | Scrollbar (sbar) binding + geometry | **CLOSED (CONFIRMED)** | docs 19/20: sbarBindObj 76B, bound object, scaleQuad, 165-check validation |
| 17 | Menu bar (MBAR) mechanism + title painters | **CLOSED (CONFIRMED)** | docs 18/22; fill fallback for empty 0x101/0x102 |
| 18 | Appearance object = C section; 131-vs-512 | **CLOSED (CONFIRMED)** | doc 20: 512 = fixed capacity; two-object model (reconciliation) |
| 19 | D colours / E icons / F inks / G cursors | **CLOSED (CONFIRMED)** | doc 20: [00][RR][GG][BB] no bswap; 35 %IKN; 24 named inks; 19 %MSI; gInkF2=NULL for built-in |
| 20 | Appearance lifecycle (install/resync/reset) | **CLOSED (CONFIRMED)** | docs 20/25; winMetricsResync + cursorCacheReset post-install |
| 21 | Font pipeline (.fnt v2, 4 embedded, UTF-8, metrics) | **CLOSED (CONFIRMED)** | doc 21 fully reconciled; 11/11 corpus fonts parse |
| 22 | Font pipeline residuals (F-1..F-8) | **CLOSED** | doc 21 §reconciliation (V1): F-1 negative, F-2 major correction, F-3 correction, F-4/5/6/8 resolved |
| 23 | C-blob rendering pipeline (Batch G) | **CLOSED (CONFIRMED)** | doc 22: field0 clear colour, field2 margins, ext block, tiled flag, DIB surface magic, 25bpp DIB mode, mbar painters, editor-never-modifies |
| 24 | Lifecycle / ownership / framework (V3) | **CLOSED (CONFIRMED)** | doc 25: 6-window census, node-list model (two magics), ownership table |
| 25 | Screenshot/behavioral validation (V4) | **CLOSED** | doc 26: 16-claim matrix — CONFIRMED/consistent; SLDR anomaly preserved |
| 26 | Ghidra semantic quality (V5) | **CLOSED (part 1)** | doc 27: 11 prototypes + 3 struct fields + 1 symbol + 11 comments verified; windowCtor COM misattribution corrected; parameter audit 16 fns (7 changed / 3 correct / 6 deferred nonblocking) |
| 27 | styleCtx region (204B) | **PARTIAL (nonblocking)** | doc 27 §4: consumer census for all offsets; 9 offsets with established identities; 17 deferred (consumer map recorded) |
| 28 | +0x34 pointer/count discrepancy | **PRESERVED OPEN (owner directive)** | reconciliation: two-object model confirmed; discrepancy not prematurely resolved |
| 29 | TSLC assembly table 0x466DD4 (84 ptrs) | **CLOSED as nonblocking** | role CONFIRMED = runtime assembly of the second built-in (Evil Chiaroscuro) from fragment storage; concatenation algorithm deferred — S3 does not need to reproduce it (both built-ins exist as static data; owner directive: no single-appearance optimization) |
| 30 | gOncePtr / font data block 0x45B7E0 | **CLOSED** | gOncePtr = g_appFont (Batch F, doc 07 #6; both addresses carry established names, verified); 0x45B7E0 = embedded font-name pstrs (static data, nonblocking) |
| 31 | hapParse doc-model internals | **OPEN (out of S3-rendering scope)** | doc 25 §6: editor document model beyond the section map; file-format side complete (docs 04/20) |
| 32 | windowCtor full body semantics | **PARTIAL (nonblocking)** | doc 27 §1: 288B object allocation + back-pointer + callers CONFIRMED; field semantics beyond defaults deferred |

**Summary: 25 CLOSED, 4 PARTIAL (all nonblocking, evidence-recorded),
2 PRESERVED OPEN (owner directives), 1 OPEN (explicitly out of scope).**
No S2-scope question remains unresolved without an explicit, evidenced
classification.

## 3. Implementation readiness for S3 (initial scope: editor UI
widget rendering + HAP compat)

### READY (code-verified models available)

- **HAP v1/v2 parsing** (sections A–G, endianness rules, colour encoding) — docs 04/20
- **C-blob part model** — full 32B partRecord32, bpp ∈ {1,2,4,8}, tiled flag, ext block (12B), modeWord, palette ordering — docs 22/24
- **9-slice rendering** — corner 1:1 + alpha, edge repeat (tiled) / single-pixel-source stretch, center stretch / single-pixel solid fill, gradient fill pass, colour fallback — doc 22 §9.6, doc 27 §3
- **Part→widget/state map** — 110/142 slots with verified consumers (77%), per-class state semantics, 32 remaining slots nonblocking — doc 24 §8
- **Widget model** — 21 classes, registry layout, class+0x1C paint dispatch, KNTR child arrays, state words — docs 18/19/24
- **Window model** — %VUU record tree (6 windows, 209 records), window creation pipeline, chrome/content parts — docs 17/18/19/25
- **Menus** — %MNU full format + lifecycle + MBAR mechanism — doc 17 §8/18
- **Scrollbars** — bound object 76B, geometry, scaleQuad, part families (arrows PROBABLE) — docs 19/20
- **Fonts/text** — .fnt v2 (64B header, faces, 16B row records), UTF-8, metrics derivation, ink blitting, 4 embedded fonts — doc 21
- **Appearance lifecycle** — install sequence, invalidation protocol inputs (D10) — docs 20/25
- **Inks/icons/cursors** — D/E/F/G sections, named pools, gIkonSec/gInkF(g2) — doc 20

### NOT READY (explicit blockers)

- **SLDR thumb-position render formula** — render term code-CONFIRMED as
  max/value but contradicted by the v1 screenshot (mid-track thumb).
  Preserved runtime-unverified per owner directive. Resolution path: runtime
  capture of the original or a second build. Everything else in the SLDR
  model IS ready. **No other subsystem is blocked.**

### PARTIAL (ready for initial scope; residual documented)

- 9-slice degenerate-size per-region rects (structure + mode selection ready)
- styleCtx 17 unknown offsets (consumer map recorded; identities deferred)
- V5-deferred parameter identities (doc 27 §7) — rendering behavior models
  are unaffected (function-level semantics all CONFIRMED)

## 4. V6 corpus & documentation reconciliation (final)

All validation tooling re-run after every correction (2026-11-28):

| Tool | Result |
|---|---|
| cstat.py (C-blob header model) | no layout issues; 4243 parts, bpp {1:913, 2:972, 4:684, 8:1674}, ext 18 |
| geo_check.py (window geometry) | ALL OK (table end 0x45F664, inst table 29 entries) |
| sbar_check.py (scrollbar model) | ALL OK (165 checks) |
| part_sets.py (exact set reconciliation) | 40 themed files (38 with C — the 2 E-only match doc 08), union 142, **115 code-referenced, 110/142 verified, 32 unverified, 5 referenced-unpopulated** — JSON persisted |
| vuu_walk.py (6 windows) | ALL EXACT: doku 30, efik 17, emik 19, epxm 42, esik 15, prvw 86 = 209 records |
| mnu_walk.py (%MNU corpus) | walk EXACT (leftover=0) |
| hap_inventory.py | 111/111 .hap (40 themed + 71 color-only) + 11/11 .fnt parse |
| part_map.py / field2.py / fnt_inspect.py | consistent with docs 22/24/21 |

Corpus model final: 111 .hap = 40 themed (top level; 38 with C, 2 E-only) +
71 color-only (subfolder; header + A + D only). Built-in blob: v2, 0x112A0
bytes @0x4683D4, 142 populated slots, scale 1:1.

## 5. Documentation index (S2 final)

| Doc | Content |
|---|---|
| 17 | FourCC records + %MNU + window payloads (A1–B2, C3) |
| 18 | Object registry & dispatch (classes, menus, mbar) |
| 19 | Widget geometry (SLDR, sbar, window chrome) |
| 20 | Appearance lifecycle & resources (sections, install) |
| 21 | Font & text pipeline (fully reconciled) |
| 22 | C-blob rendering pipeline (Batches G, V2.2 §9.5, V2.3 §9.6) |
| 24 | Part map & widget states (V2.1-rem §8 final + V4) |
| 25 | Lifecycle/ownership/framework (V3) |
| 26 | Screenshot & behavioral validation (V4) |
| 27 | Ghidra semantic quality audit (V5 part 1) |
| 00/06/07/08 | Overview / symbol ledger / open questions (final) / corpus inventory |
| docs/architecture/rust-workspace.md | D1–D6 approved + D7–D11 owner directions (S3.0) + D12–D16 researcher proposals (V7, renumbered) |

## 6. Verdict

**S2 is COMPLETE.** Every planned batch (A1, A2, A3, B, C3, B2, C1, D,
D-late, E, F, G, V1, V2.1, V2.1-rem, V2.2, V2.3, V3, V4, V5-p1, V6, V7) is
done and committed; every S2-scope question is CLOSED or carries an explicit
evidence-based classification (PARTIAL nonblocking / PRESERVED per owner
directive / OPEN out-of-scope); the implementation surface for S3's initial
scope is ready except the single documented SLDR thumb-term blocker; Ghidra
is saved with all V5 mutations verified; the corpus and documentation are
reconciled and all validation tooling passes.

Carried into S3 (not blockers): D12–D16 owner review (the V7 drafts,
renumbered in S3.0 after the owner's D7–D11 directions were restored);
SLDR runtime capture
when possible; V5 part-2 decompiler re-checks (nonblocking); styleCtx
unknown-offset identities (if a consumer matters).
