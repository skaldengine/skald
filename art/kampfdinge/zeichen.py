"""Runenkreis und Feuerbogen"""

import numpy as np

from sdf import F, V
from .risse import band


def runen():
    # Bannkreis, Radius 1: zwei Ringe, Zeichen dazwischen
    r = np.random.RandomState(9)
    L = []

    def bogen(ra, b, a0, a1, k):
        a = np.linspace(a0, a1, k + 1)
        d = np.stack([np.sin(a), 0 * a, np.cos(a)], 1)
        P = np.concatenate([d * (ra - b), d * (ra + b)])
        i = np.arange(k)
        L.append(
            (P.astype(F), np.concatenate([np.stack([i, i + 1, i + k + 2], 1), np.stack([i, i + k + 2, i + k + 1], 1)]))
        )

    bogen(0.985, 0.010, 0, 2 * np.pi, 260)
    bogen(0.80, 0.005, 0, 2 * np.pi, 220)
    bogen(0.76, 0.002, 0, 2 * np.pi, 220)
    for i in range(24):
        a = i / 24 * 2 * np.pi
        for k in range(r.randint(2, 5)):
            ra = r.uniform(0.83, 0.95)
            s = r.uniform(0.02, 0.06)
            q = r.uniform(-0.06, 0.06)
            bogen(ra, 0.0045, a + q - s, a + q + s, 6)
        q = r.uniform(-0.03, 0.03)
        d = V(np.sin(a + q), 0, np.cos(a + q))
        n = V(d[2], 0, -d[0]) * 0.004
        L.append(
            (np.array([d * 0.83 - n, d * 0.95 - n, d * 0.83 + n, d * 0.95 + n], F), np.array([[0, 1, 3], [0, 3, 2]]))
        )
    band(L, "runen")


def feuerbogen():
    # Fliegende Sichel, 3,6 m breit, Spitze voran nach -z: drei gegeneinander gekippte Blätter mit
    # zerrissener Hinterkante
    r = np.random.RandomState(4)
    L = []
    n = 56
    u = np.linspace(-1, 1, n)
    for kipp, tief, b in ((0.15, 0.20, 1.0), (0.9, 0.15, 0.8), (-0.6, 0.12, 0.75)):
        dick = tief * (1 - np.abs(u) ** 2.2) * (1 + 0.30 * r.uniform(-1, 1, n) * (1 - np.abs(u))) + 0.004
        vorn = np.stack([u * 1.8, u * 0.22, u * u * 0.85], 1)
        hinten = vorn + np.stack([-u * 0.10 * dick, np.sin(kipp) * dick, np.cos(kipp) * dick], 1)
        i = np.arange(n - 1)
        L.append(
            (
                np.concatenate([vorn, hinten]).astype(F),
                np.concatenate([np.stack([i, i + 1, i + n + 1], 1), np.stack([i, i + n + 1, i + n], 1)]),
            )
        )
    band(L, "feuerbogen")
