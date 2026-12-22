"""Atlas mit sechzehn verschiedenen Lamellen"""

import numpy as np

from textures import Tile, lerp, rng01, st
from .saetze import platt


def h_lamelle():
    """Atlas mit 4 × 4 verschiedenen Lamellen: schwarzer Lack auf Eisen, an Kanten blank, um die Löcher Rost, unter der
    Schnur dunkel. Jede Zelle eine Platte, v = 0 oben"""
    n = 2048
    T = Tile(n, 114)
    g = 4
    a = T.u * g
    b = T.v * g
    ix, iy = np.floor(a).astype(int), np.floor(b).astype(int)
    x = (a - ix - 0.5) * 2 / 0.92
    y = (b - iy - 0.5) * 2 / 0.92
    r = np.random.RandomState(8)
    z = lambda lo, hi: r.uniform(lo, hi, (g, g))[iy, ix]
    kante = np.minimum(1 - np.abs(x), 1 - np.abs(y)) * 0.92
    f = T.fbm(22, 7, 0.62, 1)
    f2 = T.fbm(60, 5, 0.62, 2)
    big = T.fbm(8, 5, 0.6, 3)
    fein = T.scratches(2600, 0.025, 0.8, 4)
    tief = T.scratches(160, 0.05, 1.6, 5)
    blank = st(0.060, 0.004, kante + 0.09 * f + 0.04 * f2) * z(0.35, 1.0)
    ab = st(0.30, 0.62, 0.5 * f + 0.5 * big + 0.5 + z(-0.28, 0.08))
    platz = st(0.62, 0.70, ab)
    loch = np.zeros_like(x)
    for lx in (-0.52, 0.52):
        for ly in (-0.80, -0.52, 0.60):
            loch = np.maximum(loch, st(0.105, 0.075, np.hypot(x - lx, (y - ly) * 1.6)))
    hof = np.zeros_like(x)
    for lx in (-0.52, 0.52):
        for ly in (-0.80, -0.52, 0.60):
            hof = np.maximum(hof, st(0.30, 0.06, np.hypot(x - lx, (y - ly) * 1.3)))
    beule = np.zeros_like(x)
    for i in range(3):
        bx, by, bs = (
            r.uniform(-0.8, 0.8, (g, g))[iy, ix],
            r.uniform(-0.8, 0.8, (g, g))[iy, ix],
            r.uniform(0.12, 0.34, (g, g))[iy, ix],
        )
        beule += np.exp(-((x - bx) ** 2 + (y - by) ** 2) / bs**2) * r.uniform(-0.2, 1, (g, g))[iy, ix]
    rost = np.clip(
        hof * 0.7 + platz * 0.7 * st(0.05, 0.5, f) + 0.55 * st(0.22, 0.5, T.fbm(12, 6, 0.65, 9) + z(-0.25, 0.08)), 0, 1
    )
    h = np.clip(
        0.62 - 0.55 * loch + 0.06 * f + 0.03 * f2 - 0.10 * platz - 0.16 * tief - 0.03 * fein - 0.22 * beule, 0, 1
    )
    lack = lerp(
        lerp((0.010, 0.010, 0.011), (0.026, 0.023, 0.022), rng01(f + big)),
        (0.060, 0.018, 0.012),
        st(0.55, 0.95, z(0, 1)) * 0.8,
    )
    c = lerp(lack, (0.105, 0.100, 0.098), platz)
    c = lerp(c, lerp((0.040, 0.018, 0.010), (0.125, 0.050, 0.021), rng01(f2 + f)), rost * 0.70)
    c = lerp(c, (0.52, 0.49, 0.45), np.clip(blank * 0.9 + tief * 0.6 + fein * 0.10, 0, 1))
    c = lerp(c, (0.008, 0.007, 0.006), loch)
    dreck = st(0.05, 0.45, T.fbm(10, 6, 0.62, 13) + 0.35 * st(0.0, -1.0, y))
    c = lerp(c, (0.050, 0.037, 0.026), dreck * 0.30)
    m = np.clip(np.maximum(platz * 0.85, blank) + 0.3 * tief - 0.6 * rost, 0, 1) * (1 - loch) * (1 - dreck * 0.7)
    ro = np.clip(
        0.26 + 0.14 * rng01(f) + 0.36 * rost - 0.02 * blank + 0.28 * dreck + 0.16 * platz + 0.5 * loch, 0.12, 1
    )
    platt("h_lamelle", c, h, ro, m, 0.18, 0.0011, 0.5)
