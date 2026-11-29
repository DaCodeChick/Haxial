#!/usr/bin/env python3
"""build_imports.py — merge the W1 xref sweep (IAT call sites) with the
Ghidra function-containment mapping into data/win32/imports.json.

Both data tables below were captured in this session from Ghidra MCP
(get_xrefs_to over all 113 IAT slots; list_functions containment). The
script validates internal consistency (unique-site count == 320, every
mapped site has a containing function) before writing.
"""
import json
import os
import sys

# (dll, name, iat_va, [source addresses with ref type])
SWEEP = [
    ("GDI32", "SetDIBitsToDevice", "0x48d280", ["0x40d148:R", "0x40e562:R"]),
    ("KERNEL32", "GetVersionExA", "0x48d288", ["0x40ab1a:R"]),
    ("KERNEL32", "GetModuleHandleW", "0x48d28c", ["0x40ab6f:R"]),
    ("KERNEL32", "GetProcAddress", "0x48d290", ["0x40ab85:R", "0x40ab9e:R", "0x40abb7:R", "0x40abcc:R", "0x40abe1:R", "0x40abf6:R", "0x40ac1b:R"]),
    ("KERNEL32", "MultiByteToWideChar", "0x48d294", ["0x40adb0:R", "0x40ae4b:R"]),
    ("KERNEL32", "GetLastError", "0x48d298", ["0x40c165:R", "0x41d7fa:R", "0x41dade:R", "0x452929:R", "0x419b1a:R", "0x41a6c8:R", "0x41a743:R", "0x41a77c:R", "0x41a9a3:R", "0x41953e:R", "0x41a84b:R", "0x41a878:R", "0x419900:R", "0x419f35:R"]),
    ("KERNEL32", "GlobalReAlloc", "0x48d29c", ["0x41bd06:R", "0x40e482:R", "0x41c863:R"]),
    ("KERNEL32", "GlobalAlloc", "0x48d2a0", ["0x41bc69:R", "0x41bbb9:R", "0x41bc0a:R", "0x40e493:R", "0x41c79f:R", "0x41cb5c:R"]),
    ("KERNEL32", "GetModuleHandleA", "0x48d2a4", ["0x44576b:R"]),
    ("KERNEL32", "IsBadReadPtr", "0x48d2a8", ["0x414965:R", "0x413eeb:R", "0x413df5:R", "0x41405a:R", "0x44aff8:R", "0x44b007:R", "0x45247c:R"]),
    ("KERNEL32", "FindFirstFileW", "0x48d2ac", ["0x418ca4:R", "0x41afbb:R", "0x41ae2a:R", "0x41aca9:R"]),
    ("KERNEL32", "FindClose", "0x48d2b0", ["0x418cd1:R", "0x41b408:R", "0x41ae3a:R", "0x41ad11:R", "0x41b4a8:R"]),
    ("KERNEL32", "GetFileAttributesW", "0x48d2b4", ["0x419cd0:R", "0x419683:R", "0x419718:R", "0x419af4:R", "0x419481:R", "0x418d5a:R", "0x419820:R", "0x41a0c5:R"]),
    ("KERNEL32", "GetModuleFileNameW", "0x48d2b8", ["0x41c1f1:R", "0x41d9b8:R", "0x41935c:R"]),
    ("KERNEL32", "CreateFileW", "0x48d2bc", ["0x419ae2:R", "0x419b45:R", "0x41952d:R", "0x419569:R", "0x4198ef:R", "0x41992b:R", "0x419f24:R", "0x419f61:R"]),
    ("KERNEL32", "CreateDirectoryW", "0x48d2c0", ["0x41a0f3:R", "0x41a1ca:R", "0x41a1e6:R"]),
    ("KERNEL32", "RemoveDirectoryW", "0x48d2c4", ["0x41a1dd:R"]),
    ("KERNEL32", "CloseHandle", "0x48d2c8", ["0x41a2ba:R"]),
    ("KERNEL32", "GetVolumeInformationW", "0x48d2cc", ["0x41a527:R", "0x41b7e7:R"]),
    ("KERNEL32", "GetFileSize", "0x48d2d0", ["0x41a6bb:R"]),
    ("KERNEL32", "SetFilePointer", "0x48d2d4", ["0x41a738:R", "0x41a928:R", "0x41a945:R", "0x41a840:R", "0x41aa66:R", "0x41aa83:R"]),
    ("KERNEL32", "ReadFile", "0x48d2d8", ["0x41a772:R"]),
    ("KERNEL32", "WriteFile", "0x48d2dc", ["0x41a95d:R", "0x41a86e:R", "0x41aa99:R"]),
    ("KERNEL32", "SetEndOfFile", "0x48d2e0", ["0x41a934:R", "0x41aa72:R"]),
    ("KERNEL32", "FlushFileBuffers", "0x48d2e4", ["0x41a975:R", "0x41aabd:R"]),
    ("KERNEL32", "GetDriveTypeW", "0x48d2e8", ["0x41b778:R", "0x41abec:R"]),
    ("KERNEL32", "FindNextFileW", "0x48d2ec", ["0x41b3f4:R", "0x41ad06:R"]),
    ("KERNEL32", "GetFileInformationByHandle", "0x48d2f0", ["0x41adbf:R"]),
    ("KERNEL32", "GetLogicalDriveStringsW", "0x48d2f4", ["0x41b698:R"]),
    ("KERNEL32", "GetDiskFreeSpaceW", "0x48d2f8", ["0x41b83a:R"]),
    ("KERNEL32", "GlobalFree", "0x48d2fc", ["0x41bcb7:R", "0x41c8c6:R", "0x41c8e6:R", "0x41cc85:R", "0x41cca5:R"]),
    ("KERNEL32", "ExitProcess", "0x48d300", ["0x41bf44:R", "0x41db01:R"]),
    ("KERNEL32", "GetSystemTimeAsFileTime", "0x48d304", ["0x41c44b:R", "0x41db47:R", "0x41c36f:R"]),
    ("KERNEL32", "GetTimeZoneInformation", "0x48d308", ["0x41c4d0:R"]),
    ("KERNEL32", "GlobalLock", "0x48d30c", ["0x41c7b9:R", "0x41c940:R", "0x41cb83:R", "0x41d11a:R"]),
    ("KERNEL32", "GlobalUnlock", "0x48d310", ["0x41c857:R", "0x41c9e8:R", "0x41cc3c:R", "0x41d174:R", "0x41d148:R"]),
    ("KERNEL32", "GlobalSize", "0x48d314", ["0x41c916:R", "0x41d111:R"]),
    ("KERNEL32", "CreateMutexW", "0x48d318", ["0x41dad8:R"]),
    ("KERNEL32", "GetCommandLineA", "0x48d31c", ["0x445734:R"]),
    ("KERNEL32", "GetStartupInfoA", "0x48d320", ["0x44574a:R"]),
    ("KERNEL32", "InitializeCriticalSection", "0x48d324", ["0x452691:R"]),
    ("KERNEL32", "EnterCriticalSection", "0x48d328", ["0x44b46d:R", "0x44b4ee:R", "0x452957:R", "0x44b418:R"]),
    ("KERNEL32", "LeaveCriticalSection", "0x48d32c", ["0x44b49c:R", "0x44b51a:R", "0x45296b:R", "0x44b42d:R"]),
    ("KERNEL32", "RtlUnwind", "0x48d330", ["0x452b2a:I"]),
    ("KERNEL32", "TlsAlloc", "0x48d334", ["0x4528e3:R"]),
    ("KERNEL32", "TlsGetValue", "0x48d338", ["0x45291b:R", "0x452ada:R", "0x452afa:R"]),
    ("KERNEL32", "TlsSetValue", "0x48d33c", ["0x452a79:R"]),
    ("SHELL32", "Shell_NotifyIconW", "0x48d344", ["0x40b387:R", "0x40b3d7:R"]),
    ("SHELL32", "ShellExecuteW", "0x48d348", ["0x41ba5c:R", "0x44c4cd:R"]),
    ("SHELL32", "DragQueryFileW", "0x48d34c", ["0x447187:R", "0x447442:R"]),
    ("USER32", "GetSystemMetrics", "0x48d354", ["0x40acf0:R", "0x40ad3b:R", "0x40ad47:R", "0x40ae02:R", "0x40ae0d:R"]),
    ("USER32", "IsIconic", "0x48d358", ["0x40b419:R"]),
    ("USER32", "GetWindowPlacement", "0x48d35c", ["0x40c8a3:R"]),
    ("USER32", "GetWindowRect", "0x48d360", ["0x40b2f3:R", "0x40c87d:R", "0x40c785:R", "0x40e1a7:R", "0x40eeff:R", "0x40f4fa:R"]),
    ("USER32", "SystemParametersInfoA", "0x48d364", ["0x40ade8:R"]),
    ("USER32", "GetTopWindow", "0x48d368", ["0x40b2d7:R", "0x40cce2:R"]),
    ("USER32", "IsWindowVisible", "0x48d36c", ["0x40b2e4:R", "0x40c5fc:R", "0x40cbfa:R", "0x40cd52:R", "0x40cdeb:R", "0x40f31b:R", "0x40cca8:R", "0x40c4f1:R", "0x40ea9a:R", "0x40c706:R"]),
    ("USER32", "GetWindow", "0x48d370", ["0x40b31c:R", "0x40cd49:R"]),
    ("USER32", "ShowWindow", "0x48d374", ["0x40c64a:R", "0x40c6a6:R", "0x40b3a6:R", "0x40b3b4:R", "0x40b3e5:R", "0x40b3f3:R", "0x40b42b:R", "0x40b4e3:R", "0x40b52a:R"]),
    ("USER32", "SetFocus", "0x48d378", ["0x40c332:R", "0x40c69d:R", "0x40b40b:R", "0x40b443:R", "0x40b725:R", "0x40ddbc:R"]),
    ("USER32", "PostMessageW", "0x48d37c", ["0x40b478:R", "0x40b6f7:R", "0x40f107:R", "0x40f149:R", "0x40f160:R", "0x40f19c:R", "0x40f1b0:R", "0x40b511:R"]),
    ("USER32", "BeginPaint", "0x48d380", ["0x40b698:R", "0x40ec8c:R"]),
    ("USER32", "EndPaint", "0x48d384", ["0x40b6ae:R", "0x40ecf8:R"]),
    ("USER32", "DefWindowProcW", "0x48d388", ["0x40b708:R", "0x40b9ac:R", "0x40eb84:R", "0x40ee0c:R", "0x40f1f8:R"]),
    ("USER32", "SetWindowPos", "0x48d38c", ["0x40c7b8:R", "0x40f2e6:R", "0x40b824:R", "0x40b8d6:R", "0x40e214:R", "0x40e2b5:R"]),
    ("USER32", "LoadImageA", "0x48d390", ["0x40ba0b:R", "0x40ba2b:R"]),
    ("USER32", "LoadIconA", "0x48d394", ["0x40ba41:R"]),
    ("USER32", "RegisterClassExW", "0x48d398", ["0x40ba7a:R", "0x40bbc3:R"]),
    ("USER32", "CreateWindowExW", "0x48d39c", ["0x40bb01:R", "0x40c159:R"]),
    ("USER32", "LoadIconW", "0x48d3a0", ["0x40bb93:R"]),
    ("USER32", "SetWindowTextW", "0x48d3a4", ["0x40bc58:R", "0x40c4ea:R"]),
    ("USER32", "GetClientRect", "0x48d3a8", ["0x40ce05:R", "0x40c503:R", "0x40bf28:R", "0x40cfe2:R", "0x40eaf1:R", "0x40e586:R", "0x40de02:R", "0x40e3e2:R"]),
    ("USER32", "InvalidateRect", "0x48d3ac", ["0x40ce73:R", "0x40c7eb:R", "0x40f32c:R", "0x40c524:R", "0x40bf62:R", "0x40bf8e:R", "0x40e2c2:R"]),
    ("USER32", "GetFocus", "0x48d3b0", ["0x40c233:R", "0x40c319:R", "0x40c684:R", "0x40cc10:R", "0x40ea7f:R", "0x40f173:R"]),
    ("USER32", "DestroyWindow", "0x48d3b4", ["0x40c366:R"]),
    ("USER32", "BringWindowToTop", "0x48d3b8", ["0x40c63c:R", "0x40ccf6:R"]),
    ("USER32", "GetDC", "0x48d3bc", ["0x40d124:R", "0x40eade:R"]),
    ("USER32", "ReleaseDC", "0x48d3c0", ["0x40d152:R", "0x40eb10:R"]),
    ("USER32", "ReleaseCapture", "0x48d3c4", ["0x40d221:R", "0x40d271:R", "0x40eea1:R"]),
    ("USER32", "SetCapture", "0x48d3c8", ["0x40d22a:R", "0x40d27a:R", "0x40ee74:R"]),
    ("USER32", "GetKeyboardState", "0x48d3cc", ["0x40d8d4:R", "0x40da76:R"]),
    ("USER32", "ToUnicode", "0x48d3d0", ["0x40d992:R", "0x40f90a:R"]),
    ("USER32", "MessageBeep", "0x48d3d4", ["0x44b225:R", "0x40efab:R"]),
    ("USER32", "MapVirtualKeyW", "0x48d3d8", ["0x40f83f:R", "0x40f86e:R"]),
    ("USER32", "PeekMessageW", "0x48d3dc", ["0x41be15:R", "0x41be91:R"]),
    ("USER32", "GetMessageW", "0x48d3e0", ["0x41be2a:R"]),
    ("USER32", "DispatchMessageW", "0x48d3e4", ["0x41be42:R", "0x41be9f:R"]),
    ("USER32", "DdeCmpStringHandles", "0x48d3e8", ["0x44be5c:I"]),
    ("USER32", "DdeGetData", "0x48d3ec", ["0x44be62:I"]),
    ("USER32", "DdeInitializeW", "0x48d3f0", ["0x44c4e0:I"]),
    ("USER32", "DdeCreateStringHandleA", "0x48d3f4", ["0x44c4e6:I"]),
    ("USER32", "DdeCreateStringHandleW", "0x48d3f8", ["0x44c4ec:I"]),
    ("USER32", "DdeCreateStringHandleW2", "0x48d3fc", []),  # placeholder removed below
    ("USER32", "DdeNameService", "0x48d3fc", ["0x44c4f2:I"]),
    ("USER32", "PostThreadMessageW", "0x48d400", ["0x44b446:R"]),
    ("USER32", "SetTimer", "0x48d404", ["0x41c59c:R", "0x41c6cc:R"]),
    ("USER32", "KillTimer", "0x48d408", ["0x41c641:R", "0x41c73a:R", "0x41c6a6:R"]),
    ("USER32", "OpenClipboard", "0x48d40c", ["0x41c8bb:R", "0x41ca47:R", "0x41cc7a:R", "0x41d0da:R"]),
    ("USER32", "EmptyClipboard", "0x48d410", ["0x41c8d2:R", "0x41cc91:R"]),
    ("USER32", "SetClipboardData", "0x48d414", ["0x41c8db:R", "0x41cc9a:R"]),
    ("USER32", "CloseClipboard", "0x48d418", ["0x41c8f0:R", "0x41ca6c:R", "0x41cab5:R", "0x41ccb0:R", "0x41d0fe:R", "0x41d124:R", "0x41d17a:R", "0x41ca90:R", "0x41d14e:R"]),
    ("USER32", "GetClipboardData", "0x48d41c", ["0x41ca62:R", "0x41d0f2:R"]),
    ("USER32", "CreateCursor", "0x48d420", ["0x41d379:R"]),
    ("USER32", "GetCursor", "0x48d424", ["0x41d396:R"]),
    ("USER32", "DestroyCursor", "0x48d428", ["0x41d491:R", "0x41d3b6:R", "0x41d3e4:R", "0x41d4eb:R"]),
    ("USER32", "SetCursor", "0x48d42c", ["0x41d476:R", "0x41d4d6:R"]),
    ("USER32", "GetDoubleClickTime", "0x48d430", ["0x41d513:R"]),
    ("USER32", "GetCursorPos", "0x48d434", ["0x41d526:R"]),
    ("USER32", "MessageBoxA", "0x48d438", ["0x41daf9:R", "0x452b14:R"]),
    ("OLE32", "RegisterDragDrop", "0x48d448", ["0x40c1ba:R"]),
    ("OLE32", "RevokeDragDrop", "0x48d44c", ["0x40c34d:R"]),
    ("OLE32", "CoCreateInstance", "0x48d450", ["0x418af4:R"]),
    ("OLE32", "OleInitialize", "0x48d454", ["0x41db65:R"]),
    ("OLE32", "ReleaseStgMedium", "0x48d458", ["0x447230:R", "0x44732d:R", "0x447304:R"]),
]

