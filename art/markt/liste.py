"""Welche Modelle es gibt und der parallele Bau"""

import os
import time

import skraw
from figure import OUT
from .auslage import stand
from .hauswand import besen, zapfenreihe, zeug

J = dict(
    stand0=lambda: stand(4),
    stand1=lambda: stand(7),
    besen=besen,
    zeug=zeug,
    traufe0=lambda: zapfenreihe(1),
    traufe1=lambda: zapfenreihe(6),
)


def job(n):
    t = time.time()
    p = J[n]()
    skraw.write(os.path.join(OUT, n + ".skraw"), p)
    return n, time.time() - t, sum(len(x.tris) for x in p)
