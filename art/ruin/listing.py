import os
import time

import skraw
from figure import OUT
from .rockwork import MATS, STONES, stone
from .pines import pine


def job(a):
    kind, n = a
    t = time.time()
    if kind == "b":
        parts = pine(*n[1:])
        name = n[0]
    else:
        f, lo, hi, h = STONES[n]
        x = stone(n, f, lo, hi, h)()
        x.mat = MATS.get(n, "ruin")
        parts = [x]
        name = n
    skraw.write(os.path.join(OUT, name + ".skraw"), parts)
    return name, time.time() - t
