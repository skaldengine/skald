"""Wolken und Rahmen um den Drachen, fertiges Ringbild"""

import numpy as np

from sdf import st
from .drache import bein, breite, kopf, leib, mitte
from .zeichnung import R0, R1, RM, Tafel, UM


def wolke(t, x, y, g, j):
    """Glückswolke: drei Spiralen auf einem Schweif"""
    sp = lambda cx, cy, r, d: [
        (cx + r * (1 - w / 9.5) * np.cos(w + 2.2) * d, cy + r * (1 - w / 9.5) * np.sin(w + 2.2))
        for w in np.linspace(8.2, 0, 16)
    ]
    for cx, cy, r, d in ((0, 0, 0.42, 1), (0.62, -0.16, 0.30, 1), (-0.52, -0.18, 0.27, -1)):
        t.strang([(x + a * g * j, y + b * g) for a, b in sp(cx, cy, r, d)], 0.062 * g, 0.05 * g, 0.42, 40, 0.02)
    t.strang(
        [(x + a * g * j, y + b * g) for a, b in ((-0.7, -0.40), (0, -0.36), (0.8, -0.46), (1.5, -0.30), (2.2, -0.42))],
        0.06 * g,
        0.015,
        0.42,
        6,
        0.02,
    )


def rahmen(t):
    h, b = t.H.shape
    s = (np.arange(b) + 0.5) / t.k
    y = t.y0 + (np.arange(h) + 0.5) / t.k
    for R, w in ((9.62, 0.20), (14.98, 0.20)):
        z = np.abs(y + RM - R) < w + 0.06
        Y, S = np.meshgrid(y[z] + RM - R, s, indexing="ij")
        n = np.round(UM * 2.6)
        p = ((S / UM * n) % 1 - 0.5) / n * UM * R / RM
        H = 0.5 * st(w, w - 0.03, np.abs(Y))
        r = np.hypot(p, Y)
        H = np.where(np.abs(Y) < w - 0.055, 0.22, H)
        H = np.maximum(H, 0.75 * np.sqrt(np.clip(1 - (r / 0.115) ** 2, 0, 1)))
        L = np.where((np.abs(Y) > w) | (np.abs(np.abs(Y) - (w - 0.055)) < 0.012) | (np.abs(r - 0.125) < 0.012), 0, 1)
        t.H[z] = H
        t.L[z] = L


def ringbild(k=UM and 16384 / UM):
    t = Tafel(16384, int(round((R1 - R0) * k)), k, 0, R0 - RM, True)
    r_ = np.random.default_rng(5)
    # Wolken überall, wo der Leib Platz lässt
    for s in np.arange(1.0, UM - 0.5, 0.92):
        for j in (-1, 1):
            g = r_.uniform(0.55, 1.0)
            y = j * r_.uniform(1.3, 2.15)
            s_ = s + r_.uniform(-0.4, 0.4)
            if abs(y - mitte(s_)) > breite(s_) + 0.25 + 0.35 * g or s_ < 4 and abs(y) > 1.6:
                wolke(t, s_, np.clip(y, -2.62 + 0.45 * g, 2.6 - 0.45 * g), g, r_.choice((-1, 1)))
    for s in np.arange(8.6, UM - 3.5, 0.62):
        m, b = float(mitte(s)), float(breite(s))
        t.strang([(s - 0.25, m + b * 0.8), (s + 0.05, m + b * 1.16), (s + 0.50, m + b * 1.42 + 0.05)], 0.23, 0.02, 0.6)
    for y in (-0.45, -0.2, 0.05, 0.3, 0.5):
        t.strang(
            [
                (UM - 2.6, float(mitte(UM - 2.6)) + y * 0.3),
                (UM - 1.5, y * 0.8),
                (UM - 0.6, y * 1.6),
                (UM + 0.15, y * 1.9 + 0.15),
            ],
            0.13,
            0.015,
            0.55,
        )
    leib(t)
    for k_, j in ((5, 1), (6, -1), (11, 1), (12, -1)):
        bein(t, RM * (np.pi / 2 + np.pi * k_) / 9, j)
    kopf(t)
    rahmen(t)
    return t
