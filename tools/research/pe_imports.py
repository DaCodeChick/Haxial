#!/usr/bin/env python3
"""pe_imports.py — deterministic static PE import directory / IAT inventory.

Parses the PE import directory + import address table of a 32-bit PE
executable and emits a machine-readable JSON inventory. No execution of the
target. Cross-checkable against Ghidra's external symbol list.

Usage (via uv):
    uv run --no-project python tools/research/pe_imports.py <exe> -o data/win32/imports.json
"""
import argparse
import json
import struct
import sys


def parse_pe(path: str) -> dict:
    with open(path, "rb") as f:
        data = f.read()

    # DOS header
    if data[:2] != b"MZ":
        raise SystemExit("not a PE (no MZ)")
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    # COFF header
    sig = data[e_lfanew:e_lfanew + 4]
    if sig != b"PE\x00\x00":
        raise SystemExit("no PE signature")
    coff = e_lfanew + 4
    (machine,) = struct.unpack_from("<H", data, coff)
    n_sections = struct.unpack_from("<H", data, coff + 2)[0]
    optional_hdr_size = struct.unpack_from("<H", data, coff + 16)[0]
    opt = coff + 20
    magic = struct.unpack_from("<H", data, opt)[0]
    if magic != 0x10B:
        raise SystemExit(f"not PE32 (magic {magic:#x})")
    image_base = struct.unpack_from("<I", data, opt + 28)[0]
    n_data_dirs = struct.unpack_from("<I", data, opt + 92)[0]
    sections_start = opt + optional_hdr_size

    # Data directory 1 = import table
    if n_data_dirs < 2:
        raise SystemExit("no data directories")
    imp_rva, imp_size = struct.unpack_from("<II", data, opt + 96 + 8 * 1)

    def va2off(rva: int) -> int:
        for i in range(n_sections):
            s = sections_start + i * 40
            vsize, va, rsize, roff = struct.unpack_from("<IIII", data, s + 8)
            if va <= rva < va + max(vsize, rsize):
                return roff + (rva - va)
        raise SystemExit(f"RVA {rva:#x} outside sections")

    entries = []
    off = va2off(imp_rva)
    idx = 0
    while True:
        ilt_rva, ts, fc, name_rva, iat_rva = struct.unpack_from("<IIIII", data, off)
        if ilt_rva == 0 and iat_rva == 0 and name_rva == 0:
            break
        dll = data[va2off(name_rva):].split(b"\x00")[0].decode("ascii")
        ilt_off = va2off(ilt_rva)
        iat_off = va2off(iat_rva)
        entries.append({"dll": dll, "ilt_rva": ilt_rva, "iat_rva": iat_rva})
        off += 20
        idx += 1

    functions = []
    for e in entries:
        ilt_off = va2off(e["ilt_rva"])
        i = 0
        while True:
            raw = struct.unpack_from("<I", data, ilt_off + i * 4)[0]
            if raw == 0:
                break
            by_ordinal = bool(raw & 0x80000000)
            if by_ordinal:
                name = None
                ordinal = raw & 0xFFFF
            else:
                h_off = va2off(raw)
                hint = struct.unpack_from("<H", data, h_off)[0]
                name = data[h_off + 2:].split(b"\x00")[0].decode("ascii")
                ordinal = None
            iat_va = image_base + e["iat_rva"] + i * 4
            functions.append({
                "dll": e["dll"],
                "name": name,
                "ordinal": ordinal,
                "by_ordinal": by_ordinal,
                "iat_va": hex(iat_va),
                "iat_rva": hex(e["iat_rva"] + i * 4),
            })
            i += 1

    return {
        "machine": hex(machine),
        "image_base": hex(image_base),
        "dlls": [{"name": e["dll"], "ilt_rva": hex(e["ilt_rva"]), "iat_rva": hex(e["iat_rva"])} for e in entries],
        "dll_count": len(entries),
        "api_count": len(functions),
        "imports": functions,
    }


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("exe")
    ap.add_argument("-o", "--output")
    args = ap.parse_args()

    result = parse_pe(args.exe)
    out = json.dumps(result, indent=1, sort_keys=True)
    if args.output:
        with open(args.output, "w") as f:
            f.write(out + "\n")
        print(f"wrote {args.output}: {result['api_count']} imports from "
              f"{result['dll_count']} DLL descriptors "
              f"({', '.join(d['name'] for d in result['dlls'])})")
    else:
        print(out)


if __name__ == "__main__":
    main()
