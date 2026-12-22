"""Skelett des Helden, Rumpfprofil und getriebener Schmuck: Drache und Wolken"""

import numpy as np

from figure import Rig
from held_form import spirale, spline
from sdf import F, V, st

R = Rig()
PROF = [
    (0.80, 0.150, 0.112, 0.0),
    (0.90, 0.160, 0.118, 0.0),
    (0.96, 0.158, 0.115, 0.0),
    (1.05, 0.146, 0.104, 0.004),
    (1.12, 0.144, 0.102, 0.008),
    (1.24, 0.160, 0.114, 0.012),
    (1.34, 0.172, 0.120, 0.016),
    (1.41, 0.166, 0.108, 0.020),
    (1.46, 0.120, 0.088, 0.022),
    (1.50, 0.072, 0.070, 0.022),
    (1.56, 0.060, 0.062, 0.016),
]
PROF = [tuple(q) for q in spline(PROF, 70)]


def drache(S, x0, y0, sc=1.0):
    """Eingerollter Drache in einer Scheibe um (x0, y0), Maße in Zentimetern"""
    B = S.stand()
    w = lambda q, h=0.0: (
        B.von_vorn(np.c_[x0 + np.asarray(q)[:, 0] * sc / 100, y0 + np.asarray(q)[:, 1] * sc / 100], 0)
        + V(0, 0, -1) * np.broadcast_to(np.asarray(h, F), len(q))[:, None] * sc / 100
    )

    def k(q, r, h=0.0, kk=0.06, **kw):
        S.kurve(w(np.asarray(q, float), h), np.asarray(r) * sc / 100, kk / 100, up=kw.pop("up", (0.25, 0, -1)), **kw)

    a = np.radians(np.linspace(-395, 172, 34))
    r = np.linspace(1.15, 5.0, 34) + 0.28 * np.sin(np.linspace(0, 15, 34))
    L = np.c_[np.cos(a) * r, np.sin(a) * r]
    t = np.linspace(0, 1, 34)
    rad = 0.16 + 0.60 * st(0, 0.5, t) * (1 - 0.22 * st(0.75, 1, t))
    hh = 0.10 + 0.22 * np.sin(t * 19)
    # Rückenkamm zuerst, der Leib überdeckt seine Wurzeln
    P = spline(np.c_[L, rad, hh], 60)
    D = np.gradient(P[:, :2], axis=0)
    D /= np.linalg.norm(D, axis=1)[:, None]
    O = np.c_[D[:, 1], -D[:, 0]]
    for i in range(4, 57, 2):
        p, rr = P[i, :2], P[i, 2]
        k(
            [p + O[i] * rr * 0.6, p + O[i] * (rr + 0.35) - D[i] * 0.15, p + O[i] * (rr + 0.62) - D[i] * 0.50],
            [0.24 * rr / 0.8 + 0.05, 0.17, 0.03],
            P[i, 3],
            glatt=False,
            form=1.4,
        )
    # Beine mit Krallen
    for i, s, kn in ((17, 1, 0.9), (24, -1, 0.8), (29, 1, 0.9)):
        p, d, o = L[i], D[int(i * 59 / 33)], O[int(i * 59 / 33)] * s
        e = p + o * 1.15 - d * 0.55
        f = e + o * 0.25 + d * 1.15
        k([p, e, f], [0.52, 0.36, 0.24], 0.25, form=2, schuppe=(0.0034, 0.00035))
        for c_ in (-0.6, 0, 0.6):
            q = f + d * 0.45 + o * c_ * 0.55
            k([f, q, q + d * 0.35 - o * 0.12], [0.17, 0.15, 0.02], 0.35, form=1.6)
        k([e, e - d * 0.7 + o * 0.35, e - d * 1.25 + o * 0.15], [0.22, 0.16, 0.02], 0.2, form=1.4)
    k(L, rad, hh, form=2.0, schuppe=(0.0040, 0.00062), n=150)
    k(L[:7] + 0, [0.02, 0.1, 0.16, 0.2, 0.2, 0.2, 0.2], 0.1)
    T0 = L[0]
    for g in (-0.9, -0.2, 0.5):
        d = np.array([np.cos(g + 2.2), np.sin(g + 2.2)])
        k(
            [T0, T0 + d * 0.7, T0 + d * 1.3 + np.array([d[1], -d[0]]) * 0.35],
            [0.2, 0.22, 0.02],
            0.1,
            form=1.4,
            rillen=2,
            tief=0.0003,
        )
    # Kopf: Schädel, Schnauze, offener Kiefer, Hörner, Mähne, Barteln
    n = L[-1]
    d = np.array([0.72, -0.62])
    d /= np.linalg.norm(d)
    u = np.array([d[1], -d[0]]) * -1
    H = lambda f, o: n + d * f + u * o
    for j, g in enumerate((2.3, 1.9, 1.45, 1.0, 0.5)):
        v_ = -d * np.cos(g - 1.2) + u * np.sin(g - 1.2) * 1.0
        k(
            [
                H(-0.1, 0.15 * j - 0.2),
                H(-0.1, 0.15 * j - 0.2) + v_ * 0.9,
                H(-0.1, 0.15 * j - 0.2) + v_ * 1.7 + d * 0.25,
            ],
            [0.34, 0.30, 0.03],
            0.28,
            form=1.4,
            rillen=2,
            tief=0.0003,
        )
    k([H(-0.5, 0), H(0.5, 0.10), H(1.2, 0.12)], [0.78, 0.80, 0.62], 0.42, 0.2)
    k([H(1.0, 0.15), H(1.9, 0.22), H(2.6, 0.30)], [0.52, 0.44, 0.36], 0.55, 0.15)
    k([H(2.45, 0.52), H(2.75, 0.62)], [0.26, 0.24], 0.75, 0.12)
    k([H(0.7, -0.55), H(1.5, -0.72), H(2.2, -0.62)], [0.36, 0.27, 0.15], 0.35, 0.12)
    k([H(0.6, 0.62), H(1.1, 0.66), H(1.5, 0.50)], [0.16, 0.26, 0.10], 0.95, 0.08)
    S.ell(w([H(0.95, 0.30)], 1.05)[0], (0.0030 * sc, 0.0026 * sc, 0.0022 * sc), 0.0002)
    for f in (1.45, 1.8, 2.15):
        k([H(f, -0.02), H(f + 0.02, -0.36)], [0.11, 0.02], 0.72, 0.02, glatt=False)
    k([H(0.15, 0.55), H(-0.5, 1.25), H(-1.3, 1.55), H(-1.9, 1.35)], [0.24, 0.22, 0.16, 0.03], 0.75, form=1.7)
    k([H(-0.55, 1.22), H(-0.75, 1.75), H(-1.05, 2.0)], [0.14, 0.11, 0.03], 0.7)
    k([H(2.5, 0.35), H(3.1, 1.0), H(2.6, 1.7), H(1.7, 1.85)], [0.10, 0.09, 0.07, 0.02], 0.55)


def wolke(S, w, q, r=0.30, groesse=1.0, seite=1, dreh=0.0, heb=0.05):
    """Wolkenschnecke mit auslaufendem Schweif"""
    s = np.r_[
        spirale((0, 0), 1.0 * groesse, 0.16, 200, -1.35, 22)[::-1],
        [
            [-1.25 * groesse, -0.75 * groesse],
            [-0.6 * groesse, -1.25 * groesse],
            [0.5 * groesse, -1.35 * groesse],
            [1.6 * groesse, -1.0 * groesse],
        ],
    ]
    c_, s_ = np.cos(dreh), np.sin(dreh)
    s = np.c_[s[:, 0] * c_ - s[:, 1] * s_, s[:, 0] * s_ + s[:, 1] * c_] * [seite, 1]
    S.kurve(
        w(s + np.asarray(q), heb),
        np.r_[np.full(20, r), np.linspace(r, 0.04, 6)] / 100,
        0.0006,
        form=1.45,
        up=(0, 0, -1),
    )
