# 28 — Win32 Platform Integration Audit (S3.0a)

Status: IN PROGRESS (W1–W3 verified; W4–W12 in work).
Session: S3.0a (2026-11-28), supplementary platform-integration audit.
S2 remains CLOSED; S3.0 architecture reconciliation complete. This document
is a **platform integration specification**: how AppearanceEdit 1.400 uses
Windows. It is **not** a reopening of widget/appearance/font research.

Target: AppearanceEdit.exe 1.400 (594,432 bytes), x86 LE32, image base
0x400000, PE32, 7 import descriptors. Ghidra project
`/Users/schala/Documents/haxial.gpr`, program `AppearanceEdit.exe`.

Evidence conventions (per project standard): CONFIRMED / PROBABLE /
HYPOTHESIS / DISPROVEN. Addresses are VA. "Code" = disassembly or
decompilation of this executable. "Static data" = PE sections. Where a
claim is based on the S2 record (docs 00–27) it is cited as "S2: doc N".

## 1. Executive summary

- The executable imports **113 APIs from 5 DLLs** (GDI32, KERNEL32,
  SHELL32, USER32, OLE32). Two further import descriptors (WINMM, WSOCK32)
  exist with **zero entries** — build artifacts; no multimedia or network
  capability exists. No MSVCRT imports (CRT is statically linked; no CRT
  heap — the framework's heap is the **Global\* heap** via
  `memAlloc`/`memFree`/`memResize` wrappers, S2-documented).
- **GDI usage is minimal and purely presentational**: the only GDI import
  is `SetDIBitsToDevice` (2 call sites). No BitBlt/StretchDIBits/
  CreateDIBSection/DeleteObject/SelectObject. All compositing is the
  recovered Haxial software pipeline (docs 11/22); GDI only ships the
  finished 32bpp top-down DIB to the screen.
- **No TranslateMessage** is imported: the message loop is
  `PeekMessageW`/`GetMessageW` + `DispatchMessageW` only. Keyboard→text
  conversion is done by Haxial itself (`ToUnicode` + `GetKeyboardState`
  in `FUN_0040d870`/`FUN_0040f820`).
- **No GetWindowLong/SetWindowLong**: HWND↔object association is an
  internal linked list (head `0x466350`, +0x0C = HWND) with linear-scan
  lookup (`FUN_0040b490`). **Resolved** (was open question).
- The app registers **two window classes** with **per-instance unique
  class names** (`"%sstdwintskbclass%%"` / `"%sstdwinclass%%"` format
  strings, prefix from an app-token pstr at `0x466A10`): class 1
  (WndProc `0x40B590`) owns a **hidden off-screen utility window**
  created at (65536, 65536) 100×32; class 2 (WndProc `0x40EB50`,
  CS_VREDRAW|CS_HREDRAW) owns **every Haxial UI window**.
- Window decoration is **custom-drawn inside a native
  WS_POPUP|WS_CAPTION|WS_SYSMENU frame**; the four resize borders are
  appearance parts blitted by the chrome painter (S2: doc 18 §5), with
  frame-metric bytes cached per window at +0x8B..+0x8E and a
  post-appearance-install resync (`winMetricsResync`) that adjusts window
  geometry when system frame metrics change.
- Each window record (288B, `windowCtor`) embeds a **self-contained
  IDropTarget COM object** (vtable `PTR_FUN_00466638`, refcount at
  +0x58, self at +0x5C) registered with `RegisterDragDrop` per window;
  drop handling is the `0x4471xx`/`0x4473xx` cluster
  (`DragQueryFileW` + `ReleaseStgMedium`).
- The message loop is a **dual-mode pump**: while a framework **deferred
  task queue** (`0x466B70`, item magic `0x568D9814`) is non-empty it uses
  non-blocking `PeekMessageW` (draining tasks between messages);
  otherwise blocking `GetMessageW`. Post-dispatch, it handles
  `WM_ACTIVATE` (quit decision) and **four app-defined custom messages**:
  0x312 (token-callback registry), 0x48F (app-focus edge, broadcast from
  WndProc on KILLFOCUS/ACTIVATE), 0x496 (nested drain + deferred
  widget-event flush), 0x4A0 (thread-message handoff, the
  OLE/DDE-worker bridge).
- **Ledger check (re-verified, 2026-11-28)**: the post-dispatch switch is
  a **cumulative-subtract** ladder on `msg`: subtract 0x12 (case
  WM_ACTIVATE), then 0x300 (case **0x312**), then 0x17D (case
  **0x48F**), then 0x7 (case **0x496**), then 0xA (case **0x4A0**)
  (disassembly 0x41BE52–0x41BE7E). The S2 symbol-ledger values
  "0x12/0x312/0x48F/0x496/0x4A0" are therefore **CONFIRMED correct**.
  (An intermediate S3.0a misread of the ladder as independent compares
  yielding 0x18F/0x19/0x1C/0x23/0x1C was wrong and is retracted; the
  cross-check that detected it: WndProc2's `0x20B+0x283 == 0x48E`
  handler and the `PostMessageW(NULL, 0x48F)` broadcast both require the
  0x48F case.)
- The app **does not create threads** (no CreateThread import). Thread
  messages (`PostThreadMessageW`) target the OLE/DDE worker thread
  created by `OleInitialize`/`DdeInitializeW` (called at startup /
  service registration respectively).
- Termination: `g_quitFlag` (`0x466944`) set by the WM_ACTIVATE quit
  decision (registered callback `FUN_00403930` with app ctx, or default
  setter) → loop exits → `shutdownApp` (`g_exitCallback` then
  `ExitProcess(0)`). Minimize-to-tray is a live feature
  (`Shell_NotifyIconW`, `FUN_0040b360`) and is why the quit decision is a
  callback.
- Multi-monitor support is **dynamically resolved by name**
  (`GetProcAddress` on USER32: MonitorFromWindow/Rect/Point,
  EnumDisplayMonitors, EnumDisplayDevicesW, GetMonitorInfoA|W, plus a
  re-resolved GetSystemMetrics pointer) with a Win-NT platform check
  (`GetVersionExA`, dwPlatformId==2) — the APIs are absent on Win9x.
  Global pointer cache at `0x48E1B4..0x48E1DC`, loaded flag
  `0x48E1B0`.

## 2. Scope and evidence conventions

In scope: everything a `haxial-win32` backend (D6/D9) and the
`haxial-core` contracts (D7/D13) need: imports, lifecycle, windows,
WndProc, presentation, input, timers, cursors, clipboard, DnD, tray,
threading, resource ownership, error handling.

Out of scope (S2 covers it): widget/appearance/font/rendering semantics
(cited, not re-derived); AppearanceEdit document-model/editor tooling
(app-specific, classified only).

Method: static PE parse (`tools/research/pe_imports.py`), Ghidra MCP
xref sweep over all IAT slots, decompilation + raw-disassembly
verification of the init/window/input/present path. No execution of the
target. Machine-readable data: `data/win32/imports.json` (validated
113/320 by `tools/research/build_imports.py`).

Five-way classification used throughout:
(1) original Win32 API behavior, (2) original Haxial framework behavior,
(3) AppearanceEdit-specific behavior, (4) modern backend-independent
requirement, (5) modern Win32 implementation choice. Conflating these is
the main design risk; every section labels which layer a finding
belongs to.

## 3. PE import inventory (W1) — COMPLETE

**Extraction**: `uv run --no-project python tools/research/pe_imports.py
/Users/schala/Downloads/AppearanceEdit.exe -o data/win32/imports.json`
→ 113 entries, 0 by-ordinal, 7 descriptors. **Cross-validation**: Ghidra
`list_imports` = 113; name sets **exact match** (113/113).

**Call-site sweep**: `get_xrefs_to` over all 113 IAT slots → **320
unique call sites**, all `READ` references (IAT pointer read at `CALL
[0x48d…x]`), except 6 DDE sites recorded as `INSTRUCTION` (consecutive
`CALL [IAT]` sequences inside the DDE registration function; see §13).
Every import has ≥1 discovered consumer. Machine-readable:
`data/win32/imports.json` (per-import IAT VA, site addresses, containing
function names). 113 distinct calling functions.

| DLL | APIs | Framework role |
|---|---|---|
| GDI32 | 1 | presentation only (§8) |
| KERNEL32 | 46 | heap (Global\*), file I/O (app), process/lifecycle, TLS/CS (CRT), time, mutex |
| SHELL32 | 3 | tray icon, shell execute, DnD file list |
| USER32 | 58 | windows, WndProc, input, timers, cursors, clipboard, DDE, message pump |
| OLE32 | 5 | drag & drop + COM init |
| WINMM | **0** | descriptor only — **no capability** (build artifact) |
| WSOCK32 | **0** | descriptor only — **no capability** (build artifact) |

Notable **absences** (verified against the raw import directory):
TranslateMessage; GetWindowLong/SetWindowLong/GetClassLong; BitBlt,
StretchBlt, StretchDIBits, CreateDIBSection, CreateBitmap, DeleteObject,
SelectObject, PatBlt, ClipRect, IntersectClipRect, GetSysColor, GetDCEx;
HeapCreate/HeapAlloc; CreateThread; RegisterWindowMessage;
GetAsyncKeyState/GetKeyState; comctl32 (entirely — no common controls);
MSVCRT (entirely); advapi32; CreateFont/TextOut (no GDI text — S2
doc 21).

## 4. Framework vs application classification (W1)

