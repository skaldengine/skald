"""Leder, Tuch und Fell"""

import numpy as np

from .muster import F, Tile, lerp, rng01, st
from .speichern import save


def cloth_banner():
    cloth("cloth_banner", 34, (0.030, 0.006, 0.007), (0.175, 0.022, 0.024), 170)


def leather():
    T = Tile(2048, 15)
    u, v = T.warp(10, 0.015)
    f1, f2, c = T.worley(70, seed=1, u=u, v=v)
    cell = st(0, 0.28, f2 - f1)
    g1, g2, _ = T.worley(150, seed=2, u=u, v=v)
    c2 = st(0, 0.3, g2 - g1)
    wr = T.fbm(7, 6, 0.6, 3, "ridge")
    wear = st(0.05, 0.5, T.fbm(5, 6, 0.6, 4))
    sc = T.scratches(300, 0.05, 1.2, 6)
    h = np.clip(0.18 + 0.50 * cell * (0.75 + 0.25 * c) + 0.10 * c2 + 0.16 * rng01(wr) - 0.15 * sc, 0, 1)
    col = lerp((0.012, 0.009, 0.008), (0.052, 0.034, 0.024), h)
    col = lerp(col, (0.150, 0.090, 0.055), wear * 0.32 * cell)
    col = lerp(col, (0.20, 0.13, 0.085), sc * 0.35)
    save("leather", T, col, h, np.clip(0.62 - 0.20 * cell * (1 - wear) + 0.08 * wear, 0, 1), size=0.2, depth=0.0016)


def weave(T, nx, ny, seed, thick=1.0):
    """Leinwandbindung mit gedrehten Fäden: Höhe, Fadenwert"""
    x = T.u * nx + 0.10 * T.fbm(20, 3, seed=seed)
    y = T.v * ny + 0.10 * T.fbm(20, 3, seed=seed + 1)
    ix, iy = np.floor(x), np.floor(y)
    fx, fy = x - ix - 0.5, y - iy - 0.5
    over = ((ix + iy) % 2) > 0.5
    prof = lambda a: np.sqrt(np.clip(1 - (a / (0.47 * thick)) ** 2, 0, 1))
    warp_h = prof(fx) * (0.6 + 0.4 * np.cos(fy * np.pi) * np.where(over, 1, -1))
    weft_h = prof(fy) * (0.6 + 0.4 * np.cos(fx * np.pi) * np.where(over, -1, 1))
    h = np.maximum(warp_h, weft_h)
    is_w = warp_h > weft_h
    tw = np.where(is_w, np.sin((fy * 3 + fx * 2.2) * 2 * np.pi), np.sin((fx * 3 + fy * 2.2) * 2 * np.pi))
    rs = np.random.RandomState(seed)
    tone = np.where(is_w, rs.rand(nx + 2)[ix.astype(int) % nx], rs.rand(ny + 2)[iy.astype(int) % ny])
    return h + 0.10 * tw * (h > 0.1), tone.astype(F)


def cloth(name, seed, dark, light, nx=128, dirt=(0.05, 0.035, 0.025), size=0.35):
    T = Tile(2048, seed)
    h, tone = weave(T, nx, nx, 1)
    fuzz = T.fbm(300, 2, 0.6, 5)
    wear = st(0.05, 0.5, T.fbm(5, 7, 0.62, 6))
    h = np.clip(0.12 + 0.72 * h + 0.10 * fuzz - 0.10 * wear, 0, 1)
    col = lerp(dark, light, np.clip(0.45 * tone + 0.55 * h + 0.12 * fuzz, 0, 1))
    col = lerp(col, dirt, wear * 0.45)
    fade = st(0.1, 0.6, T.fbm(3, 5, seed=9))
    col = lerp(col, np.asarray(light) * 1.25, fade * 0.25)
    save(name, T, col, h, np.clip(0.92 - 0.05 * h, 0, 1), size=size, depth=0.0022)


def cloth_cloak():
    cloth("cloth_cloak", 16, (0.050, 0.010, 0.008), (0.215, 0.036, 0.026))


def cloth_tunic():
    cloth("cloth_tunic", 17, (0.045, 0.044, 0.046), (0.190, 0.180, 0.168), 160)


def cloth_boss():
    cloth("cloth_boss", 18, (0.010, 0.016, 0.030), (0.055, 0.080, 0.125), 96, (0.10, 0.11, 0.12))


def fur():
    """Fell: kurze, gelegte Haarsträhnen"""
    T = Tile(2048, 19)
    u, v = T.warp(5, 0.05)
    u2, v2 = T.warp(9, 0.02, 40)
    st1 = T.fbm((90, 10), 4, 0.62, 1, "ridge", u, v)
    st2 = T.fbm((260, 22), 3, 0.6, 2, "ridge", u2, v2)
    cl, _, cc = T.worley(26, 9, seed=3, u=u, v=v)
    h = rng01(0.55 * st1 + 0.30 * st2 + 0.35 * (1 - np.clip(cl, 0, 1)) + 0.1 * cc)
    col = lerp((0.055, 0.042, 0.034), (0.40, 0.335, 0.265), h**1.4)
    col = lerp(col, (0.62, 0.57, 0.50), st(0.72, 1, h) * 0.6)
    save("fur", T, col, h, 0.85, size=0.3, depth=0.014)
