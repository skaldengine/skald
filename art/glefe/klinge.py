"""Klinge als Feld: Umriss, Keilschliff, Scharten, Gravur"""

import numba
import numpy as np
from scipy.spatial import cKDTree

from held_form import nz, spline
from sdf import F, V, st

HINTEN, KRAGEN, SPITZE = -0.55, 0.56, 1.245
# ---------------------------------------------------------------- Klinge als Feld
UMRISS = np.array(
    [
        (0.560, 0.016),
        (0.605, 0.030),
        (0.655, 0.058),
        (0.735, 0.088),
        (0.84, 0.106),
        (0.95, 0.110),
        (1.06, 0.095),
        (1.15, 0.058),
        (1.215, 0.006),
        (1.245, -0.052),
        (1.205, -0.034),
        (1.14, -0.020),
        (1.085, -0.020),
        (1.058, -0.034),
        (1.035, -0.078),
        (1.012, -0.040),
        (0.985, -0.026),
        (0.90, -0.024),
        (0.78, -0.024),
        (0.66, -0.022),
        (0.56, -0.016),
    ]
)
RUECKEN = 9  # ab hier Rücken


def _umriss():
    a = spline(np.c_[UMRISS[: RUECKEN + 1], np.zeros(RUECKEN + 1)], 260)[:, :2]
    b = np.concatenate(
        [np.linspace(UMRISS[i], UMRISS[i + 1], 14, endpoint=False) for i in range(RUECKEN, len(UMRISS) - 1)]
        + [UMRISS[-1:]]
    )
    return a, b


EDGE, BACK = _umriss()


@numba.njit(parallel=True, cache=True)
def _innen(q, V_):
    o = np.zeros(len(q), np.bool_)
    for i in numba.prange(len(q)):
        x, y = q[i]
        c = False
        j = len(V_) - 1
        for k in range(len(V_)):
            if (V_[k, 1] > y) != (V_[j, 1] > y) and x < (V_[j, 0] - V_[k, 0]) * (y - V_[k, 1]) / (
                V_[j, 1] - V_[k, 1]
            ) + V_[k, 0]:
                c = not c
            j = k
        o[i] = c
    return o


