import os
import time

import skraw
from figure import OUT, solid
from ruin import IDENT
from .buildings import altar, rock, rampart, monolith, column, gate, drum
from .ground import square
from .rockwork import stone
from .relics import old_sword, banner, bowl, shield, pinecone


def st_(name, f, lo, hi, h, mat="granite"):
    return lambda: [stone(f, lo, hi, h, mat)]


def men(s, H, w, t, lean):
    f, g = monolith(s, H, w, t, lean)
    b = (-w - 0.5, -0.5, -t - 0.25), (w + 0.5, H + 0.25, t + 0.25)
    return lambda: [stone(f, *b, 0.0090), solid(g, *b, 0.0062, IDENT, mat="ban")]


J = {}
for i, a in enumerate(
    ((11, 4.3, 0.74, 0.40, 3), (16, 3.6, 0.64, 0.42, -5), (21, 4.9, 0.82, 0.42, 2), (26, 2.6, 0.72, 0.44, -9))
):
    J["menhir%d" % i] = men(*a)
J["gate"] = st_("gate", gate, (-3.2, -0.3, -0.75), (3.2, 6.6, 0.75), 0.0110, "ruin")
for i, (s, L, H) in enumerate(((3, 4.4, 2.5), (6, 3.2, 1.7), (9, 5.0, 1.25))):
    J["rampart%d" % i] = st_("rampart", *rampart(s, L, H), 0.0095, "ruin")
for i, (H, s, c) in enumerate(((4.6, 40, None), (4.6, 44, 3.6), (4.6, 48, 1.7))):
    J["pillar%d" % i] = st_("pillar", *column(H, s, c), 0.0090, "ruin")
for i in range(2):
    J["drum%d" % i] = st_("drum", *drum(5 + i * 4), 0.0075, "ruin")
for i in range(4):
    J["rock%d" % i] = st_("rock", *rock(90 + i * 3), 0.0085)
J["altar"] = st_("altar", altar, (-1.4, -0.25, -1.4), (1.4, 1.18, 1.4), 0.0062)
J["bowl"] = bowl
for i in range(3):
    J["relic%d" % i] = lambda i=i: old_sword(3 + i)
for i in range(2):
    J["shield%d" % i] = lambda i=i: shield(4 + i)
    J["banner%d" % i] = lambda i=i: banner(2 + i)
    J["pinecone%d" % i] = lambda i=i: pinecone(7 + i)


def job(n):
    t = time.time()
    if n == "square":
        square()
    else:
        skraw.write(os.path.join(OUT, n + ".skraw"), J[n]())
    return n, time.time() - t
