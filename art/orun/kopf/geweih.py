"""Beide Geweihstangen"""

import numpy as np

from held_form import Form, nz, spline
from sdf import V
from ..form import GEWEIH_L, GEWEIH_R, MS, Satz
from .umbau import Umbau


def geweih(zorn=False, seite=0):
    """Beide Stangen, gerieft und beknotet. Marken: 0 Horn, 1 Goldkappe, 2 Bronzering, 3 Bruch"""
    S = Form(False)
    g = np.random.RandomState(4)
    for s, L in ((-1, GEWEIH_L), (1, GEWEIH_R)):
        if seite and s != seite:
            continue
        H = Satz(S, MS)
        for i, (p, r) in enumerate(L):
            p, r = np.array(p, float), np.array(r)
            if zorn and s < 0:  # die linke Stange ist im zweiten Drittel abgeschlagen
                if i in (3, 4, 5):
                    continue
                if i == 0:
                    q = spline(np.c_[p, r], 60)[:29]
                    p, r = q[:, :3], q[:, 3]
            q = spline(np.c_[p, r], 44)
            t = np.linspace(0, 1, 44)
            q[:, :3] += (
                np.stack([nz(np.c_[t * 3, 0 * t + i, 0 * t + s * 3], 1, 3, s=k) for k in range(3)], 1)
                * 0.9
                * np.sin(np.pi * t)[:, None]
            )
            q[:, 3] *= 1 + 0.10 * nz(np.c_[t * 9, 0 * t + i, 0 * t], 1, 2, s=9) * (q[:, 3] > 0.3)
            H.K(q[:, :3], q[:, 3], 0.9 if i else 0.2, form=2.0, rillen=0, glatt=False)
            if s < 0 and not zorn and i in (0, 3, 4):
                e = q[-12:]
                H.K(e[:, :3], e[:, 3] + 0.10, 0.02, tag=1, glatt=False)
                H.K(e[:3, :3], e[:3, 3] + 0.24, 0.05, tag=1, glatt=False)
        # Rose am Ansatz, Ringe
        a, b = np.array(L[0][0][0]), np.array(L[0][0][1])
        d = (b - a) / np.linalg.norm(b - a)
        for k in range(11):
            w = k / 11 * 2 * np.pi
            u = np.cross(d, [0, 0, 1.0])
            u /= np.linalg.norm(u)
            v = np.cross(d, u)
            c_ = a + d * 1.2 + (u * np.cos(w) + v * np.sin(w)) * 2.7
            H.E(*c_, 0.75 * g.uniform(0.7, 1.2), 0.75, 0.75 * g.uniform(0.7, 1.2), 0.5)
        for t, (tr, rr) in enumerate(((0.26, 2.25), (0.31, 2.15))) if not s > 0 else ((0, (0.20, 2.35)),):
            Q = spline(np.array(L[0][0], float), 100)
            m = int(tr * 100)
            e = Q[m + 1] - Q[m]
            S.ring(H.P(Q[m]), (e[0], e[1], -e[2]), rr / 100, 0.0042, 0.001, tag=2)

    def fu(p):
        return (
            0.0014 * nz(p, (30, 30, 30), 3, 0.55, 5)
            + 0.00075 * nz(p, 110, 2, s=6)
            + 0.0010 * np.clip(nz(p, 60, 2, s=8) - 0.25, 0, 1) * -3
        )

    return Umbau(S, fu)