class Klinge:
    """Keilschliff aus dem Abstand zur Schneide, Scharten, Schmiedewellen, Gravur und Adern. Marken 0 Stahl,
    5 Ader, 1 Gold"""

    def __init__(s):
        s.k, s.r = cKDTree(EDGE), cKDTree(np.r_[BACK, UMRISS[-1:] * 0.5 + UMRISS[:1] * 0.5])
        # Adern: Äste vom Kiefer in den Stahl
        g = np.random.RandomState(6)
        A = []

        def ast(p, w, L, r, tiefe):
            q = [np.array(p)]
            n = max(int(L / 0.004), 3)
            for i in range(n):
                w += g.normal(0, 0.17) + 0.10 * np.sin(i * 0.33 + p[0] * 50)
                q.append(q[-1] + 0.004 * np.array([np.cos(w), np.sin(w)]))
                (tiefe < 2 and i > 3 and g.rand() < 0.085) and ast(
                    q[-1],
                    w + g.choice([-1, 1]) * g.uniform(0.4, 0.95),
                    L * (1 - i / n) * g.uniform(0.4, 0.8),
                    r * (1 - i / n * 0.6) * 0.75,
                    tiefe + 1,
                )
            m = max(len(q) * 8, 8)
            u = np.linspace(0, len(q) - 1, m)
            q = np.array(q)
            t = u / u[-1]
            A.append(
                np.c_[
                    np.interp(u, np.arange(len(q)), q[:, 0]),
                    np.interp(u, np.arange(len(q)), q[:, 1]),
                    r * (1 - t**1.3 * 0.85) * (1 + 0.25 * np.sin(u * 0.9 + p[0] * 90)),
                ]
            )

        for x, w, L in (
            (0.63, 0.75, 0.13),
            (0.70, 0.70, 0.14),
            (0.77, 0.55, 0.17),
            (0.85, 0.42, 0.22),
            (0.92, 0.25, 0.26),
            (0.99, 0.10, 0.20),
        ):
            ast((x, -0.012), w, L, 0.0030, 0)
        A = np.concatenate(A)
        s.a, s.ar = cKDTree(A[:, :2]), A[:, 2]

    def teile(s, p):
        q = p[:, [0, 2]].astype(np.float64)
        e = s.k.query(q)[0]
        b = s.r.query(q)[0]
        i = _innen(q, np.r_[EDGE, BACK])
        d2 = np.where(i, -1, 1) * np.minimum(e, b)
        schart = (
            0.0060 * np.clip(nz(np.c_[q[:, 0], 0 * q], 34, 3, 0.6, 5) - 0.12, 0, 1)
            + 0.0105 * np.clip(nz(np.c_[q[:, 0], 0 * q], 13, 2, 0.5, 9) - 0.32, 0, 1) * 2
        )
        e = np.where(i, e, -e) - schart * (e < 0.03)
        w = (
            0.0066
            * np.clip(e / 0.052, 0, 1) ** 0.82
            * np.clip(1 - 0.20 * (e > 0.052) * st(0.052, 0.058, e), 0, 1)
            * np.clip(0.35 + b / 0.012, 0, 1)
        )
        a, j = s.a.query(q)
        ad = a - s.ar[j]
        return q, e, b, d2, w, ad

    def welle(s, q, e, b):
        # eingehauene Wasserwellen im oberen Drittel, vom Kiefer weg flacher
        o = np.stack([q[:, 0] * 1.0, q[:, 1] * 1.0], 1)
        m = st(0.054, 0.062, e) * st(0.004, 0.010, b)
        r_ = np.full(len(o), 9.0)
        hoch = np.full(len(o), -1.0)
        for j in range(3):
            for i in range(9):
                c = np.array([0.585 + 0.060 * i + 0.030 * (j % 2), -0.026 + 0.0165 * j])
                r = np.linalg.norm(o - c, axis=1)
                k = (r < 0.033) & (hoch < 0)
                r_[k] = r[k]
                hoch[k] = 1  # Seigaiha: Wellenbögen, vordere verdecken hintere
        return (
            m
            * st(0.15, 0.70, np.sin(r_ * 2 * np.pi / 0.0082 + 0.6))
            * (r_ < 0.033)
            * st(-0.35, 0.10, nz(np.c_[q, 0 * e], 14, 3, s=12))
        )

    def __call__(s, p):
        p = np.asarray(p, F)
        r = np.full(len(p), 0.05, F)
        grob = np.maximum(np.abs(p[:, 1]) - 0.012, np.maximum(p[:, 0] - 1.26, 0.54 - p[:, 0]))
        n = np.nonzero(grob < 0.02)[0]
        if len(n):
            z = p[n]
            q, e, b, d2, w, ad = s.teile(z)
            h = (
                w
                - 0.0014 * s.welle(q, e, b)
                - 0.0016 * np.clip(1 - ad / 0.0008, 0, 1) * (ad < 0.0008)
                + 0.0007 * np.exp(-(((ad - 0.0022) / 0.0011) ** 2))
                + 0.00042 * nz(z * V(1, 0, 1), 42, 4, 0.6, 3)
                + 0.0011 * np.minimum(0, nz(z * V(1, 0, 1), 70, 3, 0.6, s=8) + 0.16)
                + 0.0003
                * np.sin((q[:, 1] + 0.25 * q[:, 0] + 0.006 * nz(z, 9, 3, s=2)) * 2 * np.pi / 0.011)
                * st(0.010, 0.040, e)
                * st(0.060, 0.046, e)
            )
            r[n] = np.maximum(np.abs(z[:, 1]) - h, np.maximum(d2, -e)) * 0.85
        r[grob >= 0.02] = grob[grob >= 0.02]
        return r.astype(F)

    def marke(s, p):
        q, e, b, d2, w, ad = s.teile(np.asarray(p, F))
        return np.where(ad < 0.0003, 5, 0)
