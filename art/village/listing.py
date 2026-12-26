import os
import sys
import time

import skraw
from figure import OUT
from .logcabin import H0, H1, H2
from .yard import barrel, cart, crate, fence
from .lanterns import handlantern, lantern
from .square import well, bundle, raven, seatlog, stab

J = dict(
    house2=H2.parts,
    house0=H0.parts,
    house1=H1.parts,
    lantern=lantern,
    handlantern=handlantern,
    fence0=lambda: fence(3),
    fence1=lambda: fence(8),
    barrel=barrel,
    crate=crate,
    cart=cart,
    well=well,
    seatlog=seatlog,
    raven=raven,
    bundle=bundle,
    stab=stab,
)


def run(J, jobf):
    import multiprocessing as mp

    A = sys.argv[1:]
    L = [n for n in J if not A or n in A]
    with mp.Pool(min(int(os.environ.get("CORES", 7)), len(L))) as p:
        for n, t, k in p.imap_unordered(jobf, L):
            print("  %-10s %.0f s  %d triangles" % (n, t, k), flush=True)


def job(n):
    t = time.time()
    p = J[n]()
    skraw.write(os.path.join(OUT, n + ".skraw"), p)
    return n, time.time() - t, sum(len(x.tris) for x in p)
