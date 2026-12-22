"""Schmiedeeisen, Bronze und Patina"""

import numpy as np

from textures import Tile, lerp, rng01, save, st


def h_eisen():
    """Geschwärztes Schmiedeeisen: flache Hammerschläge, Brünierung, wenig Rost, blanke Schrammen"""
    T = Tile(2048, 101)
    u, v = T.warp(7, 0.02)
    ham, _, hc = T.worley(9, seed=1, u=u, v=v)
    ham = np.clip(ham, 0, 1)
    f = T.fbm(16, 7, 0.6, 2)
    big = T.fbm(3, 5, 0.6, 3)
    rost = st(0.16, 0.46, T.fbm(6, 8, 0.66, 4) + 0.12 * big)
    narbe = st(0.22, 0.5, T.fbm(64, 5, 0.62, 5)) * (0.25 + 0.75 * rost)
    tief = T.scratches(70, 0.11, 1.6, 6)
    fein = T.scratches(1500, 0.045, 0.8, 7)
    h = np.clip(0.55 + 0.30 * ham**2 + 0.05 * f - 0.20 * tief - 0.03 * fein - 0.25 * narbe + 0.04 * rost, 0, 1)
    c = lerp((0.052, 0.054, 0.060), (0.135, 0.132, 0.130), rng01(f + 0.5 * big + 0.3 * hc))
    c = lerp(c, (0.36, 0.345, 0.325), np.clip(tief * 0.6 + fein * 0.30, 0, 1))
    c = lerp(c, lerp((0.050, 0.022, 0.012), (0.175, 0.078, 0.034), T.fbm(40, 5, 0.6, 12) * 0.5 + 0.5), rost * 0.62)
    c = lerp(c, (0.022, 0.017, 0.014), narbe * 0.7)
    save(
        "h_eisen",
        T,
        c,
        h,
        np.clip(0.44 + 0.30 * rost + 0.2 * narbe - 0.12 * tief - 0.05 * fein + 0.09 * f + 0.07 * big, 0.1, 1),
        np.clip(1 - 0.75 * rost - 0.3 * narbe, 0, 1),
        size=0.30,
        depth=0.0016,
        ao=0.7,
    )


def h_bronze():
    """Gealterte Bronze: braune Haut, Reste von Glanz, Gusskorn, feine Schrammen"""
    T = Tile(2048, 102)
    big = T.fbm(3, 6, 0.6, 1)
    f = T.fbm(14, 7, 0.62, 2)
    korn = T.fbm(120, 4, 0.6, 3)
    fleck = st(0.02, 0.42, T.fbm(7, 7, 0.64, 4))
    pore, _, pc = T.worley(110, seed=5)
    gr = np.clip((pc - 0.50) * 2, 0, 1) ** 1.6
    pore = st(0.40, 0.10, (pore + 0.16 * korn + 0.10 * f) / (gr + 0.05)) * st(-0.10, 0.35, T.fbm(9, 5, 0.6, 12))
    tief = T.scratches(70, 0.09, 1.5, 6)
    fein = T.scratches(1700, 0.04, 0.8, 7)
    h = np.clip(0.6 + 0.08 * f + 0.05 * korn - 0.30 * pore - 0.18 * tief - 0.03 * fein, 0, 1)
    c = lerp((0.115, 0.066, 0.034), (0.300, 0.172, 0.078), rng01(f + 0.8 * big))
    c = lerp(
        c, (0.62, 0.40, 0.19), np.clip(0.55 * tief + 0.32 * fein + 0.35 * st(0.62, 0.95, rng01(big + 0.4 * f)), 0, 1)
    )
    c = lerp(c, (0.062, 0.040, 0.026), fleck * 0.62)
    c = lerp(c, (0.030, 0.021, 0.014), pore * 0.6)
    save(
        "h_bronze",
        T,
        c,
        h,
        np.clip(0.36 + 0.22 * fleck + 0.3 * pore + 0.10 * f - 0.06 * fein + 0.06 * korn, 0.12, 1),
        np.clip(1 - 0.30 * fleck - 0.6 * pore, 0, 1),
        size=0.22,
        depth=0.0009,
        ao=0.6,
    )


def h_patina():
    """Dunkler Belag in den Vertiefungen: Ruß, Erde, ein Hauch Grünspan"""
    T = Tile(1024, 103)
    f = T.fbm(12, 7, 0.64, 1)
    g = st(0.05, 0.5, T.fbm(8, 7, 0.66, 2))
    k = T.fbm(110, 4, 0.62, 3)
    h = rng01(0.6 * f + 0.4 * k)
    c = lerp((0.018, 0.015, 0.012), (0.062, 0.048, 0.034), h)
    c = lerp(c, lerp((0.035, 0.052, 0.042), (0.115, 0.165, 0.130), h), g * 0.75)
    save("h_patina", T, c, h, 0.82 + 0.1 * k, 0.0, size=0.2, depth=0.0016)
