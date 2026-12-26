import os

os.environ.setdefault("LOUD", "1")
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

from .noises import fb, nz, vn, cells
from .form import Form, spiral, spline
from .rays import Beam, ball, frame, occlusion
from .meshes import thinner, mesh, normals, clean, bulge
from .preview import COLOUR, leaf, show
