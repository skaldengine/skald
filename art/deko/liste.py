"""Welche Modelle es gibt und der parallele Bau"""

import os
import time

import skraw
from figure import OUT
from .drachen import mast, tor
from .fels import eisfall, klippe
from .hof import lichter, schaf, stumpf
from .ufer import boot, fischgestell, schlitten
from .windmuehle import fluegel, muehle

J = dict(
    klippe0=lambda: klippe(3, 4.6, 6.5, 2.6),
    klippe1=lambda: klippe(14, 3.4, 8.5, 2.7),
    klippe2=lambda: klippe(27, 5.4, 4.6, 3.0),
    eisfall=eisfall,
    muehle=muehle,
    fluegel=fluegel,
    mast=mast,
    holztor=tor,
    lichter0=lambda: lichter(1),
    lichter1=lambda: lichter(5, 14.0, 11),
    boot=boot,
    schlitten=schlitten,
    fischgestell=fischgestell,
    stumpf=stumpf,
    schaf0=lambda: schaf(2),
    schaf1=lambda: schaf(5),
)


def job(n):
    t = time.time()
    p = J[n]()
    skraw.write(os.path.join(OUT, n + ".skraw"), p)
    return n, time.time() - t, sum(len(x.tris) for x in p)