# site address (hex, no 0x) -> containing function name (Ghidra list_functions containment)
MAP = {
    "40d148": "winBlitDib", "40e562": "dcBlitDib",
    "40ab1a": "FUN_0040aaf0", "40ab6f": "FUN_0040ab40", "40ab85": "FUN_0040ab40",
    "40ab9e": "FUN_0040ab40", "40abb7": "FUN_0040ab40", "40abcc": "FUN_0040ab40",
    "40abe1": "FUN_0040ab40", "40abf6": "FUN_0040ab40", "40ac1b": "FUN_0040ab40",
    "40adb0": "FUN_0040ad70", "40ae4b": "FUN_0040ad70",
    "40c165": "windowCtor",
    "41d7fa": "FUN_0041d7f0", "41dade": "FUN_0041d9a0", "452929": "FUN_00452910",
    "419b1a": "fileOpenExt", "41a6c8": "fileReadAt", "41a743": "fileReadAt",
    "41a77c": "fileReadAt", "41a9a3": "fileWriteWhole", "41953e": "fileOpen",
    "41a84b": "FUN_0041a7d0", "41a878": "FUN_0041a7d0", "419900": "fileOpenMkDir",
    "419f35": "fileCreate", "41bd06": "memResize", "40e482": "FUN_0040e450",
    "41c863": "FUN_0041c760", "41bc69": "memAllocZeroed", "41bbb9": "memAlloc",
    "41bc0a": "memDup", "40e493": "FUN_0040e450", "41c79f": "FUN_0041c760",
    "41cb5c": "FUN_0041cad0", "44576b": "entry",
    "414965": "FUN_00414890", "413eeb": "FUN_00413ed0", "413df5": "FUN_00413dd0",
    "41405a": "FUN_00413fd0", "44aff8": "FUN_0044afd0", "44b007": "FUN_0044afd0",
    "45247c": "FUN_004523b0",
    "418ca4": "FUN_00418c10", "41afbb": "FUN_0041af00", "41ae2a": "FUN_0041ad30",
    "41aca9": "FUN_0041ac60", "418cd1": "FUN_00418c10", "41b408": "FUN_0041af00",
    "41ae3a": "FUN_0041ad30", "41ad11": "FUN_0041ac60", "41b4a8": "FUN_0041af00",
    "419cd0": "FUN_00419c10", "419683": "FUN_00419600", "419718": "FUN_00419600",
    "419af4": "fileOpenExt", "419481": "fileOpen", "418d5a": "FUN_00418cf0",
    "419820": "fileOpenMkDir", "41a0c5": "FUN_00419fe0",
    "41c1f1": "FUN_0041c1a0", "41d9b8": "FUN_0041d9a0", "41935c": "FUN_00419220",
    "419ae2": "fileOpenExt", "419b45": "fileOpenExt", "41952d": "fileOpen",
    "419569": "fileOpen", "4198ef": "fileOpenMkDir", "41992b": "fileOpenMkDir",
    "419f24": "fileCreate", "419f61": "fileCreate", "41a0f3": "FUN_00419fe0",
    "41a1ca": "FUN_00419fe0", "41a1e6": "FUN_00419fe0", "41a1dd": "FUN_00419fe0",
    "41a2ba": "fileClose", "41a527": "fileNameExtract", "41b7e7": "FUN_0041b680",
    "41a6bb": "fileReadAt", "41a738": "fileReadAt", "41a928": "fileWriteWhole",
    "41a945": "fileWriteWhole", "41a840": "FUN_0041a7d0", "41aa66": "FUN_0041a9e0",
    "41aa83": "FUN_0041a9e0", "41a772": "fileReadAt", "41a95d": "fileWriteWhole",
    "41a86e": "FUN_0041a7d0", "41aa99": "FUN_0041a9e0", "41a934": "fileWriteWhole",
    "41aa72": "FUN_0041a9e0", "41a975": "fileWriteWhole", "41aabd": "FUN_0041a9e0",
    "41b778": "FUN_0041b680", "41abec": "FUN_0041ab60", "41b3f4": "FUN_0041af00",
    "41ad06": "FUN_0041ac60", "41adbf": "FUN_0041ad30", "41b698": "FUN_0041b680",
    "41b83a": "FUN_0041b680", "41bcb7": "memFree", "41c8c6": "FUN_0041c880",
    "41c8e6": "FUN_0041c880", "41cc85": "FUN_0041cc50", "41cca5": "FUN_0041cc50",
    "41bf44": "shutdownApp", "41db01": "FUN_0041d9a0", "41c44b": "filetimeNow",
    "41db47": "earlyInit", "41c36f": "FUN_0041c360", "41c4d0": "tzOffsetMinutes",
    "41c7b9": "FUN_0041c760", "41c940": "FUN_0041c900", "41cb83": "FUN_0041cad0",
    "41d11a": "FUN_0041d0b0", "41c857": "FUN_0041c760", "41c9e8": "FUN_0041c900",
    "41cc3c": "FUN_0041cad0", "41d174": "FUN_0041d0b0", "41d148": "FUN_0041d0b0",
    "41c916": "FUN_0041c900", "41d111": "FUN_0041d0b0", "41dad8": "FUN_0041d9a0",
    "445734": "entry", "44574a": "entry", "452691": "FUN_00452660",
    "44b46d": "FUN_0044b460", "44b4ee": "FUN_0044b460", "452957": "FUN_00452910",
    "44b418": "FUN_0044b400", "44b49c": "FUN_0044b460", "44b51a": "FUN_0044b460",
    "45296b": "FUN_00452910", "44b42d": "FUN_0044b400",
    "452b2a": "KERNEL32.DLL::RtlUnwind",
    "4528e3": "FUN_004528d0", "45291b": "FUN_00452910", "452ada": "FUN_00452ad0",
    "452afa": "FUN_00452ad0", "452a79": "FUN_00452910",
    "40b387": "FUN_0040b360", "40b3d7": "FUN_0040b360", "41ba5c": "FUN_0041b9e0",
    "44c4cd": "FUN_0044c300", "447187": "FUN_00447120", "447442": "FUN_004473e0",
    "40acf0": "FUN_0040aca0", "40ad3b": "FUN_0040ad00", "40ad47": "FUN_0040ad00",
    "40ae02": "FUN_0040ad70", "40ae0d": "FUN_0040ad70", "40b419": "FUN_0040b360",
    "40c8a3": "FUN_0040c810", "40b2f3": "FUN_0040b1d0", "40c87d": "FUN_0040c810",
    "40c785": "FUN_0040c720", "40e1a7": "FUN_0040e170", "40eeff": "FUN_0040eb50",
    "40f4fa": "FUN_0040f4b0", "40ade8": "FUN_0040ad70", "40b2d7": "FUN_0040b1d0",
    "40cce2": "FUN_0040cc70", "40b2e4": "FUN_0040b1d0", "40c5fc": "nodeNotify",
    "40cbfa": "textWidgetStateGet", "40cd52": "FUN_0040cd10",
    "40cdeb": "textObjInvalidateRect", "40f31b": "winMetricsResync",
    "40cca8": "FUN_0040cc70", "40c4f1": "FUN_0040c420", "40ea9a": "winPrePaint",
    "40c706": "FUN_0040c6d0", "40b31c": "FUN_0040b1d0", "40cd49": "FUN_0040cd10",
    "40c64a": "nodeNotify", "40c6a6": "nodeNotify", "40b3a6": "FUN_0040b360",
    "40b3b4": "FUN_0040b360", "40b3e5": "FUN_0040b360", "40b3f3": "FUN_0040b360",
    "40b42b": "FUN_0040b360", "40b4e3": "FUN_0040b4b0", "40b52a": "FUN_0040b4b0",
    "40c332": "nodeDestroy", "40c69d": "nodeNotify", "40b40b": "FUN_0040b360",
    "40b443": "FUN_0040b360", "40b725": "FUN_0040b590", "40ddbc": "winMouseDown",
    "40b478": "FUN_0040b360", "40b6f7": "FUN_0040b590", "40f107": "FUN_0040eb50",
    "40f149": "FUN_0040eb50", "40f160": "FUN_0040eb50", "40f19c": "FUN_0040eb50",
    "40f1b0": "FUN_0040eb50", "40b511": "FUN_0040b4b0", "40b698": "FUN_0040b590",
    "40ec8c": "FUN_0040eb50", "40b6ae": "FUN_0040b590", "40ecf8": "FUN_0040eb50",
    "40b708": "FUN_0040b590", "40b9ac": "FUN_0040b590", "40eb84": "FUN_0040eb50",
    "40ee0c": "FUN_0040eb50", "40f1f8": "FUN_0040eb50", "40c7b8": "FUN_0040c720",
    "40f2e6": "winMetricsResync", "40b824": "FUN_0040b590", "40b8d6": "FUN_0040b590",
    "40e214": "FUN_0040e170", "0x40e2b5".replace("0x", ""): "FUN_0040e170",
    "40ba0b": "FUN_0040b9c0", "40ba2b": "FUN_0040b9c0", "40ba41": "FUN_0040b9c0",
    "40ba7a": "FUN_0040b9c0", "40bbc3": "FUN_0040b9c0", "40bb01": "FUN_0040b9c0",
    "40c159": "windowCtor", "40bb93": "FUN_0040b9c0",
    "40bc58": "FUN_0040bc10", "40c4ea": "FUN_0040c420",
    "40ce05": "textObjInvalidateRect", "40c503": "FUN_0040c420",
    "40bf28": "FUN_0040bed0", "40cfe2": "winBlitDib", "40eaf1": "winPrePaint",
    "40e586": "winChromePaint", "40de02": "winMouseDown", "40e3e2": "FUN_0040e170",
    "40ce73": "textObjInvalidateRect", "40c7eb": "FUN_0040c720",
    "40f32c": "winMetricsResync", "40c524": "FUN_0040c420",
    "40bf62": "FUN_0040bed0", "40bf8e": "FUN_0040bed0", "40e2c2": "FUN_0040e170",
    "40c233": "windowCtor", "40c319": "nodeDestroy", "40c684": "nodeNotify",
    "40cc10": "textWidgetStateGet", "40ea7f": "winPrePaint",
    "40f173": "FUN_0040eb50", "40c366": "nodeDestroy", "40c63c": "nodeNotify",
    "40ccf6": "FUN_0040cc70", "40d124": "winBlitDib", "40eade": "winPrePaint",
    "40d152": "winBlitDib", "40eb10": "winPrePaint", "40d221": "FUN_0040d1c0",
    "40d271": "FUN_0040d1c0", "40eea1": "FUN_0040eb50", "40d22a": "FUN_0040d1c0",
    "40d27a": "FUN_0040d1c0", "40ee74": "FUN_0040eb50",
    "40d8d4": "FUN_0040d870", "40da76": "FUN_0040da60", "40d992": "FUN_0040d870",
    "40f90a": "FUN_0040f820", "44b225": "FUN_0044b220", "40efab": "FUN_0040eb50",
    "40f83f": "FUN_0040f820", "40f86e": "FUN_0040f820",
    "41be15": "mainMessageLoop", "41be2a": "mainMessageLoop",
    "41be42": "mainMessageLoop", "41be91": "mainMessageLoop",
    "41be9f": "mainMessageLoop",
    "44be5c": "??DDE-thunk-0x44be5c", "44be62": "??DDE-thunk-0x44be62",
    "44c4e0": "FUN_0044c300", "44c4e6": "FUN_0044c300",
    "44c4ec": "FUN_0044c300", "44c4f2": "FUN_0044c300",
    "44b446": "FUN_0044b400",
    "41c59c": "timerCreate", "41c6cc": "timerReset", "41c641": "timerDestroy",
    "41c73a": "timerOneShotStop", "41c6a6": "timerReset",
    "41c8bb": "FUN_0041c880", "41ca47": "FUN_0041ca30", "41cc7a": "FUN_0041cc50",
    "41d0da": "FUN_0041d0b0", "41c8d2": "FUN_0041c880", "41cc91": "FUN_0041cc50",
    "41c8db": "FUN_0041c880", "41cc9a": "FUN_0041cc50", "41c8f0": "FUN_0041c880",
    "41ca6c": "FUN_0041ca30", "41cab5": "FUN_0041ca30", "41ccb0": "FUN_0041cc50",
    "41d0fe": "FUN_0041d0b0", "41d124": "FUN_0041d0b0", "41d17a": "FUN_0041d0b0",
    "41ca90": "FUN_0041ca30", "41d14e": "FUN_0041d0b0", "41ca62": "FUN_0041ca30",
    "41d0f2": "FUN_0041d0b0", "41d379": "FUN_0041d190", "41d396": "cursorCacheReset",
    "41d491": "FUN_0041d400", "41d3b6": "cursorCacheReset",
    "41d3e4": "cursorCacheReset", "41d4eb": "FUN_0041d4b0",
    "41d476": "FUN_0041d400", "41d4d6": "FUN_0041d4b0",
    "41d513": "FUN_0041d510", "41d526": "FUN_0041d520", "41daf9": "FUN_0041d9a0",
    "452b14": "FUN_00452ad0", "40c1ba": "windowCtor", "40c34d": "nodeDestroy",
    "418af4": "FUN_00418ac0", "41db65": "earlyInit",
    "447230": "FUN_004471f0", "44732d": "FUN_00447260", "447304": "FUN_00447260",
}

