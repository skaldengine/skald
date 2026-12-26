import ctypes
import threading
import time
from pathlib import Path

READ, EXISTING = 0x80000000, 3
SHARE_READ = 1


def far(path):
    return Path("\\\\?\\" + str(path))


class Hold:
    def __init__(self, path, share=0):
        api = ctypes.WinDLL("kernel32", use_last_error=True)
        api.CreateFileW.restype = ctypes.c_void_p
        self.close = lambda h: api.CloseHandle(ctypes.c_void_p(h))
        self.handle = api.CreateFileW(str(far(path)), READ, share, None, EXISTING, 0x80, None)
        if self.handle in (None, ctypes.c_void_p(-1).value):
            raise ctypes.WinError(ctypes.get_last_error())

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close(self.handle)


class Scanner(threading.Thread):
    def __init__(self, store):
        super().__init__(daemon=True)
        self.store, self.runs, self.seen = store, True, set()

    def run(self):
        while self.runs:
            for path in [p for p in far(self.store).rglob("*") if p.is_file()]:
                if path in self.seen or len(self.seen) > 40:
                    continue
                try:
                    with Hold(str(path)[4:], SHARE_READ):
                        self.seen.add(path)
                        time.sleep(0.15)
                except OSError:
                    pass

    def stop(self):
        self.runs = False
        self.join()
        return len(self.seen)
