# 26 — S2 V4: screenshot and behavioral validation

**Batch:** S2 / Batch V / V4
**Date:** 2026-11-27
**Status:** COMPLETE (read-only validation; no new disassembly)

Scope: cross-check the S2 model (part map doc 24, TIKB state table, PRGS
payload, 9-slice, MBAR/%MNU, SLDR anomaly) against the committed screenshot
corpus (`refs/screenshots/appearance-edit/`, doc 10). Every claim below is
either CONFIRMED by visual evidence or explicitly classified as not
contradicted / not resolvable from screenshots.

## 1. Validation matrix

| S2 model claim | Screenshot evidence | Status |
|---|---|---|
| TIKB: 4 reachable groups × 3 states = 12 parts (0x29-0x2B, 0x2D-0x2F, 0x35-0x37, 0x3D-0x3F) | `tickbuttons.png`: square + circle (mutex) styles × Normal/Disabled × 3 visual states (empty, check/dot, dash) = exactly 12 rendered parts | **CONFIRMED** (visual count + state structure match the jump-table reachability analysis) |
| TIKB group 0x31-0x33 unreachable in this build | state mask 0x3B excludes bit 0x10 → table indices 16-31 and 48+ pattern unreachable; no 5th/6th style visible in `tickbuttons.png` | **CONFIRMED (code) + consistent** — 0x31-0x33 classified as dead slots (populated in built-in, no reachable consumer) |
| TIKB style/enable bit assignment (which group = square vs circle, enabled vs disabled) | screenshot shows 2 styles × 2 enable states but no per-bit mapping is observable | PROBABLE structure, **bit-to-style mapping unverified** (labels withheld) |
| PRGS payload = 2× float64BE (progress/max), fill = track × (progress/max) | `misc.png`: "50" label + red fill covering ~50% of the track | **CONFIRMED (visual)** — consistent with progress=50/max=100; the fill is the fill part (0x60) at 50% width |
| SLDR 4 styles × 2 orientations (square/arrow thumbs, normal/disabled) | `sliders.png`: 4 vertical + 4 horizontal sliders (square thumb normal/disabled, arrow thumb normal/disabled) | **CONFIRMED (visual)** — matches SLDR part family 0x6E-0x84 layout |
| SLDR render-term anomaly (max/value code-CONFIRMED vs v1 mid-track screenshot) | `sliders.png` (built-in): ALL thumbs at 50% — consistent with EITHER term (value/max = max/value at 0.5); does not contradict the preserved anomaly | **PRESERVED as runtime-unverified** (owner directive). The v1 (BeOS) capture remains the only contradictory evidence; no new data either way |
| MBAR title bg parts 0x101/0x102 EMPTY in built-in → fill fallback | `menu.png`, `tickbuttons.png`, all ui-*.png: menu-bar tabs rendered with a flat dark-red fill (no tile texture) | **CONFIRMED** — fill fallback behavior (mbarTitleBackground fill path) matches |
| MBAR content tiles 0x105/0x106 | tab active/inactive states visible (dark vs lighter red) | consistent (PROBABLE — tile vs fill distinction not resolvable at this resolution) |
| %MNU item types (normal / disabled / icon / ticked / accelerator / separator) | `menu.png`: all six visible (First/Second + ^X, Disabled, Item With Icon, Disabled With Icon, ✓ Ticked, separator) | **CONFIRMED** — matches B2 %MNU item flags model |
| Menu text: truncation (ellipsis) + multi-line wrap | `popupmenu.png`: "Ubermensch's Adore..." (ellipsis) + "Purple Icicles And Pink Kumquats" (2-line wrap) | **CONFIRMED (visual)** — consistent with fontFitWidth/fontCtxWidth measurement path (Batch F) |
| LIST rows: striped strip fill (listRowStripFill 0x55-0x57) + row text (bmpRowText 0x21-0x23) | `misc.png`: 2-column list with visibly alternating row striping + header row | **CONFIRMED (visual)** — striping consistent with state-dependent strip parts |
| List scrollbar (sbar 0x92-0x97) with arrow buttons | `misc.png`: horizontal scrollbar under the list (◄ ► + track + thumb); `hscrollbars.png`/`vscrollbars.png` (doc 10): arrowed bars | **CONFIRMED (visual)** — arrows visible; arrow-part consumer function (0x96/0x97/0xA9/0xAA) still code-unverified (PROBABLE parts) — classification unchanged, nonblocking |
| BPMN bitmap buttons (0x49-0x53) | `misc.png`: yellow-glyph button + red STOP octagon button (bitmap content, not text) | **CONFIRMED (visual)** |
| Part 0x01 (widget base fill) empty in built-in | `misc.png`: text box renders on plain black (no base-fill texture); widgets generally on flat backgrounds | **CONSISTENT** (absence of expected texture where the part is empty) |
| 9-slice / nine-patch (caps, 1:1 corners, repeat edges, sampled center) | `app-beos/button-edit-uses-9patch.png` (doc 10): 4-px cap grid overlay on a real button bitmap; `images-edit.png`: grid with caps=0 | **CONFIRMED (visual, doc 10)** — cap semantics match header +0x0C..+0x0F (V2.2/V2.3) |
| Editor is itself a Haxial client (live re-skinning) | `app-builtintheme-blank/` vs `app-beos/`: same application, two appearances (Built-in red/dark vs BeOS gray) | **CONFIRMED (visual, doc 10)** — supports doc 25 §9.1 (single widget engine; editor chrome skinned by the loaded appearance) |
| Ext-block gradient parts (extContentFill; 18 corpus parts, mode 1=H ×2 / 2=V ×16) | no screenshot shows an ext-mode part in the built-in (built-in has 0 ext parts — cstat.py) | **NOT CONTRADICTED** (built-in has no ext parts; corpus-only feature) |

## 2. SLDR anomaly — final V4 statement

- Code (D-late, byte-verified): render term = **max/value** (thumb position
  derived from max/value), press mapping = value/max.
- Screenshot corpus: built-in preview (`sliders.png`) shows 50% thumbs —
  **consistent with either term**; the v1 (BeOS) capture shows a mid-track
  thumb that the code cannot produce for the stored value.
- Status per owner directive: **PRESERVED as runtime-unverified**. No runtime
  client executable is available; a second build or a runtime capture is the
  only resolution path. SLDR geometry remains NOT implementation-ready for
  the thumb-position formula specifically (everything else in the SLDR model
  is implementation-ready).

## 3. No-pixel-perfect claim

Per owner directive: this validation establishes **structural/behavioral
consistency** (widget inventory, state counts, part roles, fallback
behavior), NOT pixel-perfect rendering equivalence. No pixel-diff analysis
was performed; screenshot resolution and the absence of a runtime client
make per-pixel claims impossible from this corpus.

## 4. Ghidra changes (V4)

None (read-only validation batch).

## 5. New classifications (carried into final audit)

- TIKB 0x31-0x33: **dead slots** (unreachable state group in this build) —
  upgrade doc 24 §8.6 "no code reference" to "code-unreachable (mask 0x3B
  excludes bit 0x10)".
- TIKB bit-to-style mapping: unverified (labels withheld — doc 24 §8.2
  semantic labels remain PROBABLE).
- sbar arrow parts 0x96/0x97/0xA9/0xAA: visible (screenshots), consumer
  function code-unverified — nonblocking (unchanged).
- Menu text ellipsis/wrap: visually confirmed (Batch F measurement path).
