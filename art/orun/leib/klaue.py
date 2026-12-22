"""Zweite Stufe: rechter Drachenarm"""

import numba as nb
import numpy as np

from held_form import Form, nz
from held_form.feld import _schuppe
from sdf import V, st
from ..form import R, o_
from ..kopf import Umbau
from .haut import MH, Ph, auf
from .riss import Riss


def klauenarm(S, A, E, q, v, X):
    """Oberarm und Unterarm mit Muskelsträngen"""
    S.kurve([A + R.d * 0.0, A + R.d * 0.10, A + R.d * 0.22, E], [0.058, 0.054, 0.044, 0.042], 0.01, glatt=False)
    S.kurve(
        [A + R.d * 0.04 + v * 0.022, A + R.d * 0.15 + v * 0.030, A + R.d * 0.27 + v * 0.018],
        [0.024, 0.032, 0.016],
        0.025,
    )
    S.kurve(
        [A + R.d * 0.03 - v * 0.018, A + R.d * 0.17 - v * 0.026, E - v * 0.014 + o_ * 0.010],
        [0.026, 0.028, 0.015],
        0.022,
    )
    S.ell(A + V(0.004, 0.006, 0), (0.062, 0.058, 0.060), 0.03)
    S.kurve([q(0), q(0.2), q(0.45), q(0.75), q(1)], [0.042, 0.053, 0.047, 0.034, 0.031], 0.018)
    for w, r0, b, rr in (
        (25, 0.030, 0.66, 0.021),
        (75, 0.030, 0.55, 0.020),
        (125, 0.028, 0.6, 0.018),
        (-40, 0.029, 0.7, 0.018),
        (-100, 0.027, 0.75, 0.017),
        (180, 0.026, 0.75, 0.015),
    ):
        S.kurve(
            [
                X(0, w, r0 * 0.8),
                X(0.18, w, r0),
                X(b * 0.6, w - 5, r0 * 0.85),
                X(b, w - 8, 0.020),
                X(0.97, w - 10, 0.019),
            ],
            [rr * 0.6, rr, rr * 0.85, rr * 0.42, 0.005],
            0.010,
        )


def dornen(S, A, q):
    """Dornenkamm an der Außenseite, Sporne am Ellbogen"""
    for h, L in ((0.02, 0.115), (0.16, 0.085), (0.30, 0.070), (0.44, 0.056), (0.58, 0.044), (0.71, 0.032)):
        p = q(h) + o_ * 0.034
        d = o_ * 0.75 - R.d * 0.62
        S.kurve(
            [p - o_ * 0.01, p + d * L * 0.45, p + d * L * 0.8 - R.d * L * 0.12, p + d * L - R.d * L * 0.30],
            np.array([0.0165, 0.0115, 0.006, 0.0006]) * (L / 0.09) ** 0.6,
            0.010,
            tag=1,
            form=1.6,
            up=R.d,
        )
    for h, L in ((0.10, 0.05), (0.17, 0.06), (0.24, 0.055)):
        p = A + R.d * h + o_ * 0.045
        d = o_ * 0.8 - R.d * 0.55
        S.kurve(
            [p - o_ * 0.01, p + d * L * 0.55, p + d * L - R.d * L * 0.25],
            [0.013, 0.008, 0.0006],
            0.010,
            tag=1,
            form=1.6,
            up=R.d,
        )


def krallenhand(S):
    """Hand: breiter Handrücken, vier Finger und Daumen um den Schaft"""
    S.quader(Ph(0.040, 0.004, 0), (0.048, 0.015, 0.040), 0.012, 0.02, MH)
    G = 0.85
    FZ = (-0.0360, -0.0120, 0.0125, 0.0355)
    S.auf()
    for i, z in enumerate(FZ):
        s = (1.0, 1.08, 1.04, 0.92)[i]
        r = 0.0122 * s
        S.kurve(
            [Ph(-0.01, 0.010, z * 0.4), Ph(0.04, 0.016, z * 0.8), Ph(0.082, 0.019, z)], [0.010, 0.0095, 0.0125], 0.010
        )
        Q = [(0.084, 0.016, z), (0.121, -0.006, z * 1.05), (0.116, -0.052, z * 1.02), (0.076, -0.062, z)]
        Q = [np.array(Ph(*auf(a, G))) for a in Q]
        S.kurve(Q, [r * 1.12, r * 1.02, r * 0.95, r * 0.80], 0.001, glatt=False)
        for a, b, f in zip(Q[:3], Q[1:], (1.0, 0.95, 0.85)):
            [
                S.kurve(
                    [a + (b - a) * t, a + (b - a) * (t + 0.10)],
                    [r * f * 1.20, r * f * 1.02],
                    0.0008,
                    glatt=False,
                )
                for t in (0.08, 0.30, 0.52, 0.74)
            ]
        for a in Q[1:3]:
            S.ell(a, (r * 1.16,) * 3, 0.004)
        n_ = Q[3] - Q[2]
        n_ /= np.linalg.norm(n_)
        d_ = Q[2] - Q[1]
        d_ /= np.linalg.norm(d_)
        S.kurve(
            [
                Q[3] - n_ * 0.012,
                Q[3] + n_ * 0.018 - d_ * 0.002,
                Q[3] + n_ * 0.040 - d_ * 0.012,
                Q[3] + n_ * 0.052 - d_ * 0.030,
            ],
            np.array([0.0098, 0.0090, 0.0058, 0.0004]) * s,
            0.0012,
            tag=1,
            form=1.7,
            up=-d_,
        )
    S.zu(0.006)


