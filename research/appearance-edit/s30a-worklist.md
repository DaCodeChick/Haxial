# S3.0a — Win32 Platform Integration Audit — Worklist (CLOSED)

Session: S3.0a (supplementary platform-integration audit; S2 remains CLOSED;
S3.0 architecture reconciliation complete at `d3fffd7`).
Date: 2026-11-28 (session closed same day). Role: ghidra-researcher.
Program: AppearanceEdit.exe (x86 LE32, base 0x400000). Ghidra project:
/Users/schala/Documents/haxial.gpr (saved at close).

Deliverables (all complete):
- research/appearance-edit/28-win32-platform-integration.md (§1–§16)
- data/win32/{imports,message-dispatch,resource-ownership,event-translation}.json
- tools/research/{pe_imports,build_imports}.py
- doc 06 symbol-ledger S3.0a section (31 fns + 35 data + 3 types + 8
  protos + 22 comments, all read-back verified)

## Completed

- [x] Preflight: HEAD d3fffd7 (expected), tree clean; Ghidra program
  identity verified; MCP capability sweep done.
- [x] W1 static extraction + Ghidra cross-validation (113/113) + xref
  sweep (320 call sites → 113 functions) + classification.
  **Correction (2026-11-28, late)**: 6 DDE import call-site attributions
  pointed at in-.text import thunks; fixed to true callers
  (ddeTransactionCallback / ddeServiceInit) — logged in
  imports.json `corrections[]`. Total call sites now 324 unique.
- [x] W2 application lifecycle + message loop — doc 28 §5. Full chain:
  entry → CRT → WinMain → osVersionCheck (Win95+) → lateApiResolve
  (7× GetProcAddress) → earlyInit (OleInitialize + appCallbackRegister →
  ddeServiceInit + first-run timer/flag) → appRun (quitCallbackRegister
  @0x403D5F) → mainMessageLoop → shutdownApp(ExitProcess).
  Loop: dual-mode pump (PeekMessageW while 0x466B70 task queue non-empty,
  else GetMessageW); **no TranslateMessage**; post-dispatch cumulative-
  subtract switch on **0x12/0x312/0x48F/0x496/0x4A0** (S2 ledger values
  re-CONFIRMED; an intermediate misread to 0x18F/0x19/0x1C was retracted,
  doc 28 §5.2). Quit protocol: quitDecision (app callback or
  quitSetFlag → g_quitFlag). First-run: 100 ms deferredFirstRunTick →
  firstRunOpen, gated by g_ddeCmdPending; empty cmd-line →
  g_firstRunPending pre-loop pass.
