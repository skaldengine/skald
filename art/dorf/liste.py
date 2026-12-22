"""Alle Modelle des Dorfs und der parallele Bau"""

import os
import sys
import time

import skraw
from figure import OUT
from .blockhaus import H0, H1, H2
from .hof import fass, karren, kiste, zaun
from .laternen import handlaterne, laterne
from .platz import brunnen, buendel, rabe, sitzstamm, stab

J = dict(
    haus2=H2.teile,
    haus0=H0.teile,
    haus1=H1.teile,
    laterne=laterne,
    handlaterne=handlaterne,
    zaun0=lambda: zaun(3),
    zaun1=lambda: zaun(8),
    fass=fass,
    kiste=kiste,
    karren=karren,
    brunnen=brunnen,
    sitzstamm=sitzstamm,
    rabe=rabe,
    buendel=buendel,
    stab=stab,
)


def lauf(J, jobf):
    import multiprocessing as mp

    A = sys.argv[1:]
    L = [n for n in J if not A or n in A]
    with mp.Pool(min(int(os.environ.get("KERNE", 7)), len(L))) as p:
        for n, t, k in p.imap_unordered(jobf, L):
            print("  %-10s %.0f s  %d Dreiecke" % (n, t, k), flush=True)


def job(n):
    t = time.time()
    p = J[n]()
    skraw.write(os.path.join(OUT, n + ".skraw"), p)
    return n, time.time() - t, sum(len(x.tris) for x in p)
