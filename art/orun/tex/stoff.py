"""Seide und verkohlter Stoff"""

import numpy as np

from sdf import F
from textures import Tile, lerp, rng01, save, st


def o_seide():
    """Schwere dunkle Seide, tintengrün: Damast aus Wellenschuppen und Quellringen, fadenscheinig, Wasserränder.
    uv, 32 cm"""
    n = 2048
    T = Tile(n, 206)
    u, v = T.u + 0.004 * T.fbm(6, 4, 0.5, 1), T.v + 0.004 * T.fbm(6, 4, 0.5, 2)
    m = 8
    best = np.zeros((n, n), F)
    for j in range(-1, 2 * m * 2 + 2):  # Wellenschuppen: versetzte Reihen, die untere deckt die obere
        y0 = j / (2 * m * 2)
        x = (u * m + 0.5 * (j & 1)) % 1 - 0.5
        r = np.hypot(x / m, (v - y0) * 1.0) * m
        d = r <= 0.5
        ring = np.abs(((r * 8) % 1) - 0.5) < 0.23
        best = np.where(d & (v <= y0 + 0.001), ring * 1.0, best)
    gr, _, gc = T.worley(3, seed=5)
    br = st(0.30, 0.28, gr)
    rr = np.abs(((gr * 30) % 1) - 0.5) < 0.24
    pat = np.where(br > 0.5, rr * 1.0, best)
    pat = np.clip(T.blur(pat.astype(F), 1.3), 0, 1)
    fa = 210
    ket = np.sin(T.u * fa * 2 * np.pi) * 0.5 + 0.5
    sch = np.sin(T.v * fa * 1.2 * 2 * np.pi) * 0.5 + 0.5
    duenn = st(0.10, 0.50, T.fbm(4, 7, 0.64, 6))
    lauf = T.fbm((90, 3), 4, 0.6, 7)
    wr = T.fbm(3, 7, 0.60, 8)
    rand_ = st(0.035, 0.0, np.abs(wr - 0.10)) * 0.8 + st(0.02, 0.0, np.abs(wr + 0.16)) * 0.5
    zieh = T.scratches(500, 0.07, 0.8, 9)
    h = np.clip(0.26 + 0.16 * ket * (1 - pat) + 0.16 * sch * pat + 0.12 * pat + 0.05 * lauf + 0.10 * zieh, 0, 1)
    c = lerp((0.0070, 0.0125, 0.0110), (0.020, 0.034, 0.029), 0.35 * ket + 0.25 * rng01(wr) + 0.2 * rng01(lauf))
    c = lerp(c, (0.046, 0.062, 0.048), pat * (1 - 0.60 * duenn) * (0.6 + 0.4 * sch))
    c = lerp(c, (0.072, 0.066, 0.047), duenn * 0.40 + rand_ * 0.42)
    c = lerp(c, (0.115, 0.105, 0.078), zieh * 0.30)
    save(
        "o_seide",
        T,
        c,
        h,
        np.clip(0.66 - 0.20 * pat * (1 - duenn) + 0.18 * duenn + 0.08 * rand_, 0.2, 1),
        0.0,
        size=0.32,
        depth=0.0008,
        ao=0.6,
    )


def o_kohle():
    """Verkohlter, verschlammter Stoff: rußschwarz, faserig, stellenweise graue Asche und Blasen"""
    T = Tile(1024, 220)
    u, v = T.warp(5, 0.03)
    f1 = T.fbm((26, 150), 4, 0.6, 1, None, u, v)
    f2 = T.fbm((150, 26), 4, 0.6, 2, None, u, v)
    w = T.fbm(5, 7, 0.62, 3)
    asche = st(0.12, 0.48, T.fbm(8, 7, 0.66, 4) + 0.25 * w)
    bl = st(0.30, 0.06, T.worley(26, seed=5, u=u, v=v)[0]) * st(0.0, 0.3, T.fbm(6, 4, seed=6))
    k = T.fbm(180, 3, 0.6, 7)
    h = np.clip(0.5 + 0.14 * np.maximum(f1, f2) + 0.16 * w + 0.14 * bl + 0.05 * k, 0, 1)
    c = lerp((0.016, 0.014, 0.012), (0.060, 0.050, 0.038), rng01(w + 0.5 * f1))
    c = lerp(c, (0.150, 0.138, 0.118), asche * 0.40 * (0.4 + 0.6 * rng01(k + f2)))
    save(
        "o_kohle",
        T,
        c,
        h,
        np.clip(0.80 + 0.14 * asche - 0.12 * bl + 0.05 * k, 0.4, 1),
        0.0,
        size=0.2,
        depth=0.0016,
        ao=0.7,
    )
