"""Kehlen von Drache, Wächter und Held"""

import numpy as np
from scipy.signal import resample_poly

from .werkzeug import SR, hall, lp, n, noise, sat, save, sweep, t


def voice(s, f0, form, rough=0.5, breath=0.3, sub=0.5):
    """Riesige Kehle: Stimmlippen mit Untertönen, geformt von wandernden Formanten"""
    x = t(s)
    jit = lp(noise(s), 26) * 9
    f = f0 * (1 + jit * 0.10 * rough)
    ph = 2 * np.pi * np.cumsum(f) / SR
    src = sum(np.sin(ph * k + 0.3 * k) / k**0.75 for k in range(1, 34))
    src = src + sub * sum(np.sin(ph * k * 0.5 + k) / k for k in (1, 3, 5, 7))
    src = sat(src * (1 + rough * 0.8 * np.sin(ph * 0.25) * (1 + jit)), 0.9)
    src = src + noise(s) * breath * (1 + 0.8 * np.sin(ph * 0.5))
    y = sum(sweep(src, fc, q) * a for fc, q, a in form)
    return y + lp(src, 150) * 0.3


def bruellen():
    s = 3.6
    x = np.linspace(0, 1, n(s))
    f0 = np.interp(x, (0, 0.12, 0.45, 0.8, 1), (48, 82, 74, 52, 36))
    e = np.interp(x, (0, 0.05, 0.2, 0.62, 1), (0, 0.7, 1, 0.75, 0)) ** 1.3
    form = (
        (np.interp(x, (0, 0.2, 0.6, 1), (260, 620, 540, 280)), 5, 1.0),
        (np.interp(x, (0, 0.25, 0.7, 1), (720, 1150, 980, 600)), 6, 0.75),
        (np.interp(x, (0, 1), (2300, 1900)), 6, 0.30),
        (np.full(n(s), 3400.0), 5, 0.16),
    )
    y = voice(s, f0, form, 1.0, 0.65, 0.9) * e
    y = (
        y
        + resample_poly(voice(s * 0.5, f0[::2], tuple((f[::2], q, a) for f, q, a in form), 1, 0.5, 0.6), 2, 1)[: n(s)]
        * e
        * 0.7
    )
    save("bruellen", hall(sat(y / np.abs(y).max() * 2.2, 1.4), 4.2, 0.34, 3200))


def boss_laut(i):
    s = (0.8, 1.0, 0.7)[i - 1]
    x = np.linspace(0, 1, n(s))
    y = voice(
        s,
        np.interp(x, (0, 0.2, 1), (60, 86, 44)),
        (
            (np.interp(x, (0, 0.3, 1), (320, 560, 300)), 5, 1.0),
            (np.interp(x, (0, 0.3, 1), (800, 1000, 640)), 6, 0.6),
            (np.full(n(s), 2200.0), 5, 0.2),
        ),
        0.9,
        0.5,
        0.8,
    ) * np.interp(x, (0, 0.08, 0.4, 1), (0, 1, 0.7, 0))
    save(f"boss_laut_{i}", hall(sat(y / np.abs(y).max() * 2, 1.2), 2.6, 0.22, 3200))


def boss_schmerz(i):
    s = 0.9
    x = np.linspace(0, 1, n(s))
    y = voice(
        s,
        np.interp(x, (0, 0.15, 1), (95, 120, 50)),
        (
            (np.interp(x, (0, 0.2, 1), (500, 760, 340)), 5, 1.0),
            (np.interp(x, (0, 1), (1300, 800)), 6, 0.7),
            (np.full(n(s), 2500.0), 5, 0.3),
        ),
        1,
        0.7,
        0.6,
    ) * np.interp(x, (0, 0.04, 0.4, 1), (0, 1, 0.6, 0))
    save(f"boss_schmerz_{i}", hall(sat(y / np.abs(y).max() * 2, 1.4), 2.6, 0.22, 3600))


def boss_atem(i):
    s = 1.9
    x = np.linspace(0, 1, n(s))
    y = (
        sweep(noise(s), np.interp(x, (0, 0.4, 1), (300, 620, 260)), 2.4) * np.sin(np.pi * x) ** 1.6
        + voice(s, np.full(n(s), 38.0), ((np.full(n(s), 260.0), 4, 0.5),), 1, 0.4) * np.sin(np.pi * x) ** 2 * 0.3
    )
    save(f"boss_atem_{i}", hall(y, 2, 0.2, 3000))


def held_laut(i):
    s = (0.30, 0.34, 0.28)[i - 1]
    x = np.linspace(0, 1, n(s))
    f = np.interp(x, (0, 0.25, 1), ((125, 165, 118), (135, 190, 125), (118, 150, 105))[i - 1])
    src = sum(np.sin(2 * np.pi * np.cumsum(f) / SR * k) / k for k in range(1, 26)) + noise(s) * 0.9
    y = (
        sweep(src, np.interp(x, (0, 1), (640, 520)), 7)
        + 0.55 * sweep(src, np.interp(x, (0, 1), (1180, 1010)), 8)
        + 0.25 * sweep(src, 2500.0, 7)
    )
    save(f"held_laut_{i}", hall(y * np.interp(x, (0, 0.1, 0.45, 1), (0, 1, 0.6, 0)), 1.0, 0.06))


def held_schmerz(i):
    s = 0.42
    x = np.linspace(0, 1, n(s))
    f = np.interp(x, (0, 0.15, 1), (170, 215, 120)) * (1 + lp(noise(s), 30) * 0.4)
    src = sum(np.sin(2 * np.pi * np.cumsum(f) / SR * k) / k**0.9 for k in range(1, 26)) + noise(s) * 0.8
    y = (
        sweep(src, np.interp(x, (0, 1), (760, 540)), 6)
        + 0.6 * sweep(src, np.interp(x, (0, 1), (1320, 1050)), 8)
        + 0.3 * sweep(src, 2600.0, 7)
    )
    save(f"held_schmerz_{i}", hall(y * np.interp(x, (0, 0.06, 0.5, 1), (0, 1, 0.55, 0)), 1.0, 0.06))
