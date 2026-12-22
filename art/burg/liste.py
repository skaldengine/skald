"""Welche Modelle es gibt und der parallele Bau"""

import os
import time

import skraw
from figure import OUT
from .bogen import bruecke
from .feste import burg
from .wache import turm

J = dict(burg=burg, bruecke=bruecke, turm=turm)


def job(n):
    t = time.time()
    p = J[n]()
    skraw.write(os.path.join(OUT, n + ".skraw"), p)
    return n, time.time() - t, sum(len(x.tris) for x in p)
