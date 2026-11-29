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
  this session's WndProc work): two classes, per-instance unique names
  `%sstdwinskbclass%s` (class 1, utility bus; re-read raw bytes — the
  decompiler had rendered `%sstdwintskbclass%%`) / `%sstdwinclass%s`
  (class 2, CS_VREDRAW|CS_HREDRAW, all UI windows). **Q2 resolved**:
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
  loop switch has no WM_TIMER case because these never reach the loop;
  windowed id-0 menu timeout → WndProc1 menuDestroy) — resolves the
  earlier "loop WM_TIMER case" confusion; cursors: cursorCreateFromMsi
  (%MSI type-2, 2bpp 4px/byte AND/XOR, ≤64×64, hotspots from record),
  20-slot cache @0x466C28 + list @0x466C20, cursorCacheReset live-
  cursor preservation.
- [x] W8 platform services — doc 28 §11: clipboard CF_UNICODETEXT only
  (set/get; no free on get); **DDE server fully decoded and found
  DORMANT** — advertise gated on `DdeInitializeW == 0` (inverted
  condition, disasm-verified 0x41C1DB): service (exe basename) + topics
  "System"/"WWW_OpenURL" never advertised in this build; callback
  decoded anyway (handshake 0x1062; System → urlClassifyPeer +
  g_urlOpenCallback; WWW_OpenURL → g_ddeCmdBuf + g_extOpenCallback);
  server-only imports (no DDE client). OLE: OleInitialize (main STA),
  per-window IDropTarget embedded in 288B record (drop magic
  0x3537D0D5), **drag-drop = file open** (DragQueryFileW → fileOpen),
  oleInPlaceViewCreate (CLSID_InPlaceFrame 00021401 + IID_IViewObject
  000214F9 + IID_IStream 0000010B, disasm-verified push order; app
  convenience, not a contract). Shell: urlOpenShell (**kdx:// first-
  class scheme**; ftp/mailto/http fallbacks; verb "open", dir "C:\\"),
  Show Program Folder, tray NIM_ADD/DELETE + min-to-tray, MessageBoxA
  fatal handler, MessageBeep. Threading: **no CreateThread**; thread
  bridge (PostThreadMessageW 0x4A0 + CS) **wired but never armed** (no
  writers of 0x47A5C0/0x47A5C4 in .text — dormant).
- [x] W9 resource ownership matrix — doc 28 §12 + resource-ownership.json
  (15 resource rows; verdict: balanced; only the never-live DDE instance
  is never torn down).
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
3. DDE purpose — **resolved** (KDX server intent; dormant via inverted
   condition; doc 28 §11.2).
4. CoCreateInstance CLSID — **resolved** (00021401/000214F9/0000010B,
   raw bytes + disasm).
5. GetDC vs BeginPaint HDC — **resolved** (§8.2).
6. PostThreadMessageW caller/thread — **resolved** (threadBridgePost;
   never armed; §11.5).
7. Two WndProcs → classes — **resolved** (utility bus vs UI windows; §7).
8. WINMM/WSOCK32 — **resolved** (empty build artifacts; no audio/network).
Remaining (nonblocking, doc 28 §15): appEventDispatch body; FUN_0044AD80/
7010 (app key commands); posters of 0x203–0x209; bridge writers;
clipboard pair-2 format IDs; windowActivateUpdate body; DDE topic strings
vs documented KDX protocol (S3.1 cross-reference follow-up).
**SLDR thumb-position discrepancy: PRESERVED OPEN per owner directive
(not touched by S3.0a).**

## Checkpoint log

- 2026-11-28 (start): preflight + W1 complete.
- 2026-11-28 (mid): W2–W4 decodes complete (loop switch re-verified as
  cumulative subtract; both WndProcs full matrices); doc 28 §1–§7
  written incl. two self-corrections (loop switch misread retracted;
  WndProc1 0x100/0x104 = KEYDOWN family).
- 2026-11-28 (late): W5–W9 decodes complete (DDE dormancy finding;
  DnD = file open; clipboard text-only; thread bridge dormant; cursor
  2bpp model; two timer mechanisms); W10 enrichment applied + verified;
  W11 JSONs written; W12 + doc 28 §8–§16 written; imports.json DDE
  correction; project saved. **S3.0a COMPLETE.** Next: owner review,
  then S3.1 authorization.
