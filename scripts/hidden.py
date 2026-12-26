import ctypes, msvcrt, os, subprocess, sys
from ctypes import wintypes as w

NAME = "skald tries"
K = ctypes.WinDLL("kernel32", use_last_error=True)
U = ctypes.WinDLL("user32", use_last_error=True)
U.CreateDesktopW.restype = w.HANDLE
U.CreateDesktopW.argtypes = [w.LPCWSTR, ctypes.c_void_p, ctypes.c_void_p, w.DWORD, w.DWORD, ctypes.c_void_p]
K.WaitForSingleObject.argtypes = [w.HANDLE, w.DWORD]
K.GetExitCodeProcess.argtypes = [w.HANDLE, ctypes.POINTER(w.DWORD)]
ALL = 0x10000000
WITH_HANDLES = 0x100


class Startup(ctypes.Structure):
    _fields_ = [("size", w.DWORD), ("a", w.LPWSTR), ("desktop", w.LPWSTR), ("title", w.LPWSTR)]
    _fields_ += [("numbers", w.DWORD * 7), ("flags", w.DWORD), ("show", w.WORD), ("b", w.WORD), ("c", ctypes.c_void_p)]
    _fields_ += [("input", w.HANDLE), ("out", w.HANDLE), ("errors", w.HANDLE)]


class Started(ctypes.Structure):
    _fields_ = [("process", w.HANDLE), ("thread", w.HANDLE), ("pid", w.DWORD), ("tid", w.DWORD)]


def handle(stream):
    os.set_inheritable(stream.fileno(), True)
    h = msvcrt.get_osfhandle(stream.fileno())
    os.set_handle_inheritable(h, True)
    return h


def main():
    if len(sys.argv) < 2:
        sys.exit("usage: python scripts/hidden.py PROGRAM ARGUMENTS. Its windows open on a desktop that nobody sees")
    if not U.CreateDesktopW(NAME, None, None, 0, ALL, None):
        raise ctypes.WinError(ctypes.get_last_error())
    out, errors = handle(sys.stdout), handle(sys.stderr)
    with open(os.devnull) as nothing:
        start = Startup(desktop=NAME, flags=WITH_HANDLES, input=handle(nothing), out=out, errors=errors)
        start.size = ctypes.sizeof(start)
        done, line = Started(), ctypes.create_unicode_buffer(subprocess.list2cmdline(sys.argv[1:]))
        how = (None, None, True, subprocess.CREATE_NO_WINDOW, None, None)
        if not K.CreateProcessW(None, line, *how, ctypes.byref(start), ctypes.byref(done)):
            raise ctypes.WinError(ctypes.get_last_error())
    K.WaitForSingleObject(done.process, 0xFFFFFFFF)
    code = w.DWORD()
    K.GetExitCodeProcess(done.process, ctypes.byref(code))
    sys.exit(code.value)


main()
