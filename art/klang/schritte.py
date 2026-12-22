"""Schritte im Schnee und brechendes Eis"""

import numpy as np

from .waffen import shards, thump
from .werkzeug import R, SR, add, bp, curve, env, hall, n, noise, sat, save, stereo, t


# ------------------------------------------------------------------ Schritte, Stoff, Schnee
def crunch(s, dens, lo, hi, d):
    """Schnee knirscht: viele winzige Brüche, dichter beim Aufsetzen"""
    y = np.zeros(n(s))
    for _ in range(int(dens * s)):
        a = s * (R.beta(1.5, 3.2))
        g = R.exponential(0.5) * (1 - a / s) ** 1.2
        k = R.uniform(0.0008, 0.006)
        add(y, bp(noise(k * 5), lo * R.uniform(0.7, 1.3), hi * R.uniform(0.6, 1.1), 1) * np.exp(-t(k * 5) / k), a, g)
    return y * np.minimum(1, t(s) / 0.012) + bp(noise(s), 220, 900) * env(s, 0.015, d) * 0.4


def schritt(i):
    save(f"schritt_{i}", stereo(crunch(0.30, 900, 900, 5200, 0.05) + thump(0.30, 95, 55, 0.035) * 0.35, 0.0003), 0.8)


def boss_schritt(i):
    save(
        f"boss_schritt_{i}",
        hall(
            crunch(0.8, 700, 350, 3200, 0.12) * 0.7
            + thump(0.8, 78, 30, 0.20, 2.6) * 1.4
            + bp(noise(0.8), 40, 160) * env(0.8, 0.004, 0.12) * 1.1
            + shards(0.8, 6, 900, 3800, 0.03, 0.1) * 0.3,
            1.8,
            0.16,
        ),
    )


def stampfer():
    s = 3.2
    y = thump(s, 96, 24, 0.62, 3.2) * 1.5 + bp(noise(s), 28, 190) * env(s, 0.003, 0.38) * 2.2
    y = add(y, crunch(1.5, 1000, 260, 4000, 0.25), 0, 0.9)
    y = add(y, shards(2.4, 60, 700, 6000, 0.05, 0.4), 0.02, 0.7)
    y += bp(noise(s), 300, 2400) * env(s, 0.002, 0.09) * 1.3
    save("stampfer", hall(sat(y, 1.6), 3.4, 0.28))


# ------------------------------------------------------------------ Eis und Boss
def eis_knirscht(i):
    s = 2.2
    x = t(s)
    y = np.zeros(n(s))
    for _ in range(26):
        a = R.uniform(0, 1.7)
        d = R.uniform(0.02, 0.14)
        f = R.uniform(180, 1500)
        m = n(d * 5)
        q = np.arange(m) / SR
        add(y, np.sin(2 * np.pi * f * (q + 0.6 * d * np.exp(-q / d))) * np.exp(-q / d) * R.uniform(0.1, 0.8), a)
    y += (
        bp(noise(s), 60, 260)
        * (0.4 + 0.6 * np.abs(np.sin(5 * x + 2 * np.sin(3 * x))))
        * curve(s, (0, 0), (0.2, 0.7), (0.8, 0.5), (1, 0))
    )
    save(f"eis_knirscht_{i}", hall(y + shards(s, 14, 1200, 6000, 0.03, 0.7) * 0.4, 2.2, 0.24))


def eis_bricht():
    s = 4.0
    y = np.zeros(n(s))
    for k, a in enumerate((0, 0.09, 0.17, 0.34, 0.61)):
        y = add(
            y,
            bp(noise(1.2), 240, 6500) * env(1.2, 0.001, 0.05 + 0.05 * (k == 3)) + thump(1.2, 180, 42, 0.16, 2.4) * 0.8,
            a,
            (0.6, 0.5, 0.7, 1.4, 0.5)[k],
        )
    y = add(y, shards(3.4, 210, 900, 9000, 0.06, 0.75), 0.05, 0.8)
    y = add(y, crunch(2.0, 700, 300, 3500, 0.3), 0.35, 0.7)
    save("eis_bricht", hall(sat(y, 1.5), 3.6, 0.27))