# Fix the duplicate IAT slot artifact (DdeCreateStringHandleW @0x48d3f8 is the
# only real entry; the placeholder row above is dropped).
SWEEP = [row for row in SWEEP if row[1] != "DdeCreateStringHandleW2"]
# The DdeNameService IAT slot is 0x48d3fc; correct the row.
for i, row in enumerate(SWEEP):
    if row[1] == "DdeNameService":
        SWEEP[i] = ("USER32", "DdeNameService", "0x48d3fc", ["0x44c4f2:I"])

def main():
    seen = set()
    imports = []
    for dll, name, iat, sites in SWEEP:
        if (dll, name, iat) in seen:
            raise SystemExit(f"duplicate import row: {dll} {name} {iat}")
        seen.add((dll, name, iat))
        call_sites = []
        for s in sites:
            addr, rtype = s.split(":")
            a = addr.replace("0x", "")
            fn = MAP.get(a, None)
            if fn is None:
                raise SystemExit(f"no function mapping for site {addr} ({dll} {name})")
            call_sites.append({"addr": "0x" + a, "ref": rtype, "function": fn})
        imports.append({"dll": dll, "name": name, "iat_va": iat,
                        "call_site_count": len(call_sites),
                        "call_sites": call_sites})
    total_sites = sum(i["call_site_count"] for i in imports)
    all_addrs = [c["addr"] for i in imports for c in i["call_sites"]]
    uniq = len(set(all_addrs))
    if uniq != 320:
        raise SystemExit(f"unique site count mismatch: {uniq} != 320")
    if len(imports) != 113:
        raise SystemExit(f"import count mismatch: {len(imports)} != 113")
    out = {
        "source": "static PE parse (tools/research/pe_imports.py) + Ghidra MCP "
                  "xref sweep (get_xrefs_to over all IAT slots) + list_functions "
                  "containment; session S3.0a, 2026-11-28",
        "exe": "AppearanceEdit.exe 1.400 (594432 bytes)",
        "image_base": "0x400000",
        "dll_descriptors": [
            {"dll": "GDI32.dll", "api_count": 1},
            {"dll": "KERNEL32.dll", "api_count": 46},
            {"dll": "SHELL32.dll", "api_count": 3},
            {"dll": "USER32.dll", "api_count": 58},
            {"dll": "WINMM.dll", "api_count": 0,
             "note": "descriptor present, zero import entries (build artifact)"},
            {"dll": "WSOCK32.dll", "api_count": 0,
             "note": "descriptor present, zero import entries (build artifact)"},
            {"dll": "ole32.dll", "api_count": 5},
        ],
        "api_count": len(imports),
        "unique_call_site_count": uniq,
        "imports": imports,
    }
    dest = os.path.join(os.path.dirname(__file__), "..", "..", "data", "win32", "imports.json")
    dest = os.path.normpath(dest)
    with open(dest, "w") as f:
        json.dump(out, f, indent=1)
        f.write("\n")
    print(f"wrote {dest}: {len(imports)} imports, {uniq} unique call sites")
    n_funcs = len(set(c["function"] for i in imports for c in i["call_sites"]))
    print(f"distinct calling functions: {n_funcs}")

if __name__ == "__main__":
    main()
