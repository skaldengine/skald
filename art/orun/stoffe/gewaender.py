"""Untergewand und Obergewand"""

import numpy as np

from held_form import nz
from sdf import V, st
from ..grund import baue, nah, rock_uv, tuch
from ..werk import aussen, fransen, stoffnetz
from .rand import loecher, saum, stoffe

mitte = lambda P: P * V(0, 1, 0) + V(0, 0, 0.015)


@baue
def gewaender(z):
    # Untergewand, unten ausgefranst
    q = tuch("unter")
    f = saum(z, 0.965, 0.72, 3)
    P, N, T, u, v = stoffnetz(
        q, 1.0, True, (2.6, 1.05), None, None, maske=lambda u, v, P: f(u, v) & loecher(u, v, 0.72 - 0.35 * v, 5)
    )
    P, N, T = aussen(P, N, T, mitte(P))
    w = rock_uv(u, v * 1.02)
    out = stoffe(
        P,
        N,
        T,
        w,
        u,
        v,
        z,
        2,
        [("o_leinen", np.ones(len(T), bool), np.stack([u * 2.6 / 0.30, v * 1.05 / 0.30], 1))],
        0.55,
    )
    out += fransen(P, T, u, v, nah(P, w), "o_faden", 5, 0.030, lambda v: v > 0.3, 600)
    # Obergewand: vorn offen, der Spalt wird nach unten weiter
    q = tuch("ober")
    f = saum(z, 0.955, 0.60, 8, 13)

    def m(u, v, P):
        a = np.abs((u + 0.5) % 1 - 0.5)
        return (
            f(u, v)
            & (a > 0.012 + 0.085 * v**1.2 + 0.010 * nz(np.stack([v * 9, 0 * v, 0 * v], 1), 1, 4, s=4))
            & loecher(u, v, 0.66 - 0.30 * v**2, 9)
            & ~((np.abs(u - 0.40 - 0.012 * np.sin(v * 20)) < 0.006 * st(0.35, 0.9, v)) & (v > 0.45))
            & ~((np.abs(u - 0.71 - 0.010 * np.sin(v * 17)) < 0.008 * st(0.5, 0.9, v)) & (v > 0.6))
        )

    P, N, T, u, v = stoffnetz(q, 1.05, True, (3.0, 1.2), None, None, maske=m)
    P, N, T = aussen(P, N, T, mitte(P))
    w = rock_uv(u, v)
    lg = 1.00 + 0.36 * ((1 - np.cos(u * 2 * np.pi)) / 2) ** 2.2
    a = np.abs((u + 0.5) % 1 - 0.5)
    r_ = np.clip((a - 0.012 - 0.085 * v**1.2) * 3.0, 0, 9)
    kante = r_[T].mean(1) < 0.055
    out += stoffe(
        P,
        N,
        T,
        w,
        u,
        v,
        z,
        4,
        [
            ("o_robe", ~kante, np.stack([u * 2.88 / 0.32, v * lg / 0.32], 1)),
            ("o_borte", kante, np.stack([v * 1.1 / 0.24, np.clip(0.5 - 0.5 * r_ / 0.12, 0, 0.5)], 1)),
        ],
        0.66,
    )
    return out + fransen(P, T, u, v, nah(P, w), "o_faden2", 7, 0.026, lambda v: v > 0.25, 560)
