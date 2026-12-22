"""Baut ein Modell der Liste und schreibt es"""

import os
import time

import skraw
from figure import OUT
from .gestein import MATS, STONES, stein
from .kiefern import kiefer


def job(a):
    kind, n = a
    t = time.time()
    if kind == "b":
        parts = kiefer(*n[1:])
        name = n[0]
    else:
        f, lo, hi, h = STONES[n]
        x = stein(n, f, lo, hi, h)()
        x.mat = MATS.get(n, "ruin")
        parts = [x]
        name = n
    skraw.write(os.path.join(OUT, name + ".skraw"), parts)
    return name, time.time() - t
