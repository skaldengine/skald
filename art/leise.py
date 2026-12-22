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
