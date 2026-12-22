"""Alle Modelle der Arena mit ihren Maßen"""

import os
import time

import skraw
from figure import OUT, solid
from ruine import IDENT
from .bauten import altar, fels, mauer, monolith, saeule, tor, trommel
from .boden import platz
from .gestein import stein
from .relikte import altes_schwert, banner, schale, schild, zapfen


def st_(name, f, lo, hi, h, mat="granit"):
    return lambda: [stein(f, lo, hi, h, mat)]


def men(s, H, w, t, lean):
    f, g = monolith(s, H, w, t, lean)
    b = (-w - 0.5, -0.5, -t - 0.25), (w + 0.5, H + 0.25, t + 0.25)
    return lambda: [stein(f, *b, 0.0090), solid(g, *b, 0.0062, IDENT, mat="bann")]


J = {}
for i, a in enumerate(
    ((11, 4.3, 0.74, 0.40, 3), (16, 3.6, 0.64, 0.42, -5), (21, 4.9, 0.82, 0.42, 2), (26, 2.6, 0.72, 0.44, -9))
):
    J["menhir%d" % i] = men(*a)
J["tor"] = st_("tor", tor, (-3.2, -0.3, -0.75), (3.2, 6.6, 0.75), 0.0110, "ruin")
for i, (s, L, H) in enumerate(((3, 4.4, 2.5), (6, 3.2, 1.7), (9, 5.0, 1.25))):
    J["mauer%d" % i] = st_("mauer", *mauer(s, L, H), 0.0095, "ruin")
for i, (H, s, c) in enumerate(((4.6, 40, None), (4.6, 44, 3.6), (4.6, 48, 1.7))):
    J["pfeiler%d" % i] = st_("pfeiler", *saeule(H, s, c), 0.0090, "ruin")
for i in range(2):
    J["trommel%d" % i] = st_("trommel", *trommel(5 + i * 4), 0.0075, "ruin")
for i in range(4):
    J["rock%d" % i] = st_("rock", *fels(90 + i * 3), 0.0085)
J["altar"] = st_("altar", altar, (-1.4, -0.25, -1.4), (1.4, 1.18, 1.4), 0.0062)
J["schale"] = schale
for i in range(3):
    J["relikt%d" % i] = lambda i=i: altes_schwert(3 + i)
for i in range(2):
    J["schild%d" % i] = lambda i=i: schild(4 + i)
    J["banner%d" % i] = lambda i=i: banner(2 + i)
    J["zapfen%d" % i] = lambda i=i: zapfen(7 + i)


def job(n):
    t = time.time()
    if n == "platz":
        platz()
    else:
        skraw.write(os.path.join(OUT, n + ".skraw"), J[n]())
    return n, time.time() - t
