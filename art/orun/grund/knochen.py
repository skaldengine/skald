"""Knochen für Umhang, Rock, Bart, Haar, Ärmel und Behang"""

import os

import numpy as np
from scipy.ndimage import gaussian_filter1d

from held_form import spline
from sdf import F, V
from ..tuch import DIR
from ..form import GEWEIH_L, GEWEIH_R, MS, R, Satz


def tuch(n):
    return np.load(os.path.join(DIR, "tuch_%s.npz" % n))["P"].astype(F)


# ---------------------------------------------------------------- Skelett: Stoffbahnen, Haar, Behang
CC, CR, SC, SR = 6, 5, 12, 6
ROCK = 0.82
# Behang am Geweih: Seite, Sprosse, Lage, Länge, Art (z Zettel, g Glocke, j Jadering, w Wirbel)
HANG = [
    (-1, 0, 0.30, 0.20, "zg"),
    (-1, 0, 0.52, 0.26, "g"),
    (-1, 0, 0.72, 0.17, "z"),
    (-1, 3, 0.55, 0.30, "j"),
    (-1, 3, 0.86, 0.15, "g"),
    (-1, 2, 0.60, 0.18, "z"),
    (-1, 4, 0.55, 0.20, "wg"),
    (1, 0, 0.34, 0.24, "gz"),
    (1, 0, 0.56, 0.33, "wz"),
    (1, 0, 0.74, 0.20, "g"),
    (1, 3, 0.55, 0.17, "z"),
    (1, 5, 0.78, 0.16, "j"),
]


def anker(s, i, t, frei=0.006):
    """Punkt unter einer Sprosse des Geweihs"""
    p, r = (GEWEIH_L if s < 0 else GEWEIH_R)[i]
    q = spline(np.c_[np.array(p, float), r], 100)[int(t * 99)]
    return Satz(None, MS).P(q[:3]) - V(0, q[3] / 100 - frei, 0)


def bart_f(u, v):
    u, v = np.asarray(u, float), np.asarray(v, float)
    return np.stack(
        [
            (u - 0.5) * (0.085 + 0.10 * np.sin(np.minimum(v * 1.5, 1) * np.pi / 2) - 0.10 * v**3),
            1.605 - 0.66 * v,
            np.interp(v, [0, 0.1, 0.25, 0.5, 0.75, 1], [-0.095, -0.128, -0.150, -0.162, -0.160, -0.170])
            + 0.14 * (u - 0.5) ** 2,
        ],
        -1,
    )


def haar_f(u, v):
    u, v = np.asarray(u, float), np.asarray(v, float)
    x = u - 0.5
    return np.stack(
        [
            x * (0.15 + 0.13 * np.sin(np.minimum(v * 1.4, 1) * np.pi / 2) - 0.08 * v**2),
            1.735 - 0.80 * v,
            np.interp(v, [0, 0.1, 0.22, 0.4, 0.7, 1], [0.065, 0.100, 0.150, 0.200, 0.215, 0.200])
            - 0.32 * x**2 * (1 - 0.35 * v),
        ],
        -1,
    )


KP = R.W * V(-1, 1, 1) + R.d * V(-1, 1, 1) * 0.02 + V(0.02, -0.02, 0)  # Gebetskette am linken Handgelenk


def aermel_netz():
    AE = tuch("aermel")
    n, m = AE.shape[:2]
    T = [AE[np.argmin(AE[:, j, 1]), j] for j in (int(m * 0.50), int(m * 0.74), m - 1)]
    ax = lambda p: R.A + R.d * ((p - R.A) @ R.d)
    return np.stack([np.stack([ax(p) + (p - ax(p)) * t for t in (0.35, 0.68, 1.0)]) for p in T])


def skelett():
    G = gaussian_filter1d(tuch("umhang"), 190 / 9, axis=0, mode="nearest")
    n, m = G.shape[:2]
    R.sheet(
        "cape",
        "chest",
        np.stack(
            [
                [G[int(round(a * (n - 1) / (CC - 1))), int(round(b * (m - 1) / CR))] for b in range(CR + 1)]
                for a in range(CC)
            ]
        ),
    )
    # Rockbahnen: die Knochen hängen fast senkrecht um die Beine, das ausgestellte Netz sitzt starr daran. So fällt der
    # Rock unter Schwerkraft nicht zusammen; sie enden über dem Boden, sonst staucht er sich
    G = gaussian_filter1d(tuch("ober"), 330 / 14, axis=0, mode="wrap")
    n, m = G.shape[:2]
    B = []
    for a in range(SC):
        k = int(round(a * n / SC)) % n
        q = np.stack([G[k, int(round(b * (m - 1) / SR * ROCK))] for b in range(SR + 1)])
        w = np.arctan2(q[0, 0], -(q[0, 2] - 0.015))
        r = np.hypot(q[:, 0], q[:, 2] - 0.015)
        r = np.minimum(r, r[0] + (0.205 - r[0]) * np.linspace(0, 1, SR + 1) ** 0.7)
        B.append(np.stack([np.sin(w) * r, np.linspace(q[0, 1], 0.19, SR + 1), 0.015 - np.cos(w) * r], 1))
    R.sheet("skirt", "hips", np.array(B))
    g = lambda f, c, r: np.stack([[f(a / (c - 1), b / r) for b in range(r + 1)] for a in range(c)]).astype(F)
    R.sheet("bart", "head", g(bart_f, 3, 4))
    R.sheet("haar", "head", g(haar_f, 4, 4))
    A = aermel_netz()
    R.sheet("arma", "fore_l", A * V(-1, 1, 1))
    R.sheet("armb", "fore_r", A)
    for i, (s, k, t, L, a) in enumerate(HANG):
        p = anker(s, k, t)
        R.sheet("hang" + chr(97 + i), "head", np.array([[p - V(0, L * b / 3, 0) for b in range(4)]], F))
    R.sheet("kette", "fore_l", np.array([[KP - V(0, 0.30 * b / 3, 0) for b in range(4)]], F))


skelett()
