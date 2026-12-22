"""Bildhauerei für den Helden: Formen als Folge von Schritten (Ellipsoid, Kurve, Quader, Rumpf …), weich verschmolzen,
von numba auf wenigen Kernen ausgewertet. Dazu Blech- und Seilbausteine, Verdeckung mit Strahlen und eine schnelle
Vorschau."""

import os

os.environ.setdefault("LAUT", "1")
os.environ.setdefault("NUMBA_NUM_THREADS", "6")
for k in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS"):
    os.environ.setdefault(k, "2")
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
if sys.platform == "win32":
    import ctypes
    from ctypes import wintypes as _w

    _k = ctypes.WinDLL("kernel32")
    _k.GetCurrentProcess.restype = _w.HANDLE
    _k.SetPriorityClass.argtypes = [_w.HANDLE, _w.DWORD]
    _k.SetPriorityClass(_k.GetCurrentProcess(), 0x40)

from .rauschen import fb, nz, vn, zellen
from .form import Form, spirale, spline
from .strahlen import Strahl, kugel, rahmen, verdeckung
from .netze import duenner, netz, normalen, saeubern, woelbung
from .vorschau import FARBE, blatt, zeig
