"""Wege der Wurzeln über die rechte Schulter"""

import numpy as np

from held_form import nz
from sdf import F, V
from ..form import PROF, R, SB
from .blech import huelle


# ---------------------------------------------------------------- rechte Seite: Wurzeln
def grund():
    """Fläche, auf der die Wurzeln kriechen"""
    S = huelle(0.024)
    S.kurve([(0, 1.44, 0.04), (0, 1.62, -0.005)], [0.075, 0.050], 0.04)
    [
        S.kurve([R.A * V(s, 1, 1), R.E * V(s, 1, 1), R.W * V(s, 1, 1)], [0.064, 0.044, 0.029], 0.03, glatt=False)
        for s in (1,)
    ]
    S.rumpf([q for q in PROF if q[0] < 1.16], 0.036, k=0.03)
    return S


def kriechen(S0, p, d, L, r0, seed, tief=0.30, zug=0.10, wirr=0.55, schritt=0.009):
    """Viele Wurzeln auf einmal über die Fläche wachsen lassen: Startpunkte p, Richtungen d, Längen L, Dicken r0"""
    p = np.asarray(p, F).copy()
    d = np.asarray(d, F).copy()
    m = int(max(L) / schritt)
    g = np.random.RandomState(seed)
    W = []
    ph = g.uniform(0, 100, (len(p), 1))
    for k in range(m):
        r = r0 * (1 - 0.90 * np.minimum(k * schritt / L, 1) ** 1.3)
        e = np.eye(3, dtype=F) * 0.002
        n = np.stack([S0(p + a) - S0(p - a) for a in e], 1)
        n /= np.linalg.norm(n, axis=1)[:, None].clip(1e-6)
        p = p - n * (S0(p) - r * tief)[:, None]
        W.append(np.c_[p, r])
        q = np.c_[p * 13 + ph,]
        w = np.stack([nz(q + a * 31.0, 1, 2, s=seed + a) for a in range(3)], 1)
        d = d + w * wirr * 0.55 + V(0, -1, 0) * zug
        d -= n * (d * n).sum(1)[:, None]
        d /= np.linalg.norm(d, axis=1)[:, None].clip(1e-6)
        p = p + d * schritt
    W = np.stack(W, 1)
    return [W[i, : max(int(L[i] / schritt), 4)] for i in range(len(p))]


def wurzelwege(zorn=False):
    S0 = grund()
    g = np.random.RandomState(21)
    O = SB + V(-0.010, 0.055, 0.0)
    P, D, L, r = [], [], [], []
    ziele = [
        (-1, -0.25, -0.55, 0.34, 0.020),
        (-0.8, -0.7, -0.7, 0.40, 0.022),
        (-0.35, -1, -0.6, 0.44, 0.021),
        (0.1, -1, -0.5, 0.46, 0.023),
        (0.55, -0.9, -0.4, 0.52, 0.024),
        (0.7, -0.8, 0.1, 0.58, 0.026),
        (0.6, -0.8, 0.5, 0.50, 0.021),
        (0.1, -1, 0.6, 0.46, 0.022),
        (-0.4, -0.8, 0.7, 0.44, 0.020),
        (-0.9, -0.3, 0.6, 0.36, 0.019),
        (-1, 0.3, 0.1, 0.24, 0.017),
        (-1, 0.1, -0.3, 0.30, 0.016),
        (0.3, -1, -0.7, 0.36, 0.015),
        (0.8, -0.6, -0.4, 0.40, 0.015),
        (-0.7, -0.9, 0.4, 0.40, 0.015),
        (-0.2, -1, -0.8, 0.52, 0.014),
        (0.45, -1, 0.3, 0.40, 0.014),
        (-0.6, -0.5, -0.9, 0.46, 0.013),
    ]
    for x, y, z, l, q in ziele:
        d = V(x, y, z)
        d = d / np.linalg.norm(d)
        P.append(O + d * 0.055 + V(0, 0.02, 0))
        D.append(d)
        L.append(l * g.uniform(0.85, 1.15))
        r.append(q * 0.80)
    H = kriechen(S0, P, D, np.array(L), np.array(r), 3)
    N = H
    out = list(H)
    for tiefe, (anz, fl, fr) in enumerate(((3, 0.55, 0.62), (2, 0.55, 0.60))):
        P, D, L, r = [], [], [], []
        for w in N:
            for _ in range(anz):
                i = int(g.uniform(0.15, 0.75) * len(w))
                i = min(i, len(w) - 2)
                t = w[i + 1, :3] - w[i, :3]
                t /= np.linalg.norm(t) + 1e-9
                s = g.normal(0, 1, 3)
                d = t + 0.9 * (s - t * (s @ t)) / np.linalg.norm(s)
                P.append(w[i, :3])
                D.append(d / np.linalg.norm(d))
                L.append(max(len(w) * 0.009 * fl * g.uniform(0.5, 1.2), 0.05))
                r.append(w[i, 3] * fr)
        N = kriechen(S0, P, D, np.array(L), np.array(r), 5 + tiefe, 0.25, 0.12, 0.8)
        out += N
    return out
