"""Netz nach Marken auf Werkstoffe verteilen"""

import numpy as np

from held_form import duenner, netz, nz, woelbung
from sdf import st
from .gewicht import teil

LICHT = ("o_naht", "o_naht2", "o_riss")
SCHMUTZ = 0.75  # Belag in Flecken und Läufen, rechts mehr; Maske und Glefe setzen ihn herab


def trennen(S, P, N, T, mats, w, uv=None, B=None):
    """Netz nach Marken auf Werkstoffe verteilen (um Hundertstelmillimeter versetzt: gemeinsame Ecken
    dürfte der Packer nie vereinfachen, das Strahlennetz bliebe riesig); Kanten außen heller (B), Mulden bekommen
    Belag (A)"""
    m = S.marke(P)
    k = woelbung(P, N, T, 3)
    M = m[T]
    t = np.where(M[:, 1] == M[:, 2], M[:, 1], M[:, 0])
    out = []
    b = np.clip(0.46 + 0.20 * nz(P, 11, 3, s=4) + 0.0011 * np.clip(k - 70, 0, 400), 0, 1)
    a = np.clip(-0.0042 * (k + 38), 0, 1)
    a = np.clip(
        np.maximum(
            a,
            mats.get("s", SCHMUTZ)
            * (
                st(0.02, 0.42, nz(P, (13, 7, 13), 5, 0.6, 41) + 0.30 * st(-0.02, 0.16, P[:, 0]))
                * (0.55 + 0.45 * nz(P, 60, 3, s=42))
            ),
        ),
        0,
        1,
    )
    J, W = w(P) if callable(w) else w
    U = None if uv is None else uv(P)
    q = S
    while not hasattr(q, "glimmen") and hasattr(q, "S"):
        q = q.S
    gl = (
        q.glimmen(P) if hasattr(q, "glimmen") else None
    )  # Leuchten läuft weich aus: Stärke in B, Werkstoff mit glow_mask = -1
    for g in np.unique([mats.get(int(x), mats.get(0, next(iter(mats.values())))) for x in np.unique(t)]):
        q = T[np.isin(t, [x for x in np.unique(t) if mats.get(int(x), mats.get(0, next(iter(mats.values())))) == g])]
        i, j = np.unique(q, return_inverse=True)
        out.append(
            teil(
                g,
                P[i] - N[i] * (2e-5 * len(out)),
                N[i],
                j.reshape(-1, 3).astype(np.uint32),
                (J[i], W[i]),
                None if U is None else U[i],
                gl[i] if gl is not None and g in LICHT else b[i],
                a[i],
            )
        )
    return out


def gussteil(S, kasten, h, ziel, mats, w, uv=None):
    P, N, T = netz(S, *kasten, h)
    P, N, T = duenner(S, P, N, T, ziel)
    return trennen(S, P, N, T, mats, w, uv)
