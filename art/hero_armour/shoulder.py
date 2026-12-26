import numpy as np

from hero_form import Form, spiral
from sdf import F, V, rot
from .ornaments import R


def move(S, B, outside, inside, cut, tag=0, k=0.0004):
    S.onto()
    T = B.stand()
    T.further(outside)
    S.o += [(o[0], o[1], o[2], o[3], tag, o[5], o[6]) for o in T.o]
    cut(S)
    S.onto()
    T = B.stand()
    T.further(inside)
    S.o += T.o
    S.shut(0.0004, 1)
    S.shut(k)


SB = R.A + V(-0.008, -0.030, 0.0)


def pauldron():
    S = Form(False)
    B = Form(False)
    B.elbow(SB, (0.112, 0.118, 0.104), 0, rot("z", -20))
    E = lambda w: V(np.cos(np.radians(w)), np.sin(np.radians(w)), 0)

    def beam(phi, psi, off):
        phi, psi = np.radians(np.broadcast_to(phi, np.shape(psi))), np.radians(psi)
        D = np.stack([np.cos(phi) * np.cos(psi), np.sin(phi) * np.cos(psi), np.sin(psi)], 1)
        return B.hits((SB + D * 0.3).astype(F), (-D).astype(F), 0.4) + D * off, D

    for j, (a, b) in enumerate(((114, 70), (77, 41), (48, 12))):
        off = 0.0030 * (2 - j) + 0.001
        p0, p1 = E(a), E(b)
        n0 = V(-p0[1], p0[0], 0)
        n1 = V(p1[1], -p1[0], 0)
        move(
            S,
            B,
            off,
            off - 0.0026,
            lambda S: (
                S.plane(SB, n0, 0.001),
                S.plane(SB, n1, 0.001),
                S.plane(SB + V(0, 0, -0.080), (0, -0.25, -1), 0.003),
                S.plane(SB + V(0, 0, 0.080), (0, -0.25, 1), 0.003),
            ),
        )
        psi = np.linspace(-48, 48, 40)
        q, D = beam(b + 1.2, psi, off)
        S.curve(q, 0.0026, 0.0006, tag=1)
        q, D = beam(b + 4.6, psi, off)
        S.curve(q, 0.0011, 0.0004, tag=1)
        for w in np.linspace(-42, 42, 7):
            q, D = beam(b + 8.5, np.array([w]), off)
            S.elbow(q[0], (0.0032,) * 3, 0.0004, tag=1)
        if j < 2:
            for m in (-1, 1):
                for c0 in (14, 40):
                    t = np.array(spiral((0, 0), 7.5 - (j * 1.0), 1.6, 90 * m, 1.7 * m, 28))
                    q, D = beam((a + b) / 2 + 5 + t[:, 1], m * c0 + t[:, 0], off)
                    S.curve(q, np.linspace(0.0023, 0.0012, 28), 0.0005, tag=1, up=D[14], form=1.6)
    S.rough(0.0005, 30, 3, 4)
    return S
