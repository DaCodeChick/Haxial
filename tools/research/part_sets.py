#!/usr/bin/env python3
"""V2.1-rem: exact part-index SETS for the C-section partOff[512] table.

Machine-readable coverage reconciliation for doc 24 (G-4 PARTIAL).
Outputs JSON with exact index sets (never count-subtraction):
  - builtin_populated
  - per_file_populated   (every corpus file)
  - corpus_union / corpus_intersection_with_builtin
  - builtin_only / corpus_only
  - code_referenced      (evidence table, extended as mappings are recovered)
  - populated_with_verified_consumer / populated_without_verified_consumer
  - referenced_unpopulated (per built-in and per corpus file)

Run:  uv run --project tools/research part_sets.py
      (or: python3 tools/research/part_sets.py)
Output: data/parts/part_sets.json  (printed summary on stdout)
"""
import json
import os
import struct
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
CORPUS = os.path.join(ROOT, "refs", "appearances")
BUILTIN_VA = 0x4683D4
# PE mapping: .data VA 0x45F000 -> raw 0x5DA00 (doc 01, verified)
EXE = "/Users/schala/Downloads/AppearanceEdit.exe"


def bswap32(v):
    return struct.unpack(">I", struct.pack("<I", v))[0]


def d_off(va):
    return 0x5DA00 + (va - 0x45F000)


def c_section(data):
    """Return the C-section bytes of a %HAP file (v1/v2 header per doc 20 §9)."""
    if data[:4] != b"%HAP":
        return None
    ver = struct.unpack_from(">H", data, 4)[0]
    if ver not in (1, 2):
        return None
    coff = bswap32(struct.unpack_from("<I", data, 0x34)[0])
    csize = bswap32(struct.unpack_from("<I", data, 0x38)[0])
    if csize == 0 or coff + csize > len(data) or coff + 0x840 > len(data):
        return None
    return data[coff:coff + csize]


def populated(c):
    partoff = c[0x40:0x40 + 512 * 4]
    out = set()
    for i in range(512):
        off = bswap32(struct.unpack_from("<I", partoff, i * 4)[0])
        if off:
            out.add(i)
    return out