- [x] W3 window creation/geometry/ownership — doc 28 §6 (from S2 C3 +
  this session's WndProc work): two classes, fixed literal wide names
  `%%stdwintskbclass%%` @0x4665A8 (class 1, utility bus) /
  `%%stdwinclass%%` @0x4665D0 (class 2, CS_VREDRAW|CS_HREDRAW, all UI
  windows). [S3.0a.1 correction: the S3.0a record's "per-instance
  unique names %sstdwinskbclass%s / %sstdwinclass%s (decompiler had
  rendered %sstdwintskbclass%%)" was wrong — the `%%` are literal
  characters in fixed wide strings, not format escapes; doc 28 §6.1.]
  **Q2 resolved**:
  HWND↔object association = `windowFindByHwnd` (0x40B490) linear scan of
  the window record list at 0x466350 (288B records; hwnd @+0xC; no
  GetWindowLong — internal table).
- [x] W4 WndProc dispatch matrix — doc 28 §7 (both WndProcs fully
  decompiled): WndProc2 (0x40EB50) full matrix §7.1; key tail §7.2
  (F1/']' release → FUN_0044AD80; repeat 'N' → g_hotkeyCallback +
  MessageBeep; 40-entry accelerator set id 0x77; appEventDispatch
  predicated path; winKeyDispatch default); WndProc1 (0x40B590) system-
  message bus §7.3 (exit decision, menu timer id-0, SC_RESTORE/KEYMENU,
  tray context menu 0x313 with items 0x69/100/0x65/0x67/0x68, tray
  0x48C/0x48D, reposition 0x207, "Please report this bug!" dev log).
- [x] W5 DIB presentation — doc 28 §8: winBlitDib (magic 0xFE9778D@+8,
  frame-origin @+0x8B/0x8C, options&8 clip pass, GetDC →
  SetDIBitsToDevice 32bpp top-down BI_RGB → ReleaseDC); dcBlitDib
  (0x40E4D0, paint-HDC variant); paint chain + DC discipline
  (BeginPaint/EndPaint validate; widget blits use own GetDC pairs;
  hbrBackground NULL). **Q5 resolved**: GetDC is used because the blit
  targets the window DC directly at paint time (post-validation); the
  BeginPaint HDC is used by the chrome path (dcBlitDib).
- [x] W6 input event model — doc 28 §9: keyEventConvert (classes 5/6/7,
  ToUnicode 7-char + dead-key pairs 0x10000, modifier word, Alt+Enter →
  0x58/LF) + **full 256-entry g_vkToKeyCode table dumped** (§9.4, raw in
  event-translation.json); pointerEventConvert (press 9/release 10/move
  13/wheel 14, btn 1–3, extended msgs 0x203–0x209, MK_* bits); capture
  policy (SetCapture only when uncaptured or self); focus edges (0x48E
  self / 0x48F broadcast); wheel client-coord convention; XBUTTON*
  swallowed; WM_SETTINGCHANGE press-state reset.
- [x] W7 timers + cursors — doc 28 §10: **two timer mechanisms**
  (windowless SetTimer(NULL,0,ms,timerMsgProc) callback timers — the
  loop switch has no WM_TIMER case because these never reach the loop
  [S3.0a.1: WRONG — DispatchMessageW invokes the callback for those
  WM_TIMER messages; the missing switch case only means no extra
  loop-level handling; doc 28 §10.1];
  windowed id-0 menu timeout → WndProc1 menuDestroy) — resolves the
  earlier "loop WM_TIMER case" confusion; cursors: cursorCreateFromMsi
  (%MSI type-2, 2bpp 4px/byte AND/XOR, ≤64×64, hotspots from record;
  per-pixel codes per standard monochrome semantics [S3.0a.1], doc 28
  §10.2),
  20-slot cache @0x466C28 + list @0x466C20, cursorCacheReset live-
  cursor preservation.
- [x] W8 platform services — doc 28 §11: clipboard CF_UNICODETEXT only
  (set/get; no free on get) [S3.0a.1: RETRACTED as stated — second pair
  FUN_0041CC50/FUN_0041D0B0 resolved as CF_BITMAP (8) DIB; formats =
  CF_UNICODETEXT + CF_BITMAP, doc 28 §11.1]; **DDE server fully decoded**
  — S3.0a recorded it as DORMANT (advertise gated on `DdeInitializeW ==
  0`, "inverted condition", disasm-verified 0x41C1DB) [S3.0a.1: RETRACTED
  — DdeInitializeW returns 0 on success; 0x41C1DB is a normal success
  gate; registration is attempted after successful init under
  handle-dependent conditions (DdeNameServiceW gated on non-NULL
  g_ddeServiceHsz, hszTopic = NULL); runtime liveness unverified; doc 28
  §11.2]: service (exe basename) + topics "System"/"WWW_OpenURL"; callback
  decoded anyway (handshake 0x1062; System → urlClassifyPeer +
  g_urlOpenCallback; WWW_OpenURL → g_ddeCmdBuf + g_extOpenCallback);
  server-only imports (no DDE client). OLE: OleInitialize (main STA),
  per-window IDropTarget embedded in 288B record (drop magic
  0x3537D0D5), **drag-drop = file open** (DragQueryFileW → fileOpen),
  shellLinkResolvePath at 0x418AC0 [S3.0a.1: S3.0a recorded this as
  oleInPlaceViewCreate (CLSID_InPlaceFrame 00021401 + IID_IViewObject
  000214F9 + IID_IStream 0000010B) — RETRACTED; raw GUIDs re-verified in
  .rdata as CLSID_ShellLink / IID_IShellLinkW / IID_IPersistFile; it is a
  .lnk → target-path resolver; doc 28 §11.3]. Shell: urlOpenShell (**kdx:// first-
  class scheme**; ftp/mailto/http fallbacks; verb "open", dir "C:\\"),
  Show Program Folder, tray NIM_ADD/DELETE + min-to-tray, MessageBoxA
  fatal handler, MessageBeep. Threading: **no CreateThread**; thread
  bridge (PostThreadMessageW 0x4A0 + CS) wired; no **discovered** direct
  writers of 0x47A5C0/0x47A5C4 in .text [S3.0a.1: S3.0a's "wired but
  never armed — dormant" conclusion re-framed — indirect stores or an
  absent arming path cannot be excluded statically; runtime state
  unverified; doc 28 §11.5].
- [x] W9 resource ownership matrix — doc 28 §12 + resource-ownership.json
  (15 resource rows; verdict: balanced [S3.0a.1: qualified to audited
  paths; DDE instance = "if initialized"; doc 28 §12]).
- [x] W10 Ghidra enrichment — 31 function renames, 35 data labels, 3
  structures (haxKeyEvent 24B / haxPointerEvent 28B / threadBridgeItem
  24B, category /haxial), 35 type applications, 8 prototypes (named
  params, read-back verified), 22 EOL comments (spot-verified in
  disassembly view). Project saved. See doc 06 S3.0a section for the
  full ledger. Parameter/local audit per-function: W2–W9 functions were
  audited via decompile during this session; **local-variable renames:
  0** (decompiler temporaries; no meaningful locals with established
  semantics beyond what the struct types capture — the event structs
  replaced the need for per-local typing on the converter out-params).
  Deferred (named in doc 28 §15): FUN_0044AD80, FUN_00447010,
  FUN_00446F60, appEventDispatch body, FUN_0041CC50/D0B0, FUN_0040D1C0,
  windowActivateUpdate body — no semantic renames applied without decode.
- [x] W11 machine-readable inventories — 4 JSONs written (imports.json
  corrected; message-dispatch.json; resource-ownership.json;
  event-translation.json incl. 116-entry VK table).
- [x] W12 contract implications — doc 28 §14 (16-row mapping table with
  five-layer labels (a)–(e); PROPOSED rows flagged; §14.1 "not needed";
  §14.2 S3.1–S3.5 readiness: all unblocked).
- [x] Doc 28 write-up + readiness matrix + open items (§15) + close-out
  (§16).

## Key open questions — disposition

1. 7 GetProcAddress in lateApiResolve — **resolved structurally** (dynamic
   availability resolver in the startup chain; exact 7 API strings not
   individually extracted — low value, no backend impact; S3.1 can
   extract if needed).
2. HWND↔object association — **resolved** (windowFindByHwnd, list 0x466350).
3. DDE purpose — **resolved** (KDX server intent; [S3.0a.1: the "dormant
   via inverted condition" record corrected — registration attempted
   after successful DdeInitializeW under handle-dependent conditions;
   runtime state unverified; doc 28 §11.2]).
4. CoCreateInstance CLSID — **resolved** (00021401/000214F9/0000010B raw
   bytes; [S3.0a.1: re-verified in .rdata as CLSID_ShellLink /
   IID_IShellLinkW / IID_IPersistFile; InPlaceFrame/IViewObject/IStream
   assignments retracted; doc 28 §11.3]).
5. GetDC vs BeginPaint HDC — **resolved** (§8.2).
6. PostThreadMessageW caller/thread — **resolved as to poster**
   (threadBridgePost; [S3.0a.1: "never armed" re-framed to "no
   discovered direct writers; runtime unverified"; doc 28 §11.5]).
7. Two WndProcs → classes — **resolved** (utility bus vs UI windows; §7).
8. WINMM/WSOCK32 — **resolved** (empty build artifacts; no audio/network).
Remaining (nonblocking, doc 28 §15): appEventDispatch body; FUN_0044AD80/
7010 (app key commands); posters of 0x203–0x209; bridge writers;
~~clipboard pair-2 format IDs~~ [S3.0a.1: RESOLVED — CF_BITMAP DIB, doc 28
§11.1]; windowActivateUpdate body; DDE topic strings vs documented KDX
protocol (deferred research; S3.0a.1 removed the S3.1 milestone label);
+S3.0a.1 new items 10–11 (IShellLinkW slot-19 arg semantics; DDE runtime
liveness). [S3.0a.1: all "S3.1/S3.5 candidate" labels reclassified as
deferred research, not milestone requirements (doc 28 §14.2).]
**SLDR thumb-position discrepancy: PRESERVED OPEN per owner directive
(not touched by S3.0a).**

## Checkpoint log

- 2026-11-28 (start): preflight + W1 complete.
- 2026-11-28 (mid): W2–W4 decodes complete (loop switch re-verified as
  cumulative subtract; both WndProcs full matrices); doc 28 §1–§7
  written incl. two self-corrections (loop switch misread retracted;
  WndProc1 0x100/0x104 = KEYDOWN family).
- 2026-11-28 (late): W5–W9 decodes complete (DDE dormancy finding;
  [S3.0a.1 corrected — see appendix] DnD = file open; clipboard text-only
  [S3.0a.1: CF_BITMAP pair resolved]; thread bridge dormant [S3.0a.1:
  re-framed]; cursor 2bpp model; two timer mechanisms); W10 enrichment
  applied + verified; W11 JSONs written; W12 + doc 28 §8–§16 written;
  imports.json DDE correction; project saved. **S3.0a COMPLETE.** Next:
  owner review, then S3.1 authorization.
- 2026-11-28 (S3.0a.1): owner-directed correction pass. Doc 28 corrected
  in place ([S3.0a.1] markers throughout: DDE §11.2, timers §10.1, cursors
  §10.2, clipboard §11.1, COM identity §11.3, thread bridge §11.5, resource
  verdict §12, class names §1/§6.1, §14/§14.1/§14.2 rewritten + §14.3 added,
  §15/§16 updated); doc 06 S3.0a.1 ledger section; 00-overview and
  07-open-questions corrected; four data/win32/*.json inventories updated +
  validated; s3-handoff.md + s3-implementation-roadmap.md updated (C8).
  Ghidra: 1 rename + 1 prototype + 7 comment corrections, all read-back
  verified; project saved. **S3.0a.1 COMPLETE** — no implementation code,
  no new RE beyond the verification decodes above, no crate scaffolding.

## S3.0a.1 correction appendix (2026-11-28)

Owner-directed bounded correction pass over S3.0a. Superseded S3.0a
claims (each corrected in place above where it occurred):

1. **DDE "inverted condition / dormant / never advertised"** —
   RETRACTED. `DdeInitializeW` returns `DMLERR_NO_ERROR` (0) on
   success (authoritative DDEML documentation, verified against the
   original Win95-era reference + current MSDN); the 0x41C1DB
   TEST/JNZ is a normal success gate. Registration is attempted after
   successful init under handle-dependent conditions (nonzero HSZ
   success for DdeCreateStringHandle*; DdeNameServiceW gated on
   non-NULL g_ddeServiceHsz, hszTopic = NULL, dwFlags = 1). Runtime
   liveness UNKNOWN (no runtime capture). "No DDE in modern Windows"
   removed from doc 28 row 12. (doc 28 §11.2)
2. **Timer callbacks "never through the message loop"** — WRONG;
   DispatchMessageW invokes the TIMERPROC for windowless timers. (doc
   28 §10.1)
3. **Cursor per-pixel code labels** — corrected to standard monochrome
   semantics (0 = unchanged, 1 = invert, 2 = white, 3 = black); bit
   arithmetic preserved. (doc 28 §10.2)
4. **Clipboard "CF_UNICODETEXT only"** — RETRACTED; second pair =
   CF_BITMAP (8) DIB. (doc 28 §11.1)
5. **COM identity at 0x418AC0** — re-identified as a CLSID_ShellLink
   resolver (raw GUIDs re-verified at .rdata 0x45B0D8/0x45B0E8/
   0x45B0F8; S3.0a's .text byte citation was the unreliable path);
   function renamed `shellLinkResolvePath` + 4-parameter named
   prototype. (doc 28 §11.3)
6. **Thread bridge "dormant / never armed"** — re-framed to "no
   discovered direct writers; runtime unverified". (doc 28 §11.5)
7. **"Provider-vtable globals 0x48D30C–41C"** — RETRACTED (IAT entries
   per S1 correction, doc 13). (doc 28 §15 item 8)
8. **Resource-ownership verdict** — qualified to audited paths. (doc 28
   §12)
9. **Class names / utility window position** — fixed literal wide
   strings `%%stdwintskbclass%%` / `%%stdwinclass%%` (raw bytes);
   position (10000, 10000) decimal (S3.0a's (65536, 65536) record was
   a decimal/hex conflation). (doc 28 §1/§6.1)
10. **§14/§14.1/§14.2** — rewritten with owner dispositions; winit-
    owns-the-pump implication + unverified winit API names removed;
    haxial-win32 independence stated; milestone labels corrected to the
    authoritative S3.1–S3.5 sequence. **§14.3** — new readiness matrix
    (C7).
11. **Handoff (C8)** — s3-handoff.md (checkpoints, reference index,
    corrected findings) + s3-implementation-roadmap.md (doc 21
    font-header wording; built-in appearance feasibility wording).
12. **Data inventories (C9)** — imports.json (corrections[] entry),
    message-dispatch.json (0x4A0 note), resource-ownership.json (3 rows
    + verdict + s30a1_corrections[]), event-translation.json (validated;
    65536 values are the legitimate 0x10000 chr-flags).

Stop condition honored: documentation/research-data only; no
implementation code; no new reverse engineering beyond the Ghidra
verification decodes that established the corrections; no crate
scaffolding.