**Framework-critical** (inform `haxial-core` contracts + `haxial-win32`):
window class registration, CreateWindowExW/DestroyWindow, WndProc pair,
GetMessageW/PeekMessageW/DispatchMessageW, DefWindowProcW,
ShowWindow/IsWindowVisible/IsIconic/BringWindowToTop/GetTopWindow/
GetWindow, SetWindowPos/GetWindowRect/GetClientRect/GetWindowPlacement,
SetFocus/GetFocus, SetCapture/ReleaseCapture, GetCursorPos,
GetDoubleClickTime, BeginPaint/EndPaint/InvalidateRect, GetDC/ReleaseDC,
SetDIBitsToDevice, SetTimer/KillTimer, SetCursor/CreateCursor/
DestroyCursor/GetCursor, ToUnicode/GetKeyboardState/MapVirtualKeyW,
GetSystemMetrics + dynamic Monitor*/EnumDisplay* set, RegisterDragDrop/
RevokeDragDrop/CoCreateInstance/OleInitialize/ReleaseStgMedium/
DragQueryFileW, OpenClipboard/GetClipboardData/SetClipboardData/
EmptyClipboard/CloseClipboard, PostMessageW/PostThreadMessageW,
Shell_NotifyIconW (app-integration surface; classify per §13),
GetVersionExA + dynamic API loading (framework compatibility layer),
GlobalAlloc/GlobalFree/GlobalLock/GlobalUnlock/GlobalReAlloc/GlobalSize
(framework heap **and** clipboard/DDE payload memory), GetLastError,
MessageBoxA (framework error surface), ExitProcess.

**Application-specific (AppearanceEdit)**: the file I/O family
(CreateFileW/ReadFile/WriteFile/SetFilePointer/GetFileSize/
SetEndOfFile/FlushFileBuffers/FindFirst/Next/Close/GetFileAttributesW/
CreateDirectoryW/RemoveDirectoryW/CloseHandle — S2 doc 03 `file*`
cluster), disk/volume enumeration (GetVolumeInformationW/
GetLogicalDriveStringsW/GetDriveTypeW/GetDiskFreeSpaceW —
`FUN_0041b680` disk-info), GetModuleFileNameW (app path), GetCommandLineA
(CRT), ShellExecuteW (`FUN_0041b9e0` — "open with"/file association,
app menu), the DDE service registration in `FUN_0044c300` (app-level
inter-process feature; §13).

**CRT/runtime support** (not framework, do not reproduce): entry
(`0x445734`) SEH/TLS/crit-section startup, `FUN_00452xxx` cluster
(TlsAlloc/TlsGetValue/TlsSetValue/Enter/LeaveCriticalSection/
InitializeCriticalSection, RtlUnwind, IsBadReadPtr-based
`FUN_004523b0`, CRT failure MessageBoxA `FUN_00452ad0`), `FUN_0044b190`
(.CRT section init at 0x48C000), `FUN_00413be0` (BSS pointer init).
The app additionally uses `IsBadReadPtr` defensively in the widget event
path (`FUN_00414890/0x413ed0/0x413dd0/0x413fd0`, `FUN_0044afd0`) —
era-typical, **do not reproduce** in modern Rust.

**Unresolved**: none at import level (all 113 have consumers); two
functional clusters need decoding before classification is final: DDE
service (`FUN_0044c300` + thunks) and the CoCreateInstance CLSID
(`FUN_00418ac0`) — W8.

## 5. Application lifecycle and message loop (W2) — CONFIRMED

### 5.1 Startup chain

```
entry 0x445734 (CRT: SEH frames, BSS ptr init FUN_00413be0,
  InitializeCriticalSection (fail→abort), .CRT init FUN_0044b190(0x48C000))
 → GetCommandLineA / GetStartupInfoA / GetModuleHandleA
 → nShowCmd = (STARTF_USESHOWWINDOW ? si.wShowWindow : SW_SHOWNORMAL(10))
 → WinMain(hInstance, NULL, cmdLine, nShowCmd)        [0x41DB80]
     earlyInit(hInstance, cmdLine)                     [0x41DB10]
       FUN_0041d9a0()   — install fatal-error handler (MessageBox+ExitProcess)
       g_hInstance = hInstance                          [0x466BA4]
       skinInstall(NULL, 0)  — install BUILT-IN appearance at startup
       gSkinInstalled = 1                               [0x4669E4]
       g_cmdLineEmpty = (cmdLine[0]==0)                 [0x466BA8]
       GetSystemTimeAsFileTime → FILETIME 0x466C08, copy → 0x466C00
       OleInitialize(NULL)   — COM init (spawns OLE worker thread)
     appRun FUN_00403DE0
       constructApp(ctx)                                 [0x403D30]
         winClassesInit()  (register classes + hidden window)  [0x40B9C0]
         setActivateCallback(FUN_00403930, ctx)  [0x46693C/0x466940]
         FUN_0041C2B0(ctx, ?, FUN_004038C0, ctx, 0)
           DAT_00466934 = FUN_004038C0 (first-run/idle cb)
           DAT_00466938 = ctx
           FUN_0041C1A0(cb, ctx)  (app-entry registration;
             contains GetModuleFileNameW capture 0x41C1F1)
           (flag path param_5&1 unused in this build)
         FUN_0043BB70(FUN_00403870, ctx)
         FUN_0041BD80(&pstr "AppearanceEdit" 0x45F800, NULL) — app title
         FUN_0040D460(&DAT_0x45F000, 1)                — product token
         classRegBpmn/Imgs/Kolr/Sepr/Prgs/Sldr/Tikb/Ikbt/Box/Ikon/Mbar
           (11 of 21 widget classes; remaining 10 registered elsewhere —
            S2: doc 17/18 registry)
         FUN_00401E30() → app ctx; FUN_00402210(ctx, 0)
         createDocument(ctx); doc.unloadCb+1 = 1
       mainMessageLoop()                                 [0x41BDC0]
     shutdownApp()                                       [0x41BF30]
       g_exitCallback ? g_exitCallback() : —; ExitProcess(0)   [noreturn]
   (WinMain `ret 0x10` after shutdownApp is unreachable)
```

- **Pre-loop fatal path**: `FUN_0041D890` (error-dialog app: "Error"/
  "Exit" button, 1000-timeout param, own `mainMessageLoop()` pump) is
  reachable from the WinMain tail region (call site 0x41DBA2) — the
  startup-failure dialog. Distinct from the in-loop fatal handler
  `FUN_0041D9A0` (MessageBoxA + ExitProcess). The two error paths exist
  because the dialog needs a pump and a nested pump would trip the
  `g_msgLoopActive` re-entry assert (hError 0x1001d) — so pre-loop
  errors use the dialog, in-loop errors use MessageBox.
- **Quit protocol**: `g_quitFlag` (`0x466944`) written only by
  `FUN_0043BB00` (8-byte setter) — which is called from
  `FUN_0043BB10` (the WM_ACTIVATE decision) when no activate callback is
  registered. With the app callback registered (constructApp step 2),
  `FUN_00403930(ctx, 0, 0)` decides (minimize-to-tray vs quit). Read
  sites: message loop, `FUN_0040b99a` (winClassesInit path).

### 5.2 Message loop (raw-disassembly verified, 0x41BDC0–0x41BF2C)

```
if g_msgLoopActive(0x48E0E0): hError(0x1001d, 0x4d5343, 0xc4)  // re-entry
g_msgLoopActive = 1
if DAT_00466BA9: FUN_0041BD30()   // pre-loop first-run cb (unused path:
                                   // 0x466BA9 only set via the unused
                                   // FUN_0041C2B0 flag branch — PROBABLE
                                   // dead in this build)
do
  if msgLoopTaskPending() (FUN_0044b300):        // see 5.3
      ok = PeekMessageW(&msg, NULL, 0, 0, PM_REMOVE)
  else
      ok = GetMessageW(&msg, NULL, 0, 0)
  if ok != -1:
      DispatchMessageW(&msg)
      // cumulative-subtract ladder on msg.message (verified 0x41BE52-7E):
      switch (msg.message):
        0x12:  WM_ACTIVATE  → FUN_0043BB10()      // quit decision (5.1)
        0x312: (custom)     → FUN_0040F7C0(wParam) // token registry (5.4)
        0x48F: (custom)     → FUN_0040BC70()       // app-focus edge (5.4)
        0x496: (custom)     → {
                   if (PeekMessageW(...PM_REMOVE)):
                       DispatchMessageW(&msg2)
                       switch (msg2.message):
                         0x12:  → FUN_0043BB10()
                         0x312: → FUN_0040F7C0(wParam)
                         0x48F: → FUN_0040BC70()
                         0x4A0: → FUN_0044B460()
                   FUN_0041BA70()                 // deferred event flush
               }
        0x4A0: (custom)     → FUN_0044B460()       // thread handoff (§13)
while (g_quitFlag == 0)
g_msgLoopActive = 0
```

Notes:
- `GetMessageW == -1` (error) skips dispatch; loop exit then depends on
  `g_quitFlag` — the error path is expected to route through the fatal
  handler (W9). **PROBABLE, not fully traced.**
- **No TranslateMessage** — characters arrive via Haxial's own
  `ToUnicode` path (W6).
- `WM_ACTIVATE` is handled **by the loop, after DispatchMessageW** — the
  WndProc does its own activate bookkeeping (6.4) and forwards nothing
  special.
- 0x312/0x48F/0x496/0x4A0 are **app-defined custom messages**
  (CONFIRMED app-internal: all posters are in-process PostMessageW /
  PostThreadMessageW sites; 0x48F is broadcast with hwnd=NULL).

Notes:
- `GetMessageW == -1` (error) skips dispatch; loop exit then depends on
  `g_quitFlag` — the error path is expected to route through the fatal
  handler (W9). **PROBABLE, not fully traced.**
- **No TranslateMessage** — characters arrive via Haxial's own
  `ToUnicode` path (W6).
- `WM_ACTIVATE` is handled **by the loop, after DispatchMessageW** — the
  WndProc forwards WM_ACTIVATE to DefWindowProc (W4).
