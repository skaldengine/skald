"""Bild aller Teile ohne Grafikkarte"""

import os

import numpy as np

from orte import ROOT
from sdf import F
from .form import rundum
from .zusammenbau import sammeln

VF = {
    "o_jade": (0.25, 0.45, 0.33),
    "o_gold": (0.6, 0.4, 0.15),
    "o_naht": (0.7, 0.45, 0.15),
    "o_bronze": (0.20, 0.13, 0.07),
    "o_gruenspan": (0.13, 0.22, 0.17),
    "o_knochen": (0.45, 0.38, 0.27),
    "o_zahn": (0.5, 0.42, 0.28),
    "o_geweih": (0.28, 0.22, 0.15),
    "o_haut": (0.25, 0.24, 0.20),
    "o_nagel": (0.3, 0.22, 0.12),
    "o_sinter": (0.5, 0.48, 0.40),
    "o_wurzel": (0.14, 0.11, 0.08),
    "o_bruchholz": (0.35, 0.26, 0.16),
    "o_moos": (0.07, 0.11, 0.03),
    "o_moosblatt": (0.09, 0.15, 0.04),
    "o_stein": (0.28, 0.28, 0.26),
    "o_seide": (0.02, 0.03, 0.027),
    "o_robe": (0.05, 0.055, 0.045),
    "o_borte": (0.20, 0.13, 0.06),
    "o_leinen": (0.24, 0.22, 0.17),
    "o_leinen2": (0.2, 0.18, 0.14),
    "o_banner": (0.28, 0.18, 0.08),
    "o_papier": (0.5, 0.42, 0.25),
    "o_bart": (0.45, 0.44, 0.40),
    "o_bart2": (0.55, 0.54, 0.50),
    "o_haar": (0.35, 0.34, 0.31),
    "o_haar2": (0.45, 0.44, 0.40),
    "o_glut": (0.2, 1.4, 0.8),
    "o_riss": (0.2, 1.2, 0.7),
    "o_glutrand": (0.2, 1.2, 0.7),
    "o_schuppe": (0.10, 0.22, 0.16),
    "o_kralle": (0.05, 0.045, 0.04),
    "o_fleisch": (0.12, 0.03, 0.02),
    "o_rippe": (0.45, 0.38, 0.27),
    "o_wirbel": (0.40, 0.33, 0.22),
    "o_flechte": (0.25, 0.28, 0.18),
    "o_leder": (0.05, 0.035, 0.025),
}


def bild(z, datei, winkel=(0, 45, 90, 180, -45), **k):
    """Vorschau aller Teile ohne Grafikkarte"""
    L = [p for _, q in sammeln(z) for p in q]
    o = np.cumsum([0] + [len(p.pos) for p in L])
    rundum(
        np.concatenate([p.pos for p in L]),
        np.concatenate([p.nrm for p in L]),
        np.concatenate([p.tris.astype(np.int64) + a for p, a in zip(L, o)]),
        np.concatenate([np.broadcast_to(np.array(VF.get(p.mat, (0.1, 0.1, 0.1)), F), p.pos.shape) for p in L]),
        os.path.join(ROOT, "cache", "bilder", datei),
        w=winkel,
        **k,
    )
