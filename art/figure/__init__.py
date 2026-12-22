"""Gemeinsames für Figuren: Skelett, Rumpf, Hände, Stoffbahnen, Fell, Knochengewichte, paralleler Bau.
Vorne = −z, rechts = +x, oben = +y, Maße einer 1,80-m-Figur."""

import os, time

for k in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS"):
    os.environ[k] = "1"

from .skelett import Rig, mirror
from .koerper import hand, plate, trunk
from .stoff import DETAIL, cloth, fur, scatter
from .werkbank import JOBS, OUT, build, ganz, part, solid
