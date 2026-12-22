"""Maße eines Blockhauses und die Lage zu Wand, Öffnung und Dach"""

import numpy as np

from sdf import F
from .holz import ab


class Umriss:
    """Maße eines Hauses. L entlang x (First), W entlang z, H Traufhöhe. Tür auf +z.
    fen: (Seite, u, y, Breite, Höhe), Seite v h l r"""

    def __init__(s, seed, L, W, H, steil, tuer, fen, kamin, vor=0.55, laube=None):
        s.s, s.L, s.W, s.H, s.k, s.tuer, s.fen, s.kamin, s.vor, s.laube = (
            seed,
            L,
            W,
            H,
            steil,
            tuer,
            fen,
            kamin,
            vor,
            laube,
        )
        s.first = H + W / 2 * steil
        s.c, s.n = 1 / np.hypot(1, steil), steil / np.hypot(1, steil)
        s.T = (W / 2 + vor) / s.c

    def lokal(s, p, sd, u, y):
        """Wandkoordinaten einer Öffnung: quer, hoch, nach außen"""
        a = (p[:, 0] if sd in "vh" else p[:, 2]) - u
        b = (p[:, 2] if sd in "vh" else p[:, 0]) * (1 if sd in "vr" else -1) - (s.W / 2 if sd in "vh" else s.L / 2)
        return a, p[:, 1] - y, b

    def loch(s, p):
        d = np.full(len(p), 9.0, F)
        for sd, u, y, w, h in s.fen + [("v", s.tuer, 1.23, 1.02, 1.95)]:
            a, v, b = s.lokal(p, sd, u, y)
            d = np.minimum(d, np.maximum(np.maximum(ab(a) - w / 2, ab(v) - h / 2), ab(b) - 0.45))
        return d

    def dach(s, p):
        """Lage zum Dach: Abstand nach außen, Strecke vom First hinunter"""
        y = p[:, 1] - s.first
        q = ab(p[:, 2])
        return y * s.c + q * s.n, q * s.c - y * s.n