def krallendaumen(S):
    """Daumen mit Kralle"""
    T = [Ph(0.004, -0.004, -0.030), Ph(0.040, -0.020, -0.060), Ph(0.080, -0.046, -0.060), Ph(0.108, -0.060, -0.036)]
    S.kurve(T, [0.018, 0.0150, 0.0130, 0.0105], 0.010, glatt=False)
    S.ell(T[1], (0.0165,) * 3, 0.005)
    S.ell(T[2], (0.0150,) * 3, 0.004)
    n_ = T[3] - T[2]
    n_ /= np.linalg.norm(n_)
    S.kurve(
        [
            T[3] - n_ * 0.01,
            T[3] + n_ * 0.02 - o_ * 0.004,
            T[3] + n_ * 0.038 - o_ * 0.018,
            T[3] + n_ * 0.045 - o_ * 0.032,
        ],
        [0.0095, 0.0085, 0.0055, 0.0004],
        0.001,
        tag=1,
        form=1.7,
        up=o_,
    )


def klaue():
    """Rechter Drachenarm der zweiten Stufe: Schuppen, Dornen am Ellbogen, lange Krallen. Marken: 0 Schuppe, 1 Kralle,
    2 Haut innen, 4 Riss"""
    S = Form(False)
    A, E, W = R.A, R.E, R.W
    q = lambda h: E + (W - E) * h
    v = V(0, 0, -1)
    X = lambda h, w, r: q(h) + (o_ * np.cos(np.radians(w)) + v * np.sin(np.radians(w))) * r
    klauenarm(S, A, E, q, v, X)
    dornen(S, A, q)
    krallenhand(S)
    krallendaumen(S)
    ax = lambda p, c0, d: (p - c0) - ((p - c0) @ d)[:, None] * d

    def schup(p):
        h1 = (p - A) @ R.d
        r = ax(p, A, R.d)
        w = np.arctan2(r @ v, r @ o_)
        sc = _schup(np.stack([h1 / 0.0125, w * 0.050 / 0.0125], 1).astype(np.float64))
        innen = st(-0.25, -0.75, np.cos(w))
        return (
            (-0.0034 * sc * (1 - 0.8 * innen) + 0.0009 * np.abs(nz(p, 60, 3, s=2)) * innen) * (1 - st(0.622, 0.660, h1))
            + (-0.0021 * _schup(np.stack([p @ R.d / 0.0088, (p[:, 2]) / 0.0088], 1).astype(np.float64)))
            * st(0.622, 0.660, h1)
            * st(-0.012, 0.006, (p - W) @ o_)
            + 0.0009 * nz(p, 42, 4, 0.6, s=9)
        )

    U_ = Umbau(
        S,
        schup,
        0.010,
        m=lambda p, m: np.where(
            (m == 0) & (np.cos(np.arctan2(ax(p, A, R.d) @ v, ax(p, A, R.d) @ o_)) < -0.55) & ((p - A) @ R.d < 0.62),
            2,
            m,
        ),
    )
    return Riss(U_, [A + V(-0.02, 0.03, -0.02), E], 0.15, seed=6, haut=(0, 2), tief=0.0035)


@nb.njit(parallel=True, fastmath=True)
def _schup(q):
    r = np.empty(len(q), np.float32)
    for i in nb.prange(len(q)):
        r[i] = _schuppe(q[i, 0], q[i, 1])
    return r
