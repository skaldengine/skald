"""Rechnet leise: nur auf den sparsamen Kernen und mit niedriger Priorität. Kindprozesse erben das. LAUT=1 schaltet es
ab."""

import os, sys

if sys.platform == "win32" and os.environ.get("LAUT") != "1":
    import ctypes
    from ctypes import wintypes as w

    k = ctypes.WinDLL("kernel32")
    k.GetCurrentProcess.restype = w.HANDLE
    k.SetProcessAffinityMask.argtypes = [w.HANDLE, ctypes.c_size_t]
    k.SetPriorityClass.argtypes = [w.HANDLE, w.DWORD]
    n = os.cpu_count() or 4
    m = max(n // 4, 2)  # die letzten Kerne sind bei Intel die Effizienzkerne
    k.SetProcessAffinityMask(k.GetCurrentProcess(), ((1 << m) - 1) << (n - m))
    k.SetPriorityClass(k.GetCurrentProcess(), 0x40)
elif sys.platform == "win32":
    # Windows drosselt Hintergrundarbeit auf die sparsamen Kerne; mit LAUT=1 gelten alle freigegebenen Kerne
    import ctypes

    k = ctypes.WinDLL("kernel32")
    k.GetCurrentProcess.restype = ctypes.c_void_p
    _q = (ctypes.c_ulong * 3)(1, 1, 0)
    k.SetProcessInformation(ctypes.c_void_p(k.GetCurrentProcess()), 4, ctypes.byref(_q), 12)
