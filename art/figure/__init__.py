import os, time

for k in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS"):
    os.environ[k] = "1"

from .skeleton import Rig, mirror
from .body import hand, plate, trunk
from .textile import DETAIL, cloth, fur, scatter
from .workbench import JOBS, OUT, build, whole, part, solid
