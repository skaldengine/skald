"""Wolle, Leinen, Steppstoff, Schnur und Haar"""

import numpy as np

from sdf import F
from textures import Tile, lerp, rng01, save, st


def stoff(name, seed, dunkel, hell, nx, size, koeper=False, tiefe=0.0011, noppen=0.5, rauh=0.90):
    """Gewebe: Leinwand oder Köper mit ungleichen, gedrehten Fäden, Noppen, Pillingflusen"""
    T = Tile(2048, seed)
    r = np.random.RandomState(seed)
    wx, wy = T.fbm(14, 4, 0.55, 1) * 0.45, T.fbm(14, 4, 0.55, 2) * 0.45
    x = T.u * nx + wx
    y = T.v * nx + wy
    ix, iy = np.floor(x).astype(int), np.floor(y).astype(int)
    fx, fy = x - ix - 0.5, y - iy - 0.5
    if koeper:
        ph = (ix + iy) % 4
        over = ph < 2
        k = np.where(over, np.where(ph == 0, fy - 0.5 + 0.0, fy + 0.5), np.where(ph == 2, fx - 0.5, fx + 0.5)) * 0.5
    else:
        over = ((ix + iy) % 2) > 0
        k = np.where(over, fy, fx)
    dick = 0.40 + 0.10 * r.rand(nx + 3)[ix % nx], 0.40 + 0.10 * r.rand(nx + 3)[iy % nx]
    q = lambda a, w: np.sqrt(np.clip(1 - (a / w) ** 2, 0, 1))
    hx, hy = q(fx, dick[0]), q(fy, dick[1])
    wel = np.cos(k * np.pi)
    h = np.where(over, np.maximum(hx * (0.55 + 0.45 * wel), hy * 0.35), np.maximum(hy * (0.55 + 0.45 * wel), hx * 0.35))
    dreh = np.where(over, np.sin((fy * 2.2 + fx * 1.6) * 2 * np.pi), np.sin((fx * 2.2 + fy * 1.6) * 2 * np.pi))
    ton = np.where(over, r.rand(nx + 3)[ix % nx], r.rand(nx + 3)[iy % nx]).astype(F)
    fus = T.fbm((180, 120), 3, 0.6, 5)
    flu = T.scratches(1500, 0.016, 0.8, 9)
    big = T.fbm(4, 6, 0.6, 6)
    aus = st(0.05, 0.5, T.fbm(5, 6, 0.62, 7))
    no = st(0.36, 0.14, T.worley(26, seed=8)[0]) * (T.worley(26, seed=8)[2] > 0.86)
    h = np.clip(0.14 + 0.60 * h + 0.06 * dreh * (h > 0.2) + 0.10 * fus + 0.10 * flu + 0.18 * noppen * no, 0, 1)
    c = lerp(dunkel, hell, np.clip(0.30 * ton + 0.50 * h + 0.14 * fus + 0.16 * big + 0.05, 0, 1))
    c = lerp(c, np.asarray(hell) * 1.35, 0.30 * aus * h)
    c = lerp(c, np.asarray(hell) * 1.2, flu * 0.35)
    save(name, T, c, h, np.clip(rauh - 0.06 * h, 0, 1), size=size, depth=tiefe, ao=0.8)


def h_wolle():
    stoff("h_wolle", 105, (0.040, 0.006, 0.005), (0.215, 0.028, 0.020), 112, 0.20, True, 0.0012, 0.8)


def h_leinen():
    stoff("h_leinen", 106, (0.028, 0.024, 0.021), (0.125, 0.108, 0.090), 128, 0.17, False, 0.0009, 0.5)


def h_steppe():
    stoff("h_steppe", 107, (0.050, 0.020, 0.014), (0.200, 0.082, 0.050), 120, 0.16, False, 0.0009, 0.3)


def h_schnur():
    """Gedrehte Seidenschnur: u rundherum (0..1), v längs"""
    T = Tile(1024, 111)
    s = (T.u * 3 + T.v * 8) % 1
    st_ = np.sqrt(np.clip(1 - ((s - 0.5) * 2.05) ** 2, 0, 1))
    f = np.sin((T.u * 3 * 7 - T.v * 30) * 2 * np.pi) * 0.5 + 0.5
    n = T.fbm(60, 4, 0.6, 1)
    wear = st(0.0, 0.45, T.fbm(5, 6, 0.6, 2))
    h = np.clip(0.1 + 0.7 * st_ + 0.10 * f * st_ + 0.08 * n, 0, 1)
    c = lerp((0.050, 0.009, 0.008), (0.300, 0.060, 0.042), h * 0.7 + 0.25 * n)
    c = lerp(c, (0.19, 0.105, 0.066), wear * 0.45 * h)
    save("h_schnur", T, c, h, 0.82, size=0.02, depth=0.0020)


def h_haar():
    """Haarbüschel, Strähnen entlang v"""
    T = Tile(1024, 112)
    a = T.fbm((90, 5), 4, 0.62, 1, "ridge")
    b = T.fbm((210, 8), 3, 0.6, 2)
    h = rng01(0.7 * a + 0.4 * b)
    save(
        "h_haar",
        T,
        lerp((0.30, 0.27, 0.24), (0.72, 0.68, 0.62), h),
        h,
        0.62 + 0.12 * (1 - h),
        size=0.05,
        depth=0.0012,
        ao=0.7,
    )