- 0x312 and 0x18F are **app-defined custom messages** (PROBABLE: not
  standard Windows messages; posters are all in-process — PostMessageW
  sites exist only in the app's own functions).

### 5.3 Deferred task queue (`FUN_0044b300` + list at `0x466B70`)

List item: magic `0x568D9814` @+4, callback @+8 (item[2]), context
@+0xC (item[3]), done-flag byte @+0x10, reschedule byte @+0x11.
`msgLoopTaskPending()`:
- empty list → false (blocking mode);
- re-entrancy flag `0x466B80` set → false;
- otherwise swap the pending list to a local copy, iterate:
  - magic mismatch → abort (corruption guard) → false;
  - reschedule byte == 0 → item[4]=0 (mark done, drop);
  - else re-append item to `0x466B70` (repeating task);
  - call callback(context, item);
- return true while more items remain.

Producers: `FUN_0044b230` (site 0x44B273) and `FUN_0044b290` (site
0x44B2C7) — both in the `0x44B2xx` utility cluster (one of them also
references `MessageBeep` via `FUN_0044b220` — pending decode, W8).
**Role**: framework deferred-callback scheduler — work posted from any
context (including paint/timer callbacks) runs between messages, with
non-blocking pumping while pending so the UI stays responsive. This is
the original's analogue of a "run after frame" scheduler.

A second, smaller deferred list (`0x4668D8` head, flushed by
`FUN_0041BA70` after the 0x496 drain): items carry a method pointer
@+0x1C, arg @+0x20, flag set @+0x1A before calling
`method(arg, item, 0x21)` — a **deferred widget-event queue with
constant event code 0x21** (new event code; semantics pending, W6/W10).

### 5.4 Custom-message registry (final)

| Value | Name (proposed) | Poster(s) | Handler | Role |
|---|---|---|---|---|
| 0x312 | app token-callback | (pending W8) | loop → `FUN_0040F7C0(wParam)` | one-shot callback registry at `0x46661C` keyed by token |
| 0x48F | app focus edge | WndProc2 WM_KILLFOCUS/WM_ACTIVATE (broadcast, hwnd=NULL); tray cluster (state writers) | loop → `FUN_0040BC70()` | edge-detected delivery of `DAT_004662A6` ("no focused window" pending byte) to callback at `0x466370` (arg = pending==0, i.e. "refocused") |
| 0x496 | drain + flush | (pending W8 — tray/dialog/appearance paths) | loop → nested drain + `FUN_0041BA70` | drain one queued message (handling 0x12/0x312/0x48F/0x4A0 inline) then flush deferred widget-event queue (code 0x21) |
| 0x4A0 | thread handoff | OLE/DDE worker thread via `PostThreadMessageW` (`FUN_0044B400`; direction pending W8) | loop → `FUN_0044B460()` | main-thread marshalling for worker-thread work |
| 0x48C | tray hide | (utility-window directed) | WndProc1 | `FUN_0040B360(0)` on lParam 0x201/0x204/0x207 |
| 0x48D | tray show | (utility-window directed) | WndProc1 | `FUN_0040B360(1)` |
| 0x48E | focus changed repaint | WndProc2 WM_SETFOCUS/WM_KILLFOCUS/WM_ACTIVATE (self) | WndProc2 (0x20B+0x283 case) | `winPrePaint(rec, 0)` deferred focus repaint |
| 0x313 | app context menu | (utility-window directed; right-click of tray icon) | WndProc1 | rebuild + show tray/app context menu (§6.4) |
| 0x207 | utility reposition | (utility-window directed) | WndProc1 | SetWindowPos(10000, 10000, flags 0x15) |

- **0x312 handler `FUN_0040F7C0(token)`**: linked list at `0x46661C`; item
  {next @+0, key @+4, callback @+8, context @+0xC, data @+0x10}; linear
  search for key == wParam; `callback(context, item, data)`.

## 6. Window creation, geometry, ownership (W3) — CONFIRMED

### 6.1 `winClassesInit` (`FUN_0040b9c0`)

Idempotent (class-atom guards). Three phases:

1. **Class 1** (atom at 0x48E068 region, expression
   `g_sbarClass.gap64[0x1a]`):
   - style 0; **WndProc = `FUN_0040b590`**;
   - icon: `LoadImageA(g_hInstance, MAKEINTRESOURCE(100), IMAGE_ICON, 16,
     16, LR_DEFAULTCOLOR)` → fallback `LoadImageA(..., "AppIcon", ...)`
     → fallback `LoadIconA(NULL, IDC_ARROW)`; stored `HICON_004662B0`;
   - lpszClassName = wide string from format `"%sstdwintskbclass%%"`
     (0x4665A8) with app-token prefix (pstr at `0x466A10`);
   - `RegisterClassExW`; failure → `FUN_0041D7F0(0x57, 0x328)`.
2. **Hidden utility window** (if `HWND_004662AC == NULL`):
   - title = app-token pstr → wide (max 0x7E);
   - `CreateWindowExW(0, classAtom, title, 0x10CA0000, 0x10000, 0x10000,
     100, 0x20, NULL, NULL, g_hInstance, NULL)`;
   - style `0x10CA0000` = WS_VISIBLE|WS_CLIPSIBLINGS|WS_CLIPCHILDREN|
     WS_DLGFRAME|WS_SYSMENU|WS_POPUP (bit decode pending confirmation);
   - **position (65536, 65536), 100×32 — deliberately off-screen**;
   - record globals 0x4662B4..0x4662CC {0x98, hwnd, 7, 0x48C, icon};
   - role (PROBABLE): owner of top-level windows (they pass
     `HWND_004662AC` as owner in `windowCtor`) + sink for
     window-directed messages; the "skb" in the class name suggests
     "skin bar"/framework bar.
3. **Class 2** (atom `DAT_004662A8`):
   - style **8 = CS_VREDRAW|CS_HREDRAW**; **WndProc = `FUN_0040eb50`**;
   - icon `LoadIconW(NULL, IDC_ARROW)`;
   - lpszClassName = `"%sstdwinclass%%"` (0x4665D0);
   - `RegisterClassExW`; failure → `hError(0x1001b, 0x57, 0x34d)`
     (fatal — UI class is mandatory);
   - `FUN_0041d400(1)` (default cursor set, §12);
   - `_DAT_00466358 = 0; _DAT_00466368 = 4` (list-adjacent counters/flags).

**Per-instance class names** (CONFIRMED format strings): prevents
cross-instance message interference and lets the framework recognize its
own windows by class; the trailing literal `%` is an escaped percent.

### 6.2 Window object model (records at list `0x466350`)

- **Registry**: singly-linked list, head `0x466350`, next @+0x00;
  secondary list head `0x466360` (subset; nodeDestroy removes from both);
  `DAT_00466358`/`0x466368` adjacent counters.
- **Lookup** (`FUN_0040b490`, 32B): linear scan comparing `rec+0x0C`
  (HWND); NULL-safe.
- **Record layout (288B, `windowCtor`)** — verified fields:
  | Off | Field | Evidence |
  |---|---|---|
  | +0x00 | next (list) | listAppend/listRemove |
  | +0x08 | node magic `0x01068873` (checked by C810/C720 as `-0xFE9778d`) | C810/C720 code |
  | +0x0C | **HWND** | all W3 functions |
  | +0x40 | teardown hook 1 (called with outer obj) | nodeDestroy |
  | +0x44 | teardown hook 2 | nodeDestroy |
  | +0x48 | back-pointer to outer widget | windowCtor, V5 |
  | +0x54 | IDropTarget vtable ptr (`PTR_FUN_00466638`) | windowCtor |
  | +0x58 | COM refcount (=1) | windowCtor |
  | +0x5C | self pointer / node tag `0xF0168873` (byte offsets pending W10 disasm) | windowCtor/nodeDestroy |
  | +0x64 | options word (bit 8 propagated by C720) | C720 |
  | +0x68/+0x6A | min width/height (i16; default 50/50) | windowCtor, resize clamp |
  | +0x6C/+0x6E | max width/height (i16; default 4000/4000) | windowCtor, resize clamp |
  | +0x70 | window type (default 2) | windowCtor |
  | +0x89 | focus state (1 initial; 3 unfocused; 4 focused — focus ring) | windowCtor, doc 18 |
  | +0x8B..+0x8E | frame metric bytes L,T,R,B (cache) | winMetricsResync |
  | +0x119..+0x11B | (initial metrics staging — decompiler arg order unverified) | windowCtor |
  | +0x120 | end (0x120 alloc) | memAllocZeroed |
  The S2 `windowObjBase` (40B: magic/+0x04 class/+0x08 root child/+0x0C
  pv) is the **outer widgetBase view** (doc 18 §7); the 288B record is
  the **native window object** the outer points to at outer+0xC. Keep
  both objects distinct (two-object model, S2 reconciliation).
- **Creation** (`windowCtor`, called by `widgetAllocInit` — S2 V5):
  1. `winClassesInit()` (ensure classes);
  2. NULL-check initBuf (hErrorSimple 0x10002);
  3. `memAllocZeroed(0x120)` + seed defaults (+0x89=1, min 50×50,
     max 4000×4000, type 2);
  4. `FUN_0042E7D0(...)` initial frame-metric fetch → +0x8B..+0x8E
     (system frame L/T/R/B; the same fn winMetricsResync uses);
  5. `FUN_0040B1D0(&x0, initBuf, flags, 0, &out4)` — placement compute
     (uses window enumeration — GetTopWindow/GetWindow/GetWindowRect —
     for cascade/relative positioning of the new window);
  6. title pstr → wide (skips a leading `16 ' '` two-byte prefix when
     present — a title-flag marker, PROBABLE);
  7. style: default `WS_POPUP|WS_CAPTION|WS_SYSMENU` (0x800A0000),
     owner = hidden utility window; with `arg3 & 0x200`:
     `WS_POPUP` (0x80000000) + exStyle 0x88 = **WS_EX_TOPMOST|
     WS_EX_TOOLWINDOW**, owner NULL (dialog/tool window);
  8. `CreateWindowExW(ex, class2Atom, wtitle, style, x, y, w, h, owner,
     NULL, g_hInstance, NULL)`; failure → GetLastError, free title
     buffer, `FUN_0041D760` error log;
  9. embed IDropTarget (vtable/refcount/self), `RegisterDragDrop`;
  10. `listAppend(0x466350, rec)`;
  11. `nodeNotify` (S2), focus probe: `GetFocus() == newHwnd ? +0x89 = 4
     : 3`;
  12. store outer back-pointer at +0x48; return record.
- **Destruction** (`nodeDestroy`, ordering CONFIRMED):
  unlink → call +0x40/+0x44 teardown hooks (with outer obj) →
  `listRemove(0x466350)` → **focus transfer** (if focus was the dying
  hwnd: `FUN_0040CD10(rec)` → next window → SetFocus) →
  `listRemove(0x466360)` → `RevokeDragDrop` → `FUN_004471F0(rec+0x18)`
  (DnD release) → `DestroyWindow` → clear gPressed/gCaptured/gDrag/
  **gMainWindow**/`DAT_00466298` globals → `FUN_004469A0(0x4669EC ctx,
  rec)` subscriber notify → clear tag → `memFree(rec)`.

### 6.3 Geometry functions

- **`FUN_0040c810` = windowGetPlacement(rec, outRect, outFlag,
  outState)**: validates magic; `GetWindowRect` + `GetWindowPlacement`
  (length 0x2C); if minimized (showCmd==2) uses `rcNormalPosition`
  (last non-minimized rect); out = placement inset by frame bytes
  (+0x8B left, +0x8C top, +0x8D right, +0x8E bottom) → **logical
  (border-excluded) placement rect**; outState = `textWidgetStateGet`.
- **`FUN_0040c720` = windowSetPlacement(rec, newPos, flags, outRect)**:
  propagates rec+0x64 bit 8 into flags; recompute placement
  (`FUN_0040B1D0` mode 1); `GetWindowRect` old; `SetWindowPos(hwnd, 0,
  x, y, w, h, SWP_NOZORDER|SWP_NOACTIVATE)`; if size changed →
  `InvalidateRect(hwnd, NULL, FALSE)`; optional out rect via C810.
- **`winMetricsResync` (0x40F220)** — S2: post-install step #1; per
  window: `FUN_0042E7D0` current metrics vs cache; on change: C810
  desired rect, adjust by metric deltas, `SetWindowPos(..., 0x14)`;
  update cache; then `IsWindowVisible ? InvalidateRect(NULL, FALSE)`.
- **`FUN_0040e170` = winPointerDragMove** (W6 overlap): no-drag path →
  press routing on captured window (coords − frame L/T); drag path →
  GetWindowRect + switch gDragMode: **2 = title drag** (new pos,
  SetWindowPos flags 0x15 = NOZORDER|NOACTIVATE|NOSIZE, then
  `FUN_0040BDD0` move-notify), **3 = border resize** (clamp to
  min @+0x68/0x6A, max @+0x6C/0x6E; SetWindowPos flags 0x116 =
  NOMOVE|NOSIZE|NOZORDER|NOACTIVATE; InvalidateRect FALSE; notify),
  **5/8/9 = edge hover** (hit-test via `FUN_0042E370` on client rect →
  `FUN_0040BED0(rec, mode)` sets edge mode/cursor).
- **Coordinate layers (CONFIRMED)**: screen (GetWindowRect/
  GetWindowPlacement) → window-relative (− frame bytes) → client
  (GetClientRect) → widget-local (S2: per-container origin translation,
  doc 18 §5). Appearance scaling is the separate gScaleNum/gScaleDen
  transform (S2 doc 19); native platform scaling (DPI) is addressed by
  the frame-metric cache + multi-monitor API set (§5/§13), not by a
  global scale factor.

## 7. Native message dispatch matrix (W4) — WndProc decodes COMPLETE

WndProc identities (S2 B2, doc 18 — CONFIRMED): `FUN_0040eb50` = class-2
WndProc (every Haxial UI window); `FUN_0040b590` = class-1 WndProc
(hidden utility / system-message-bus window). The R0 candidate 0x4038C0
is the app first-run callback, not a WndProc.

### 7.1 WndProc2 (`FUN_0040eb50`, class 2 — CONFIRMED by decompile)

Pre-check: `rec = windowFindByHwnd(hwnd)`; NULL → DefWindowProc
(teardown window safety).

| Msg | Handling | Evidence/notes |
|---|---|---|
| 0x06 WM_SETFOCUS | `PostMessageW(hwnd, 0x48E)`; return 0 | deferred focus repaint |
| 0x07 WM_KILLFOCUS | `DAT_00466298 = rec` ("last focus-lost window", used by WndProc1 SC_KEYMENU); post 0x48E; if pending edge (0x4662A6) clear + (rec+0x64 & 0x200) gating; if callback registered: `PostMessageW(NULL, 0x48F)` (broadcast) | edge state = "focus lost" |
| 0x08 WM_ACTIVATE | post 0x48E; if `GetFocus()==NULL` (no window focused → app background): set pending edge 0x4662A6=1; broadcast 0x48F | edge state = "app background" |
| 0x0F WM_PAINT | S2 doc 18 §5 full chain: winPrePaint → BeginPaint → dev paint-rect XOR histogram (0x466A54/DAT_00466B58) → winChromePaint (returns content flag) → EndPaint → dirty-rect protocol (rec+0x88 flag, rec+0x78..+0x84 rect, union via FUN_00445AB0) → `rec+0x10` paint entry called with outer obj (rec+0x48) | CONFIRMED, consistent with S2 |
| 0x10 WM_ACTIVATE (window-level) | `windowActivateUpdate(rec, 0x20-byte block)` (activate bookkeeping — focus ring/state, pending W10 confirm) | distinct from the loop's WM_ACTIVATE quit decision (both run) |
| 0xA0 WM_SETTINGCHANGE | DefWindowProc first, then synthesize pointer-route-null event (`FUN_0040da60(0xA0,...)` + `winPointerPressRoute(0, ...)`) | resets press state on display/config change; geometry resync via winMetricsResync path |
| 0x100 WM_KEYDOWN / 0x104 WM_SYSKEYDOWN | **key tail** (7.2) | |
| 0x101 WM_KEYUP / 0x105 WM_SYSCHAR / 0x106 family | `FUN_0040d870(msg, wParam, lParam & 0xFFFF0000)` (keeps repeat/Alt-transition bits only) → winKeyDispatch | key-up / character events to widgets |
| 0x200 WM_MOUSEMOVE | `pointerEventConvert` → `windowDragMove` (drag/hover, §6.3) | |
| 0x201 WM_LBUTTONDOWN (+ 0x204, 0x207 app-extended) | if `gCapturedWinRecord == NULL || == rec`: convert, **`SetCapture(hwnd)`**, `winMouseDown`; else swallow (return 0, no capture) | cross-window capture protection |
| 0x202 WM_LBUTTONUP (+ 0x205, 0x208, 0x209) | convert, **`ReleaseCapture()`**, `winMouseUp` | |
| 0x20A WM_MOUSEWHEEL | convert; client coords (− window rect origin − frame L/T); `winPointerEventDispatch` (S2 slot-2 wheel codes) | |
| 0x20B–0x20D (XBUTTON*/MOUSELEAVE) | return 0 (swallowed) | |
| 0x48E (custom) | `winPrePaint(rec, 0)` | focus-change deferred repaint |
| default | DefWindowProcW | incl. WM_NCCALCSIZE/WM_ERASEBKGND/WM_TIMER — native frame calc + no-erase (hbrBackground=NULL) |

**WM_NCCALCSIZE/WM_ERASEBKGND/WM_TIMER for class-2 windows fall to
DefWindowProc** (not in the handled set) — native caption geometry, no
background erase (custom paint fills everything; InvalidateRect
bErase=FALSE everywhere), and window timers are unused by the WndProc
(the only timer-ID-0 consumer is WndProc1's menu timeout).

### 7.2 Key tail (WM_KEYDOWN/SYSKEYDOWN) — CONFIRMED by decompile

1. `keyEventConvert(msg, wParam, lParam, out)` (§9) — fills the 24-byte
   Haxial key event {time, class, mod, chr, keyCode}.
2. `if (wParam == 0x90) return 0` — raw VK 0x90 (unassigned/VK_PROCESS)
   filter on the **wParam before** the Haxial code is consulted
   (PROBABLE invalid-key guard).
3. Class even (`local_24 & 1 == 0` → **key-up class 6** or non-key 0):
   Haxial key codes **0x3A (F1) or 0x76 (']')** on release →
   `FUN_0044ad80()` — the **key-command / accelerator dispatcher**
   (shared; contents app-UI-level, not backend-critical — pending).
4. Class odd (key down 5/7): if `(local_24 & 3) == 3` (**class 7 =
   auto-repeat press**) and Haxial code **0x11 ('N')** and
   `g_hotkeyCallback (0x466C7C)` registered → `MessageBeep(0)` +
   callback() (app hotkey: repeated 'N'; registrant app-layer, pending).
5. **Accelerator lookup**: `FUN_00447010(event, 0x77, 0x28)` — match
   against accelerator set (id 0x77, 0x28 = 40 entries) →
   `FUN_0044ad80()`. (Decoder detail: the 0x3A/0x76/0x11 values are
   **Haxial key codes from the g_vkToKeyCode table** (§9.4), not VKs.)
6. If `gSkinInstalled` && `FUN_00446f60(event, 0x4669DC, 0x4669E0)`
   (app-level key predicate on styleCtx tail state): build 0x30-byte
   dispatch block from globals 0x4665F0–0x466618 (`g_win2EventCtx`)
   → **`appEventDispatch(block)`** (`FUN_0043bb90`, styleCtx +0x10/14
   sink — same as WndProc1's fallback; full decode S3.1 candidate).
7. Else **`winKeyDispatch(rec, event)`** (S2: slot 1, event classes
   5/6/7).

### 7.3 WndProc1 (`FUN_0040b590`, class 1 — CONFIRMED by decompile)

The utility window doubles as the **application system-message bus**:

| Msg | Handling |
|---|---|
| < 0x0D | return 0 (swallowed) |
| 0x0F WM_PAINT | BeginPaint/EndPaint only (no drawing) |
| 0x10 WM_ACTIVATE | `FUN_0043bb10()` (quit decision) |
| 0x11 WM_CLOSE | `FUN_0043bb10()`; **return g_quitFlag** (quirk: LRESULT = quit state) |
| 0x1C WM_TIMER, wParam==0 | if `DAT_00466578` (context-menu object) set → **`menuDestroy`** — the context-menu auto-close timer (S2 "menuDestroy thread closure" trigger: a SetTimer(id 0) on the utility window; S2 doc 17/18) |
| 0x84 WM_NCHITTEST | return HTCLIENT(1) — whole window is client |
| 0x100 WM_KEYDOWN | falls to app-event fallback (7.3 tail) | utility window routes key-downs to the app-event sink |
| 0x101 WM_KEYUP | return 0 | |
| 0x104 WM_SYSKEYDOWN | app-event fallback (7.3 tail) | |
| 0x105 WM_SYSCHAR | return 0 | |
| 0x112 WM_SYSCOMMAND | SC_MINIMIZE/SC_MAXIMIZE → swallow; **SC_RESTORE → `PostMessageW(hwnd, WM_ACTIVATE)`** (re-run quit decision on restore); **SC_KEYMENU (0xF120) → DefWindowProc + `SetFocus(DAT_00466298+0xC)`** (Alt-menu refocus to last focus-lost window); default → DefWindowProc |
| 0x200–0x206, 0x208–0x209 | return 0 (swallowed) |
| 0x207 (app custom) | `SetWindowPos(hwnd, 0, 10000, 10000, 0, 0, 0x15)` — reposition utility window |
| 0x211 WM_ENTERMENULOOP | **log "WM_ENTERMENULOOP.  Please report this bug!"** (dev message via `FUN_0044aeb0`); return 0 |
| 0x313 (app custom) | **tray/app context menu**: `menuDestroy(old)` → `menuObjectCtor` → items: if `DAT_00466948`: 0x69 "New Window" + separator; 100 "Minimize"; 0x65 "Minimize To Tray"; 0x67 "Show Program Folder"; separator; 0x68 "Exit"; `popupMenuShow` at cursor (x = LOWORD(lParam)−32, y = HIWORD(lParam)); menu window SetWindowPos(HWND_TOPMOST, flags 3) |
| 0x48C (app custom) | lParam 0x201/0x204/0x207 → `FUN_0040b360(0)` (tray hide); else 0 |
| 0x48D (app custom) | `FUN_0040b360(1)` (tray show) |
| default | DefWindowProcW |

**Tail (app-event fallback)**: `FUN_0040d870` convert → filter
wParam==0x90 → if `gSkinInstalled` && `FUN_00446f60(event, 0x4669DC,
0x4669E0)`: build 0x30-byte block from globals 0x46657C–0x4665A4 (the
utility window's event context, stored adjacent to the class-name
strings) → `FUN_0043bb90(block)`. The utility window thus also receives
app-level events (PROBABLE: DDE-triggered or global hotkey events
routed to the system window).

### 7.4 Matrix summary for the modern backend

- Native messages consumed by the framework: WM_PAINT, WM_ACTIVATE,
  WM_CLOSE (utility), WM_TIMER (utility menu timeout), WM_NCHITTEST
  (utility), WM_SYSCOMMAND (utility: restore/keymenu/refocus),
  WM_SETTINGCHANGE (press-state reset), WM_KEYDOWN/SYSKEYDOWN/KEYUP/
  SYSCHAR, WM_MOUSEMOVE/LBUTTONDOWN/LBUTTONUP/MOUSEWHEEL, WM_SETFOCUS/
  KILLFOCUS (edge + deferred repaint).
- Everything else (NCCALCSIZE, ERASEBKGND, size/move for class-2
  windows, sysmenu, menu loops) → DefWindowProc (native behavior kept).
- Four loop-level custom messages + five window-level custom messages
  (5.4 table) replace a large part of what other frameworks put in
  native menu/syscommands — tray, focus edges, deferred flush, thread
  marshalling.

## 8. Presentation path (W5) — DIB blit only

The framework's entire visible-output path is **32bpp top-down DIB
blits**; there is no GDI drawing primitive (no TextOut, no Rectangle,
no StretchBlt) in the import set.

### 8.1 Blit primitives (CONFIRMED by decompile)

- **`winBlitDib(widget, delta, dibDesc)`** (0x40CF50) — widget/window
  blit:
  - Validates widget magic **0xFE9778D @ +8** (hError 0x10019 'W' 0x6F6
    on mismatch).
  - Destination = (byte @rec+0x8B, byte @rec+0x8C) — the window's frame
    L/T origin — plus optional (dx,dy) from `delta`.
  - **Clip pass** when rec+0x64 (options word) & 8: `GetClientRect` +
    origin transform (FUN_0042E370) + intersection test (rectIntersects)
    + descriptor adjust (FUN_0042DC90).
  - `GetDC(rec+0xC hwnd)` → **`SetDIBitsToDevice(hdc, x, y, w, h, 0, 0,
    0, h, pixels, &BITMAPINFO, DIB_RGB_COLORS)`** → `ReleaseDC`.
  - BITMAPINFO: biSize 0x28, biWidth = stride>>2, **biHeight = −h
    (top-down)**, planes 1, **32bpp**, BI_RGB, no palette.
  - No scaling, no alpha — the S2 blit-mode matrix (1/2/4/8-bpp decode,
    tiled/nine-slice) is fully upstream of this function (the descriptor
    arrives already decoded to a 32bpp array).
- **`dcBlitDib(hdc, pos, dibDesc)`** (0x40E4D0) — same descriptor shape
  and 32bpp top-down `SetDIBitsToDevice`, **on a caller-supplied HDC**
  (the WM_PAINT hdc from the chrome path: `winChromePaint` → dcBlitDib
  at 0x40E562). This is the chrome/content blit inside the paint chain.
- Descriptor shape (both): `[0]=w, [1]=h, [3]=stride, [6]=pixels`
  (S2 doc 22 C-blob descriptor; bpp dispatch already resolved upstream).

### 8.2 Paint chain and DC discipline (CONFIRMED, S2 doc 18 + W4)

- WM_PAINT: `winPrePaint(rec, 0)` (GetDC/ReleaseDC + GetClientRect
  pre-pass — focus/hover state refresh) → **BeginPaint** (validates,
  returns paint rect) → winChromePaint (frame + content via dcBlitDib
  on the paint HDC) → **EndPaint** → dirty-rect union protocol (rec+0x88
  flag, rec+0x78..+0x84) → `rec+0x10` paint entry (outer obj at rec+0x48).
- Widget-level blits use their **own GetDC/ReleaseDC pair** at paint
  time (legal: the DC object is the window's shared DC after paint
  validation).
- **hbrBackground = NULL** on both classes → no WM_ERASEBKGND painting;
  all visible state is redrawn on WM_PAINT (InvalidateRect bErase=FALSE
  everywhere — S2).
- **Implication (modern)**: the presentation model is
  "decode skin blob → 32bpp raster → blit". A modern backend maps this
  1:1 to a texture upload + `blit` primitive; the DIB descriptor is the
  original's `Texture2D` handle. No GDI-equivalent text or vector
  primitives exist to port (fonts are pre-rasterized glyph blits — S2
  doc 21).

## 9. Input event model (W6) — CONFIRMED

### 9.1 No TranslateMessage

The import set has **no TranslateMessage**. WM_CHAR/SYSCHAR messages are
never consumed as characters; the framework converts VK+scan to
characters itself via **ToUnicode** (in `keyEventConvert`, 7-char
buffer, dead-key aware). Keyboard layout support therefore comes from
the OS ToUnicode table only.

### 9.2 Haxial key event (24 bytes) — `haxKeyEvent` (applied in Ghidra)

```
+0x00  u64  time        (eventTimestampMs: QPC-scaled ms via FUN_0041C360/0044C500(…,1000,0))
+0x08  u32  class       5 = key down (first), 6 = key up, 7 = repeat down, 0 = non-key
+0x0C  u32  mod         0x21 Ctrl/Alt primary; 0x02/0x04/0x08 other state bits (KBSTATE);
                        0x30 Caps/Num class bits; 0x2000 auto-repeat (lParam>=2)
+0x10  u32  chr         ToUnicode result; 0x10000 flag = two-char dead-key pair
                        (low 10 bits of each char packed: (c1&0x3FF)<<10 | c2)
+0x14  u16  keyCode     Haxial key code = g_vkToKeyCode[vk] (§9.4); special: Alt+Return
                        (table==0x28 && lParam&0x1000000) → 0x58 with chr=10 (LF)
+0x16  u16  pad         0
```

Conversion source (keyEventConvert, 0x40D870): `msg` 0x100/0x104 →
class 5 or 7 (lParam repeat count <2 ?); 0x101/0x105 → 6; else 0.
`ToUnicode(vk, lparam>>16, GetKeyboardState(), buf, 7, 0)`. The
modifier word is rebuilt from a fresh `GetKeyboardState()` call (not the
lParam flags) — the OS state at conversion time.

### 9.3 Haxial pointer event (28 bytes) — `haxPointerEvent` (applied)

```
+0x00  u64  time
+0x08  u32  code        9 = press, 10 = release, 13 = move, 14 = wheel, 0 = other
+0x0C  u32  mod         0x21 MK_CONTROL; 0x08 MK_SHIFT (wParam); 0x02/0x04/0x30 KBSTATE;
                        0x10000 extended-button class (msgs 0x203/0x206/0x209)
+0x10  i16  x           client coords (LOWORD(lParam)), stored in 4-byte slot
+0x14  i16  y           (HIWORD(lParam))
+0x18  u8   btn         button context: 1 = btn1, 2 = btn2, 3 = btn3
+0x19  u8   pad
+0x1A  i16  wheel       WHEEL_DELTA (wParam>>16), code 14 only
```

Message mapping (pointerEventConvert, 0x40DA60): 0x201/0x204/0x207 →
press (btn 1/2/3); 0x202/0x205/0x208 → release; 0x203/0x206/0x209 →
press + 0x10000; 0x200 (and 0x0A0 WM_SETTINGCHANGE) → move; 0x20A →
wheel. **0x203–0x209 are app-defined extended mouse messages**
(press/release of buttons 2/3 in two variants) — no native WM_ value
maps to them; posters are in-process (framework-synthesized; exact
posters pending — no PostMessageW site in the audit set emits them,
so they may be delivered via the menu/tray tracking layer; PROBABLE).

### 9.4 VK → Haxial keyCode table (256 bytes @ 0x466378 — `g_vkToKeyCode`)

Full table (non-zero entries; CONFIRMED from raw .data):

| VK range | Mapping (VK → code) |
|---|---|
| 0x08–0x0D | BACK→0x2A, TAB→0x2B, CLEAR→0x53, RETURN→0x28 |
| 0x10–0x14, 0x1B | SHIFT→0xE1, CONTROL→0xE0, ALT→0xE2, PAUSE→0x39, ESC→0x29 |
| 0x20–0x2F | SPACE→0x2C, PAGEUP→0x4B, PAGEDOWN→0x4E, END→0x4D, HOME→0x4A, LEFT→0x50, UP→0x52, RIGHT→0x4F, DOWN→0x51, INSERT→0x49, DELETE→0x4C, HELP→0x75 |
| 0x30–0x39 | '0'–'9' → 0x27,0x1E,0x1F,0x20,0x21,0x22,0x23,0x24,0x25,0x26 |
| 0x41–0x5A | 'A'–'Z' → 0x04–0x12, 0x13–0x1D |
| 0x5B–0x5D | '['→0xE3, '\'→0xE7, ']'→0x76 |
| 0x60–0x6F | numpad 0–9 → 0x62,0x59–0x61; MUL→0x55, ADD→0x57, SUB→0x56, DEC→0x63, DIV→0x54 |
| 0x70–0x7D | F1–F10 → 0x3A–0x43, F11–F14 → 0x68–0x6B |
| 0x80–0x87 | NUMLOCK→0x6C, SCROLL→0x6D, LSHIFT→0x6E, RSHIFT→0x6F, LCTRL→0x70, RCTRL→0x71, LALT→0x72, RALT→0x73 |
| 0xA0–0xA5 | LBUTTON→0xE1, RBUTTON→0xE5, CANCEL→0xE0, MBUTTON→0xE4, XBUTTON1→0xE2, XBUTTON2→0xE6 (aliases collide with modifier codes by design) |
| 0xBA–0xBF | ';/:'→0x33, '=+'→0x57, '-_'→0x36, '.'→0x2D, ','→0x37, '/?'→0x38 |
| 0xC0 | '`'→0x35 |
| 0xDB–0xDE | '['→0x2F, '\\'→0x31, ']'→0x30, '\''→0x34 |
| other | 0 (unmapped) |

Special-case overlay in keyEventConvert: keyCode==0x28 (RETURN) with
lParam Alt-transition bit (0x1000000) → keyCode **0x58**, chr **10**
(LF) — Alt+Enter as a distinct confirm key.

### 9.5 Window input policy (CONFIRMED)

- **Capture**: WM_LBUTTONDOWN (and extended 0x204/0x207) → `SetCapture`
  only when `gCapturedWinRecord == NULL || == rec` (cross-window click
  protection); release on WM_LBUTTONUP family. `FUN_0040d1c0` holds a
  second SetCapture/ReleaseCapture pair (drag-session helper, pending
  details — S2-adjacent).
- **Wheel**: client coords = mouse pos − window rect origin − frame
  L/T, then `winPointerEventDispatch` (S2 slot-2 wheel codes).
- **Focus edges**: WM_SETFOCUS/KILLFOCUS/ACTIVATE → post self 0x48E
  (deferred `winPrePaint` repaint) + edge-state byte (0x4662A6) +
  broadcast 0x48F → loop `edgeCallbackDeliver` (app-level
  "became visible / went background" — consumed by the tray layer).
- **XBUTTON*/MOUSELEAVE swallowed** (0x20B–0x20D → 0).
- **WM_SETTINGCHANGE**: DefWindowProc first, then synthesized null
  pointer-route event (press-state reset) — display config changes.

## 10. Timers and cursors (W7) — CONFIRMED

### 10.1 Timers — two independent mechanisms

1. **Windowless app timers** (`timerCreate` 0x41C560 family, S2): 24B
   object {next, magic **0x1F0D2B21**, timerID, callback, ctx,
   oneShot}; **`SetTimer(NULL, 0, ms, timerMsgProc)`** — the callback
   is delivered by the system's timer machinery **directly to
   `timerMsgProc`** (4th SetTimer argument), never through the message
   loop — which is why the loop switch (§5.2) has **no WM_TIMER case**.
   Global list @ `0x466C10`. `timerDestroy/timerReset/timerOneShotStop`
   wrap KillTimer.
2. **Windowed menu timeout**: a `SetTimer(id 0)` on the **utility
   window**; WM_TIMER(0) is consumed by WndProc1 → `menuDestroy(
   g_menuObj)` — the context-menu auto-close (the S2 "menuDestroy
   thread closure" trigger, now fully closed).

Known windowless-timer users in this audit: `deferredFirstRunTick`
(100 ms, command-line file open; self-destroying → one-shot), and the
S2-established skin/ink timers. (Full census = S2 doc 25 §timer table.)

### 10.2 Cursors

- **`cursorCreateFromMsi`** (0x41D190): %MSI section-G record →
  `hapMsiRecordParse`; **type byte @+0xE must be 2** (AND+XOR pair
  cursor; other types → NULL). width = (byte@+6 + 15) & ~7, height =
  byte@+7, both ≤ 64. Hotspots x=byte@+3, y=byte@+0xD. Mask data at
  record + 5 + byte@+0xF: **2bpp packed, 4 px/byte, MSB-first**; per-pixel
  codes: **0 = pass (AND=1,XOR=0), 1 = XOR bit set (AND stays 1),
  2 = invert (AND clear + XOR set), 3 = opaque (AND clear)** (case-3 bit
  arithmetic per disassembly; effective Win9x semantics as listed). →
  `CreateCursor(g_hInstance, xHot, yHot, w, h, AND, XOR)`.
- **Cache**: 20 handle slots @ `0x466C28` (4B stride) + secondary list
  @ `0x466C20` (S2). `cursorCacheReset` (skin install post-step #2):
  `GetCursor()` to remember the **live** cursor; destroy all cached
  handles except the live one (destroyed last); clears slots. Cursors
  are re-created on demand after a skin install — appearance cursors
  are **owned by the app, not the OS theme**.
- `FUN_0041d400`/`FUN_0041d4b0` = DestroyCursor+SetCursor pairs
  (apply/reset); `FUN_0041d520` wraps `GetCursorPos` (tray menu
  positioning context). `MessageBeep` appears in the key tail (§7.2) and
  `FUN_0044b220` (S2 audio stub cluster — the framework's sound
  endpoint; no wave APIs imported, so it is a stub or MessageBeep-only).

## 11. Platform services (W8) — CONFIRMED

### 11.1 Clipboard (text only)

- `clipboardSetText` (0x41C880): `GlobalAlloc`-wrapper copy
  (`FUN_0041c760`: GlobalAlloc/Lock/memCopy/Unlock) →
  `OpenClipboard(NULL)` → `EmptyClipboard()` →
  **`SetClipboardData(CF_UNICODETEXT=0x0D, hMem)`** — ownership
  transfers to the clipboard on success (no GlobalFree then), freed on
  failure. `CloseClipboard`.
- `clipboardGetText` (0x41CA30): `GetClipboardData(0x0D)` →
  `FUN_0041c900` (GlobalLock/GlobalSize/copy/GlobalUnlock) →
  `CloseClipboard`; **no GlobalFree** (clipboard keeps ownership).
- `FUN_0041cc50`/`FUN_0041d0b0` = second set/get pair (same pattern;
  format ID pending — PROBABLE second format or a MOVEABLE-variant;
  not on any backend-critical path).
- **No CF_HDROP / CF_BITMAP / custom formats** — the app's clipboard is
  **CF_UNICODETEXT only** (S2 UI: text field copy/paste).

### 11.2 DDE server (vestigial — inverted-condition finding)

Structure (all CONFIRMED by decompile + disassembly):

- **Registration** (`ddeServiceInit` 0x41C1A0, called from
  `appCallbackRegister`): once-only guard `g_ddeInitialized
  (0x48E0E1)`; `DdeInitializeW(&inst, ddeTransactionCallback, afCmd
  = 0x20, 0)`. **Service advertisement is gated on
  `DdeInitializeW == 0` — i.e. only on FAILURE** (disasm 0x41C1DB
  `TEST EAX,EAX / JNZ skip`). On success the block is skipped; on
  failure the `DdeCreateStringHandle*` calls receive instance 0 and
  fail, so `DdeNameService` (guarded on non-NULL handle) never runs.
  **Net effect: the DDE service is never advertised in this build** —
  the integration is dormant (a shipped inverted condition, or an
  intentionally disabled feature). Import set is server-side only
  (no DdeClientConnect/DdePostTransaction/DdeAck) — no DDE client.
- **Handles** (would-be): service = **exe basename** (extension
  stripped, `DdeCreateStringHandleW`, CP_WINUNICODE 0x4B0) →
  `g_ddeServiceHsz (0x466BB0)`; topics **"System"** and
  **"WWW_OpenURL"** (CP_USASCII 0x3EC) → `g_ddeTopicSystemHsz /
  g_ddeTopicOpenUrlHsz`.
- **Callback** (`ddeTransactionCallback` 0x41BF50):
  - msg **0x1062** (handshake/WNDCHANGED class): accept only if
    topic ∈ {System, WWW_OpenURL} **and** item == service name
    (triple `DdeCmpStringHandles`); return 1 (ack) else fall through.
  - otherwise (data transaction): `DdeGetData` (≤0xFFE); payload →
    `FUN_0043FD30/60(0x22,…)` converters (0x22 = conversion id — the
    string-decode pair used across the app; extracts the URL/command
    substring);
    - topic **System** → `FUN_0043B8A0` (expand/unescape) +
      **`urlClassifyPeer`** → if classified and
      `g_urlOpenCallback (0x47B288)` registered → call it (**open URL
      in-app**, KDX handler);
    - topic **WWW_OpenURL** → store payload in `g_ddeCmdBufPtr / Len
      (0x466BBC/C0)`, set `g_ddeCmdPending = 1` (0x466BC4), call
      `g_extOpenCallback (0x466934)` (the shared external-open
      callback). `g_ddeCmdPending` gates `firstRunOpen` (§5.1) — a DDE
      command arriving before the command-line open takes precedence.
- **Cross-check**: the kdx-protocol cross-reference research
  (research/cross-reference/01-kdx-protocol.md) — the "WWW_OpenURL"
  topic name and the `kdx://` normalization in `urlOpenShell` (§11.4)
  corroborate a KDX peer-integration intent; whether the topic strings
  match the documented protocol exactly is a follow-up (the topic
  strings are literals in the binary, so they can be compared directly
  in S3.1).

### 11.3 OLE / drag-and-drop

- `OleInitialize` on the **main thread** during `earlyInit`
  (0x41DB65) — STA for the UI thread.
- Per window: `RegisterDragDrop(hwnd, dropTarget, …)` in `windowCtor`
  (0x40C1BA), `RevokeDragDrop` in `nodeDestroy` (0x40C34D) — the
  **IDropTarget is embedded in the 288-byte window record** (V5: vtable
  @+0x54, refcount @+0x58, self ptr @+0x5C; drop-state block at record
  +0x?? with magic **0x3537D0D5**, IDataObject @+4, HDROP @+0xC, count
  @+0x14, active flag @+0x18).
- **Drop flow** (CONFIRMED): `dndQueryFileCount` — QueryGetData with
  **CF_HDROP (15)**; `DragQueryFileW(hdrop, -1, NULL, 0)` = file count.
  `dndOpenDroppedFile(index,…)` — `DragQueryFileW(hdrop, index, buf,
  0xBFF)` → **`fileOpen(path, len*2, mode, outs)`** — **dropped files
  open in the app** (the .hap drag-and-drop open path; S2 file layer).
  `ReleaseStgMedium` in the sibling handlers (0x4471F0/260) for the
  GetData/Drop cleanup.
- **`oleInPlaceViewCreate`** (0x418AC0): `CoCreateInstance(
  **CLSID_InPlaceFrame (00021401)**, NULL, CLSCTX_INPROC_SERVER,
  **IID_IViewObject (000214F9)**, &obj)` (disasm-verified push order —
  Borland-style all-stack stdcall); QI **IID_IStream (0000010B)**;
  IViewObject slot calls SetExtent (slot 5) / SetBounds (slot 3);
  completion → `threadBridgePost` + `FUN_00418880(str)` app hook.
  PROBABLE: an OLE in-place view convenience (render an external
  storage object). **Not a backend contract** (owner: no speculative
  contracts; D6) — recorded for completeness only.

### 11.4 Shell

- `ShellExecuteW` (2 call sites):
  - **`urlOpenShell`** (0x44C300) — URL launcher: normalize prefix
    (`ftp.`→`ftp://`; `kdx.`→`kdx://` or `mailto:` when the rest
    contains `@`; else `http://`; explicit `:` → as-is) →
    `urlClassifyPeer` validation (hError 0x40067 on failure) →
    `FUN_0043B940` encode → `ShellExecuteW(NULL, g_shellOpenVerb =
    L"open", url, params, g_shellOpenDir = L"C:\\", SW_SHOWNORMAL)` →
    `threadBridgePost`. **`kdx://` is a first-class URL scheme** in
    this app (peer launch into the external KDX client).
  - tray menu "Show Program Folder" (0x4041B9E0 caller): fileOpen
    module-path + ShellExecute (opens the app's folder in Explorer).
- **`Shell_NotifyIconW`** (tray): NIM_ADD (0) / NIM_DELETE (2) with
  `g_trayNid` (NOTIFYICONDATAW @ 0x4662B4, 52B); icon via LoadIcon
  (class init); all six ShowWindow calls of the tray controller are in
  `trayToggle`/`trayMenuCommand` (SW_HIDE/MINIMIZE/RESTORE/SHOW) plus
  `nodeNotify` (window show/hide notifications, S2).
- **`MessageBoxA`** (2 sites): `FUN_0041d9a0` (fatal error handler —
  S2: MessageBoxA + ExitProcess + GetModuleFileNameW) and `FUN_00452ad0`
  (S2: secondary fatal path). **All fatal error UX is native
  MessageBoxA** — no custom error dialog in the framework.
- `MessageBeep(0)` (system default): key-tail hotkey (§7.2) +
  `FUN_0044b220` (S2 sound-stub cluster).

### 11.5 Threading model

- **No CreateThread import; no other thread creation API.** The only
  thread-related imports: `PostThreadMessageW` (1 site: the bridge),
  and the DDE/OLE runtimes' internal threading (not directly visible).
- **The main-thread bridge** (§5.4 0x4A0): worker-side enqueues a
  4-arg callback under `g_csThreadBridge (0x47A588)` and calls
  `threadBridgePost` → `PostThreadMessageW(g_threadBridgeTid
  (0x47A5C4), 0x4A0)`; the loop's 0x4A0 case runs `threadBridgeDrain`
  (snapshot+clear under CS, run callbacks on the main thread, free
  nodes from list obj 0x47A5A0).
- **Dormancy finding (CONFIRMED by xref census)**: `g_threadBridgeEnabled
  (0x47A5C0)` and `g_threadBridgeTid (0x47A5C4)` have **no write
  references in .text** (reads only: 0x44B403, 0x44B440; no direct
  stores found). With the .bss default (0), `threadBridgePost` always
  early-returns. The COM/DnD completion calls (`oleInPlaceViewCreate`,
  `urlOpenShell`, DDE cluster) invoke it anyway — a **wired but never
  armed** mechanism (PROBABLE: armed by a subsystem absent in this
  build, or an indirect store Ghidra did not associate). Either way:
  **in 1.400, all COM/DDE/OLE completion runs on whatever thread
  invoked the callback** — for OLE DnD that is the UI thread (DnD
  messages are posted to the window thread), so the dormancy is
  benign for this app.
- **Implication (modern)**: the backend contract needs **one main
  thread + a completion-marshalling hook** (winit already provides this
  via event-loop proxy); the original's explicit PostThreadMessage
  bridge is an implementation detail, not a contract.

## 12. Native resource ownership matrix (W9)

| Resource | Creation | Lifetime / owner | Teardown | Notes |
|---|---|---|---|---|
| HWND (class 1, utility) | `winClassesInit` CreateWindowExW @0x40B9C0 chain | Process; hidden (10000/65536,10000); the system-message bus (§7.3) | DestroyWindow on shutdown path | Never shown; WM_NCHITTEST=HTCLIENT; hbrBackground NULL |
| HWND (class 2, app windows) | `windowCtor` @0x40C159 | Per window record (288B, list 0x466350) | `nodeDestroy`: RevokeDragDrop → SetFocus(sibling) → **DestroyWindow** → registry unlink | CS_VREDRAW\|CS_HREDRAW; native caption; content fully custom-painted |
| HWND (menu windows) | `menuObjectCtor`/`popupMenuShow` (S2) | Per menu (g_menuObj 0x466578) | `menuDestroy` (S2 + WndProc1 timer-0 auto-close) | HMENU owned inside menu object |
| HDC | BeginPaint/EndPaint (paint chain); GetDC/ReleaseDC pairs (winBlitDib, winPrePaint) | Per paint / per blit call | EndPaint / ReleaseDC — paired, leak-free in all audited paths | No cached HDCs anywhere |
| HCURSOR | `cursorCreateFromMsi` (per %MSI, on demand) | Cache: 20 slots 0x466C28 + list 0x466C20 | `cursorCacheReset` on skin install (live-cursor preserved); DestroyCursor+SetCursor pairs 0x41D400/D4B0 | Appearance-owned cursors, not OS theme |
| HICON | LoadIconA/LoadIconW (class init, tray NID) | Class object / g_trayNid | Class destroy / NIM_DELETE | Small set; no dynamic icon creation |
| HGLOBAL | `clipboardSetText` (clipboard text); `mem*` globals (S2 file layer); DdeGetData buffer (stack) | Clipboard-owned after SetClipboardData success; app-owned for mem* | GlobalFree on clipboard set failure; memFree (S2) | DDE buffer is stack-local |
| HSZ × 3 + HDDINST | `ddeServiceInit` | DDEML | DdeUninitialize **not imported** — never torn down (consistent with §11.2 dormancy) | Server-only, effectively dead |
| STGMEDIUM | OLE DnD GetData | Per drag session | `ReleaseStgMedium` (3 sites, DnD cluster) | File-drop only (CF_HDROP) |
| COM object (embedded IDropTarget) | windowCtor (in-record) | Per window record | RevokeDragDrop + record free (nodeDestroy) | vtable @+0x54 (V5) |
| COM object (in-place view) | `oleInPlaceViewCreate` | Call scope | Release (slots +8) in-function, both success and failure paths | Balanced; no leak path found |
| Critical sections | g_csThreadBridge 0x47A588 (+ S2: menu/instance CS) | Process | None imported (leave at exit) | Bridge dormant (§11.5) |
| Timer IDs | SetTimer (windowless cb + windowed id-0 menu) | Thread / utility window | KillTimer wrappers; window destroy | Two mechanisms (§10.1) |
| Shell tray registration | Shell_NotifyIconW NIM_ADD | g_trayNid | NIM_DELETE (trayToggle mode 0) | Balanced |

**Audit verdict**: no unbalanced handle paths found in the audited
functions. The only process-lifetime resource that is never torn down
is the (never-live) DDE instance.

## 13. Machine-readable inventories (W11)

- `data/win32/imports.json` — **complete, corrected** (2026-11-28):
  7 DLL descriptors, 113 named imports (0 ordinal), 324 unique call
  sites with function attribution. DDE call-site corrections logged in
  its `corrections[]` field (thunk attribution fixed; true callers
  FUN_0041bf50 / FUN_0041c1a0).
- `data/win32/message-dispatch.json` — (written with this section) loop
  + WndProc dispatch tables, custom-message registry, event converters.
- `data/win32/resource-ownership.json` — §12 matrix, machine-readable.
- `data/win32/event-translation.json` — §9 event models + the full
  256-entry VK table (raw values).

## 14. Backend contract implications (W12)

Five-layer distinction used throughout: **(a)** original Win32 API
behavior, **(b)** original Haxial framework behavior, **(c)**
AppearanceEdit app behavior, **(d)** modern backend-independent
requirements, **(e)** modern Win32 implementation choices. Rows marked
PROPOSED are researcher recommendations pending owner approval (S3.0a
constraint: no new D-numbers; these feed the owner review of D12–D16).

| # | Original (evidence) | Modern requirement (d) | Win32 choice (e) / note |
|---|---|---|---|
| 1 | Dual-mode pump: blocking GetMessageW + non-blocking PeekMessageW while deferred-task queue non-empty; post-dispatch custom-message side channel (0x312/0x48F/0x496/0x4A0) | Event loop with: (i) blocking wait, (ii) a **synchronous deferred-task channel** (work that must run between messages without a window), (iii) a **post-event side channel** for app-defined messages | winit UserEvent + custom variants cover (ii)/(iii); no Windows-specific API needed (a)/(b) are pure loop logic — port as-is into the platform-agnostic core |
| 2 | No TranslateMessage; ToUnicode-based char conversion with dead-key pairs | Input events carry: VK-equivalent code, chars (layout-resolved), modifiers, timestamp, repeat state | winit provides `WindowEvent::KeyboardInput` with `KeyEvent` (physical+logical) — maps directly; the g_vkToKeyCode table (§9.4) becomes an **app-layer** key map, not a backend one (c) |
| 3 | 32bpp top-down DIB blit as the only output primitive; per-blit GetDC/ReleaseDC or paint HDC | Single `blit(texture, x, y)` primitive; no GDI/vector ops | (e) GDI DIB path can be re-implemented with wgpu texture blits; original's SetDIBitsToDevice is an implementation detail, not a contract |
| 4 | SetCapture/ReleaseCapture cross-window policy; mouse event structs with button class 1–3 + extended msgs | Pointer events with: press/release/move/wheel, x/y client coords, button index, modifiers, capture state | winit PointerEvent + `set_cursor_grab`/`set_ime`-free mouse capture; button-2/3 extended messages are app-level (c) — the original synthesized them in-process; modern: use native button events directly |
| 5 | Focus-edge byte + broadcast custom 0x48F → app callback ("became visible/background"), consumed by tray logic | App-visible **window focus/visibility edge events** (per window + app-level) | winit Focused(bool) + Occluded events give the raw edges; the app-edge byte + callback is a small core-state machine to port (b) |
| 6 | Two timer mechanisms: windowless callback timers (SetTimer 4th-arg) + windowed id-0 menu timeout | Core: `timer_create(cb, ms, one_shot)` returning a handle; menu auto-close as a core UI feature | (e) any thread-safe timer wheel; the original's SetTimer-NULL mechanics are an (a) detail. Menu timeout is (b) framework UI behavior to keep |
| 7 | Appearance-owned cursors: %MSI 2bpp AND/XOR decode → CreateCursor, 20-slot cache, reset on skin install | Core owns cursor images (decoded bitmaps + hotspots); backend materializes them; cache invalidated on appearance install | wgpu cursor images (winit `set_cursor_image`) — decode logic is (b) and ports unchanged; cache is an (e) detail |
| 8 | Clipboard = CF_UNICODETEXT set/get only | Core clipboard = text set/get (+ optional native passthrough) | (e) winit `Clipboard` (text) is sufficient; original had no rich formats (a) |
| 9 | File drag-and-drop: OLE IDropTarget embedded per window, CF_HDROP, drop→open-file | Core: **drag-drop file-open event** (paths in) → app file-open path | winit `DroppedFile` events; the embedded-IDropTarget object model is an (a) detail. Open-on-drop is (c) app behavior |
| 10 | Tray icon: Shell_NotifyIconW + min-to-tray (SW_HIDE) + context menu (Minimize/ToTray/ShowFolder/Exit/NewWindow) + restore-on-activate | Core: tray state (icon, menu) + minimize-to-tray policy hook; quit-decision callback (quitDecision: app may veto) | (e) tray crate (Win32 NID underneath); the quit-decision callback + g_quitFlag loop contract is (b) — port as an `on_exit_requested -> bool` hook |
| 11 | OLE: OleInitialize(main), RegisterDragDrop per window, CoCreateInstance in-place view (app convenience) | **None required** for the backend contract (owner: no speculative contracts, D6) | (e) skip; the in-place-view object (CLSID_InPlaceFrame) is a legacy convenience — document, do not implement |
| 12 | DDE server (service=exe basename, topics System/WWW_OpenURL) — **dormant via inverted condition** (§11.2) | **None** — do not port the DDE server | PROPOSED: drop (no DDE in modern Windows; the KDX peer intent, if revived, should use a local IPC protocol of the reimplementation's own design). Record the original's protocol shape (topic names, payload flow) as historical evidence in the cross-reference docs |
| 13 | Thread bridge (PostThreadMessageW 0x4A0 + CS queue) — wired but never armed in this build | One main thread + completion marshalling (winit event-loop proxy) | (e) winit `run_on_updated_waker`/`proxy.send_event`; no custom thread in the modern backend (a: the original never even created threads in this build) |
| 14 | Native MessageBoxA for all fatal errors; MessageBeep for hotkeys | Core fatal-error callback (message string) + optional beep | (e) native dialog (or winit-free native call) at the error boundary; keep as a thin (e) adapter |
| 15 | WinMain CRT chain: osVersionCheck (Win95+) → lateApiResolve (7× GetProcAddress) → earlyInit (OleInitialize + DDE register + app callbacks) → appRun → message loop → shutdownApp(ExitProcess) | Startup = ordered init hooks + explicit shutdown; no OS-version gate needed | PROPOSED: keep the hook ordering (validate → resolve → init → run → shutdown) in the core; drop the Win95 gate and the late-API resolution (modern: static linking / no missing APIs) |
| 16 | Window classes: per-instance unique names ("%sstdwinskbclass%s" / "%sstdwinclass%s"), two WndProcs, utility window as system bus | One core window class + an optional hidden "bus" window only if a backend needs it (none do — the side channel of row 1 replaces it) | (e) single winit window class; the two-class design (a/b) collapses: all its duties are either core side-channel (row 1), tray (row 10), or menu-timer (row 6) |

### 14.1 What the modern haxial-win32 backend does NOT need to do

- No message pump re-implementation (winit owns the pump; the
  dual-mode/deferred logic becomes UserEvents).
- No GDI text, no GDI drawing (the original had none in the skin path).
- No DDE, no OLE in-place views, no CreateThread, no GDI font APIs.
- No HWND/HDC in any backend-independent signature (owner constraint,
  S3.0a): HWND/HDC remain inside the (e) layer; the core sees only
  window ids, rects, events, and blit calls.

### 14.2 S3.1–S3.5 readiness (from this audit)

- **S3.1 (core geometry + events)**: unblocked. Event models fully
  specified (§9), geometry functions §6.3, no platform dependency.
- **S3.2 (appearance install pipeline)**: unblocked. Post-install steps
  confirmed: winMetricsResync + cursorCacheReset (IAT-verified, S2) —
  modern: `install()` = decode → validate → swap → invalidate cursors
  + resync metrics (row 7).
- **S3.3 (widgets/painters)**: unblocked. Presentation = blit (§8);
  all painters already decoded (S2).
- **S3.4 (win32 backend)**: unblocked by this doc. The (e) column of
  §14 is the implementation checklist; the import inventory
  (imports.json) is the API-surface ceiling — 113 APIs, of which the
  modern backend touches roughly: window class/creation, message
  forwarding (via winit's own pump), DIB blit (or wgpu), cursor,
  clipboard, tray, DnD, timers (winit idle), error dialog. WINMM and
  WSOCK32 descriptors were empty build artifacts — **no audio/network
  in the original** (no speculative contracts needed; owner constraint
  satisfied).
- **S3.5 (editor app)**: unblocked. App-behavior inventory complete
  (rows 5/9/10/12/14/15; menu items, hotkeys, DnD-open, tray, first-run
  open).

## 15. Evidence gaps and preserved open items

1. **SLDR thumb-position discrepancy** — PRESERVED OPEN per owner
   directive (S2): render formula code-CONFIRMED as max/value
   (byte-verified), yet the v1 screenshot shows a mid-track thumb the
   code cannot produce for value ≤ 100. Resolution path unchanged:
   runtime capture of the original or a second build. This audit did
   not touch SLDR rendering.
2. `appEventDispatch` (0x43BB90) full decode — the styleCtx +0x10/14
   sink (key-tail events, New Window requests). S3.1 candidate; its
   inputs are fully specified (§7.2, §11.2) even though its body is not
   yet decoded.
3. `FUN_0044ad80` (key-command dispatcher) and `FUN_00447010` (the
   40-entry accelerator set, id 0x77) — app-UI level; not
   backend-critical. S3.5 candidate.
4. Posters of the extended mouse messages 0x203–0x209 — in-process
   (PROBABLE menu/tray tracking layer); not found in the audited
   PostMessageW set.
5. `g_threadBridgeEnabled/Tid` writers — no direct stores in .text;
   indirect-store or absent (dormant either way; §11.5).
6. `FUN_0041cc50/0x41d0b0` clipboard pair format IDs — PROBABLE
   CF_UNICODETEXT variant; not on a critical path.
7. `windowActivateUpdate` (0x40BE80) body — activate bookkeeping
   (focus ring / state byte); decompile pending (S3.3 cosmetic).
8. Provider-vtable globals 0x48D30C–41C (S2) — runtime-filled; unchanged.
9. The DDE topic strings vs the documented KDX protocol — literal
   comparison deferred to S3.1 (research/cross-reference follow-up).

## 16. S3.0a close-out

- Worklist W1–W12: **COMPLETE** (W10 enrichment: 31 function renames,
  35 global labels, 3 structures, 35 type applications, 8 prototypes,
  22 comments — all read-back verified; project saved).
- Deliverables: this doc; `data/win32/imports.json` (corrected);
  `data/win32/message-dispatch.json`, `resource-ownership.json`,
  `event-translation.json` (written alongside); symbol-ledger entries
  in doc 06; worklist checkpoint in `s30a-worklist.md`.
- No Rust code written, no final .hap format decisions, no binary
  modifications, no D1–D16 renumbering (S3.0a constraints honored).
- Next: **owner review** of this audit + D12–D16; then S3.1
  implementation authorization (S3.0 gate per s3-implementation-roadmap.md).