def main():
    # --- built-in ---
    exe = open(EXE, "rb").read()
    bdata = open(os.path.join(CORPUS, "..", "..", "refs", "builtin.hap"), "rb").read() \
        if os.path.exists(os.path.join(CORPUS, "..", "..", "refs", "builtin.hap")) else None
    if bdata is None or bdata[:4] != b"%HAP":
        off, size = d_off(BUILTIN_VA), 0x112A0
        bdata = exe[off:off + size]
    bc = c_section(bdata)
    builtin = populated(bc)

    # --- corpus ---
    per_file = {}
    union = set()
    n_files = 0
    n_no_c = 0
    for p in sorted(os.listdir(CORPUS)):
        if not p.endswith(".hap"):
            continue
        n_files += 1
        data = open(os.path.join(CORPUS, p), "rb").read()
        c = c_section(data)
        if c is None:
            n_no_c += 1
            continue
        s = populated(c)
        per_file[p] = sorted(s)
        union |= s

    # --- code-referenced indices (evidence table; extended in V2.1-rem) ---
    # Each entry: index -> (consumer function, evidence). Constants only for
    # now; data-driven indices are added here as each family is recovered,
    # with the trace (producer field / table) recorded.
    code_ref = {
        # SLDR (sldrRender 0x42B820 / sldrPartLookup 0x42BD00) — doc 24 §2.1
        0x6E: "sldrRender (H track seg, case C)", 0x6F: "sldrRender (H track seg, case B)",
        0x70: "sldrRender (H track seg, case A)",
        0x72: "sldrPartLookup (H thumb unpressed)", 0x73: "sldrRender (H thumb B)",
        0x74: "sldrRender (H thumb A)",
        0x76: "sldrPartLookup (H thumb pressed)", 0x77: "sldrRender (H thumb pressed var)",
        0x78: "sldrRender (H thumb pressed var)",
        0x7A: "sldrRender (V track seg)", 0x7B: "sldrRender (V track seg var)",
        0x7C: "sldrRender (V track seg var)",
        0x7E: "sldrPartLookup (V thumb unpressed)", 0x7F: "sldrRender (V thumb var)",
        0x80: "sldrRender (V thumb var)",
        0x82: "sldrPartLookup (V thumb pressed)", 0x83: "sldrRender (V thumb pressed var)",
        0x84: "sldrRender (V thumb pressed var)",
        # scrollbar (doc 20 §12; sbarMethPaint 0x4016A0 -> labelMarkerDraw 0x41E8A0 — V2.1-rem base-verified via [styleCtx+0x38]=g_appCurrent)
        0x92: "labelMarkerDraw (hSbar track; [app+0x288]=146)", 0x93: "labelMarkerDraw (hSbar thumb; [app+0x28C])",
        0x94: "labelMarkerDraw (hSbar thumb var; [app+0x290])", 0x95: "labelMarkerDraw (hSbar filler; [app+0x294])",
        0x96: "sbar (hSbar arrow; doc 20 §12, PROBABLE — not in labelMarkerDraw body)",
        0x97: "sbar (hSbar arrow var; doc 20 §12, PROBABLE — not in labelMarkerDraw body)",
        0xA5: "labelMarkerDraw (vSbar track; [app+0x2D4])", 0xA6: "labelMarkerDraw (vSbar thumb; [app+0x2D8])",
        0xA7: "labelMarkerDraw (vSbar thumb var; [app+0x2DC])", 0xA8: "labelMarkerDraw (vSbar filler; [app+0x2E0])",
        0xA9: "sbar (vSbar arrow; doc 20 §12, PROBABLE — not in labelMarkerDraw body)",
        0xAA: "sbar (vSbar arrow var; doc 20 §12, PROBABLE — not in labelMarkerDraw body)",
        # labelMarkerDraw list/row + cell-marker families (V2.1-rem: base-verified [styleCtx+0x38]=g_appCurrent)
        0x9C: "labelMarkerDraw (list/row family A; [app+0x2B0])", 0x9D: "labelMarkerDraw (list/row A var; [app+0x2B4])",
        0x9E: "labelMarkerDraw (list/row A var; [app+0x2B8])", 0x9F: "labelMarkerDraw (list/row A var; [app+0x2BC])",
        0xA0: "labelMarkerDraw (list/row B; [app+0x2C0])", 0xA1: "labelMarkerDraw (list/row B var; [app+0x2C4])",
        0xAF: "labelMarkerDraw (cell marker A; [app+0x2FC])", 0xB0: "labelMarkerDraw (cell marker A var; [app+0x300])",
        0xB1: "labelMarkerDraw (cell marker A var; [app+0x304])", 0xB2: "labelMarkerDraw (cell marker A var; [app+0x308])",
        0xB3: "labelMarkerDraw (cell marker B; [app+0x30C])", 0xB4: "labelMarkerDraw (cell marker B var; [app+0x310])",
        # listRowStripFill (0x429D70 — V2.1-rem: 9-slice strip fill; flag bits: !b0&&!b2->0x55, b0->0x56, b2->0x57)
        0x55: "listRowStripFill (row strip, state clear; [app+0x55*4+0x40])",
        0x56: "listRowStripFill (row strip, state bit0)", 0x57: "listRowStripFill (row strip, state bit2)",
        # miscPartStateFill (0x42CD70 — V2.1-rem: state word selector; bit 0x02 -> 0x88, (0x01|0x08) -> 0x87, else 0x86)
        0x86: "miscPartStateFill (state clear; consumers textPartWidgetPaint + editorCellPaint)",
        0x87: "miscPartStateFill (state 0x01|0x08)", 0x88: "miscPartStateFill (state 0x02)",
        # MBAR (mbarDrawTitleItem 0x42AC00 + mbarTitleBackground 0x42AB30 — V2.1-rem)
        0x101: "mbarDrawTitleItem (title bg, state0)", 0x102: "mbarDrawTitleItem (title bg, state1)",
        0x105: "mbarDrawTitleItem (content tile, state0)", 0x106: "mbarDrawTitleItem (content tile, state1)",
        0xFF: "mbarTitleBackground (bg, tiled path) [V2.1-rem: base-verified]",
        0x100: "mbarTitleBackground (bg, 9-slice path) [V2.1-rem: base-verified]",
        # KOLR (kolrRender 0x42D060)
        0x109: "kolrRender (state 1)", 0x10A: "kolrRender (state 2)", 0x10B: "kolrRender (state 3)",
        # BPMN (bpmnRender 0x42AD40)
        0x49: "bpmnRender (g1 normal)", 0x4A: "bpmnRender (g1 normal)", 0x4B: "bpmnRender (g1 pressed)",
        0x4D: "bpmnRender (g2)", 0x4E: "bpmnRender (g2)", 0x4F: "bpmnRender (g2)",
        0x51: "bpmnRender (g3)", 0x52: "bpmnRender (g3)", 0x53: "bpmnRender (g3)",
        # window content (FUN_0042d6d0, via winChromePaint 0x40E570)
        0xCF: "FUN_0042d6d0 (grp1 base)", 0xD0: "FUN_0042d6d0 (grp1 alt)", 0xD1: "FUN_0042d6d0 (grp1 var)",
        0xD4: "FUN_0042d6d0 (grp2 base)", 0xD5: "FUN_0042d6d0 (grp2 alt)", 0xD6: "FUN_0042d6d0 (grp2 var)",
        0xD9: "FUN_0042d6d0 (grp3 base)", 0xDA: "FUN_0042d6d0 (grp3 alt)", 0xDB: "FUN_0042d6d0 (grp3 var)",
        0xDE: "FUN_0042d6d0 (grp4 base)", 0xDF: "FUN_0042d6d0 (grp4 alt)", 0xE0: "FUN_0042d6d0 (grp4 var)",
        # PRGS (prgsRender 0x42C610 — V2.1-rem: [g_app+0x1BC]/[g_app+0x1C0] + bswap + base-add + fallback)
        0x5F: "prgsRender (track; partOff[0x1BC-0x40]/4=95; payload = 2x float64BE progress/max)",
        0x60: "prgsRender (fill; partOff[0x1C0-0x40]/4=96; fill width = track * f(F1,F2))",
        # SEPR (seprRender 0x42CED0 — V2.1-rem: base-verified [g_app+0x1A4/0x1A8])
        0x59: "seprRender (vertical separator; [g_app+0x1A4])",
        0x5A: "seprRender (horizontal separator; [g_app+0x1A8]; selected by w>h branch)",
        # BOX! (boxRender 0x429E80 — V2.1-rem: base-verified [g_app+0x1AC/0x1B0])
        0x5B: "boxRender (state != 2; [g_app+0x1AC])",
        0x5C: "boxRender (state == 2; [g_app+0x1B0])",
        # BUTN/composite (bmpStateIconDraw 0x42C270 — V2.1-rem: internal state selector)
        0x09: "bmpStateIconDraw (state !0x20, bit1 clear) [BUTN/composite]",
        0x0A: "bmpStateIconDraw (state !0x20, bit0 set) [BUTN/composite]",
        0x0B: "bmpStateIconDraw (state !0x20, bit1 set) [BUTN/composite]",
        0x15: "bmpStateIconDraw (state 0x20, bit1 clear) [BUTN/composite]",
        0x16: "bmpStateIconDraw (state 0x20, bit0 set) [BUTN/composite]",
        0x17: "bmpStateIconDraw (state 0x20, bit1 set) [BUTN/composite]",
        # IKBT (bmpRowText 0x42B6C0 — V2.1-rem: internal state selector)
        0x21: "bmpRowText (bit0 clear) [IKBT + listRowFill]",
        0x22: "bmpRowText (bit0 set, bit1 clear) [IKBT + listRowFill]",
        0x23: "bmpRowText (bit1 set) [IKBT + listRowFill]",
        # TIKB (tikbPartResolve 0x42C380, jump table 0x457858 — V2.1-rem; state=[w+0x36]&0x3B)
        0x29: "tikbPartResolve (default; states 0,3-7,0xB-0xF,0x13-0x17,...)",
        0x2A: "tikbPartResolve (state 0x01)", 0x2B: "tikbPartResolve (state 0x02)",
        0x2D: "tikbPartResolve (state 0x08)", 0x2E: "tikbPartResolve (state 0x09)", 0x2F: "tikbPartResolve (state 0x0A)",
        0x31: "tikbPartResolve (state 0x10)", 0x32: "tikbPartResolve (state 0x11)", 0x33: "tikbPartResolve (state 0x12)",
        0x35: "tikbPartResolve (state 0x18)", 0x36: "tikbPartResolve (state 0x19)", 0x37: "tikbPartResolve (state 0x1A)",
        0x39: "tikbPartResolve (state 0x20)", 0x3A: "tikbPartResolve (state 0x21)", 0x3B: "tikbPartResolve (state 0x22)",
        0x3D: "tikbPartResolve (state 0x30)", 0x3E: "tikbPartResolve (state 0x31)", 0x3F: "tikbPartResolve (state 0x32)",
        # widgetBaseFill (0x42A170, mode==2 — V2.1-rem: [g_app+0x44] = partOff[1], base-verified)
        0x01: "widgetBaseFill (generic base fill; empty in built-in, 25 corpus files)",
        # bmpSetCellState (0x42A8C0, state bit 0x10000 of struct+0xC — V2.1-rem: [g_app+0x340])
        0xC0: "bmpSetCellState (cell state mark; [g_app+0x340]=192; menu rows + editor icon grid)",
        # bmpSetMetrics (0x42A200 — V2.1-rem: [g_app+0x320/0x324])
        0xB8: "bmpSetMetrics (label metric fill A; [g_app+0x320]=184; corpus-only slot)",
        0xB9: "bmpSetMetrics (label metric fill B; [g_app+0x324]=185)",
    }
    # Corrections from the V2.1-rem base-register audit:
    retracted = {
        "win570 19/20/9": "pv window-record byte fields +0x8B..+0x91, +0x64 (border L/T/R/B), NOT partOff",
        "winA50 2": "object field +0x48, NOT partOff[2]",
        "KLBL/LABL 1/0": "object field +0x44, NOT partOff[1]/[0]",
        "0x1B1-0x1B3 (doc 22 '433-435')": "NO code reference: byte searches for displacement 0x704/0x708/0x70C and immediates B8-BF B1 01 00 00 return zero .text hits (sole 0x704 candidate @0x418F10 = '66 C7 04 07 00 00' MOV WORD [EDI+EAX],0 false positive)",
        "win chrome 0x13/0x14/0x02": "retracted with the win570/winA50 field findings above",
        "CORRECTION (initial V2.1-rem draft)": "labelMarkerDraw 146-180 displacements are NOT object fields — [EBP-0x20] = [styleCtx+0x38] = g_appCurrent (0x466954); they ARE partOff[0x92..0xB4] loads (20 indices, see code_ref)",
    }

    code_set = set(code_ref)
    out = {
        "capacity": 512,
        "builtin_populated": sorted(builtin),
        "builtin_populated_count": len(builtin),
        "retracted_claims": retracted,
        "corpus": {
            "files_total": n_files,
            "files_with_c_section": len(per_file),
            "files_without_c_section": n_no_c,
            "per_file_populated": per_file,
            "union": sorted(union),
            "union_count": len(union),
            "intersection_with_builtin": sorted(union & builtin),
            "intersection_count": len(union & builtin),
            "builtin_only": sorted(builtin - union),
            "corpus_only": sorted(union - builtin),
            "sets_identical": union == builtin,
        },
        "code_referenced": {str(k): v for k, v in sorted(code_ref.items())},
        "code_referenced_count": len(code_set),
        "builtin": {
            "populated_with_verified_consumer": sorted(builtin & code_set),
            "populated_without_verified_consumer": sorted(builtin - code_set),
            "referenced_unpopulated": sorted(code_set - builtin),
        },
        "corpus_union": {
            "populated_with_verified_consumer": sorted(union & code_set),
            "referenced_unpopulated_in_union": sorted(code_set - union),
        },
        "per_file_referenced_unpopulated": {
            name: sorted(code_set - set(s)) for name, s in per_file.items()
        },
    }
    d = os.path.join(ROOT, "data", "parts")
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "part_sets.json"), "w") as f:
        json.dump(out, f, indent=1)

    c = out["corpus"]
    print("capacity 512 (runtime directory) — editor traversal range is separate (doc 22)")
    print("builtin populated: %d" % len(builtin))
    print("corpus files: %d total, %d with C, %d without" % (n_files, len(per_file), n_no_c))
    print("corpus union: %d | intersection: %d | identical sets: %s" % (
        len(union), len(union & builtin), union == builtin))
    print("builtin_only (%d): %s" % (len(builtin - union),
          " ".join("0x%X" % i for i in sorted(builtin - union))))
    print("corpus_only (%d): %s" % (len(union - builtin),
          " ".join("0x%X" % i for i in sorted(union - builtin))))
    print("code-referenced: %d" % len(code_set))
    print("builtin populated+verified: %d | without: %d | referenced-unpopulated: %d %s" % (
        len(builtin & code_set), len(builtin - code_set), len(code_set - builtin),
        " ".join("0x%X" % i for i in sorted(code_set - builtin))))
    print("wrote data/parts/part_sets.json")


if __name__ == "__main__":
    main()
