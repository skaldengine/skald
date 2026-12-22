"""Blech im Abstand über einer Form und die drei Schulterbleche"""

import numpy as np

from held_form import Form, spirale
from sdf import F, V, rot
from .zierrat import R


def umziehen(S, B, aussen, innen, schnitt, tag=0, k=0.0004):
    """Blech, das der Form B im Abstand folgt; schnitt(S) setzt die Schnittflächen"""
    S.auf()
    T = B.stand()
    T.weiter(aussen)
    S.o += [(o[0], o[1], o[2], o[3], tag, o[5], o[6]) for o in T.o]
    schnitt(S)
    S.auf()
    T = B.stand()
    T.weiter(innen)
    S.o += T.o
    S.zu(0.0004, 1)
    S.zu(k)


SB = R.A + V(-0.008, -0.030, 0.0)


def schulterblech():
    """Drei geschobene Bleche über der rechten Schulter, Kanten umgebördelt und genietet. Marken: 0 Eisen, 1 Bronze"""
    S = Form(False)
    B = Form(False)
    B.ell(SB, (0.112, 0.118, 0.104), 0, rot("z", -20))
    E = lambda w: V(np.cos(np.radians(w)), np.sin(np.radians(w)), 0)

    def strahl(phi, psi, off):
        phi, psi = np.radians(np.broadcast_to(phi, np.shape(psi))), np.radians(psi)
        D = np.stack([np.cos(phi) * np.cos(psi), np.sin(phi) * np.cos(psi), np.sin(psi)], 1)
        return B.treffer((SB + D * 0.3).astype(F), (-D).astype(F), 0.4) + D * off, D

    for j, (a, b) in enumerate(((114, 70), (77, 41), (48, 12))):
        off = 0.0030 * (2 - j) + 0.001
        p0, p1 = E(a), E(b)
        n0 = V(-p0[1], p0[0], 0)
        n1 = V(p1[1], -p1[0], 0)
        umziehen(
            S,
            B,
            off,
            off - 0.0026,
            lambda S: (
                S.ebene(SB, n0, 0.001),
                S.ebene(SB, n1, 0.001),
                S.ebene(SB + V(0, 0, -0.080), (0, -0.25, -1), 0.003),
                S.ebene(SB + V(0, 0, 0.080), (0, -0.25, 1), 0.003),
            ),
        )
        psi = np.linspace(-48, 48, 40)
        q, D = strahl(b + 1.2, psi, off)
        S.kurve(q, 0.0026, 0.0006, tag=1)
        q, D = strahl(b + 4.6, psi, off)
        S.kurve(q, 0.0011, 0.0004, tag=1)
        for w in np.linspace(-42, 42, 7):
            q, D = strahl(b + 8.5, np.array([w]), off)
            S.ell(q[0], (0.0032,) * 3, 0.0004, tag=1)
        if j < 2:
            for m in (-1, 1):
                for c0 in (14, 40):
                    t = np.array(spirale((0, 0), 7.5 - (j * 1.0), 1.6, 90 * m, 1.7 * m, 28))
                    q, D = strahl((a + b) / 2 + 5 + t[:, 1], m * c0 + t[:, 0], off)
                    S.kurve(q, np.linspace(0.0023, 0.0012, 28), 0.0005, tag=1, up=D[14], form=1.6)
    S.rauh(0.0005, 30, 3, 4)
    return S
