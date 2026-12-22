"""Baut die Glefe zusammen und schreibt sie"""

import os

import numpy as np

import maserung
import skraw
from held_form import Strahl, verdeckung
from orte import ROOT
from orun.ruestung import KASTEN_R, scheibe
from orun.werk import fest, gussteil
from sdf import F, V, rot
from .kiefer import kiefer
from .klinge import Klinge
from .schaft import beschlag, kragen, schaft
from .vorschau import vorschau
from .wicklung import schweif, wicklung

STARR = lambda P: fest(P, chest=1.0)


def bau(bild=False):
    L = []
    B = {0: "o_klinge", 5: "o_ader", 1: "o_gold", "s": 0.5}
    f = STARR

    def drei(S, k, h, z, m):
        t = gussteil(S, k, h, z, m, f)
        print(sum(len(p.tris) for p in t), [p.mat for p in t], flush=True)
        L.extend(t)

    drei(Klinge(), ((0.55, -0.013, -0.085), (1.252, 0.013, 0.116)), 0.00085, 190000, B)
    drei(kiefer(), ((0.52, -0.037, -0.125), (1.075, 0.037, 0.050)), 0.0010, 120000, {0: "o_knochen", 1: "o_zahn"})
    drei(
        kragen(),
        ((0.445, -0.040, -0.065), (0.985, 0.040, 0.055)),
        0.0009,
        90000,
        {0: "o_bronze", 2: "o_bronze", 1: "o_gold", 5: "o_jade"},
    )
    drei(schaft(), ((-0.54, -0.022, -0.022), (0.48, 0.022, 0.022)), 0.0010, 45000, {0: "o_holz"})
    drei(
        beschlag(),
        ((-0.60, -0.030, -0.072), (0.335, 0.030, 0.030)),
        0.0009,
        90000,
        {0: "o_bronze", 2: "o_bronze", 1: "o_gold", 5: "o_jade", 6: "o_gruenspan"},
    )
    L += wicklung(-0.140, 0.124, 0.0040, 0.0021, 1) + wicklung(-0.485, -0.300, 0.0040, 0.0021, 2) + [schweif()]
    # Lederband mit Zettelrest und Wirbel am Ring
    for q, x, z, s in ((gussteil(scheibe(), KASTEN_R["scheibe"], 0.0007, 1600, {0: "o_jade"}, f), 0.300, -0.066, 1.0),):
        for p in q:
            M = rot("x", 78)
            p.pos = (p.pos @ M.T * s + V(x + 0.012, 0.002, z)).astype(F)
            p.nrm = (p.nrm @ M.T).astype(F)
            L.append(p)
    P = np.concatenate([p.pos for p in L])
    o = np.cumsum([0] + [len(p.pos) for p in L])
    S = Strahl(P, np.concatenate([p.tris.astype(np.int64) + a for p, a in zip(L, o)]))
    for p in L:
        a = verdeckung(S, p.pos, p.nrm, 26, 0.04, 0.0005)
        p.col[:, 0] = np.clip(a, 0.12, 1)
    maserung.dach = lambda P, C: C
    maserung.HOLZ = set()
    skraw.write(os.path.join(ROOT, "cache", "art", "models", "glefe.skraw"), L)
    if bild:
        vorschau(L, P, o)
