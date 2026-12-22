"""Oberflächen des Lindwurms, alles gerechnet: Haut, Leder, Horn, Maul, Auge und die Flughaut mit Adern, Narben und
Rissen.
LAUT=1 python art/lindwurm_haut.py [koerper] [flughaut]      schreibt cache/art/textures/l_*"""

import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import leise
import numpy as np, textures as X
from PIL import Image
from lindwurm import FING, ART

X.OUT = os.path.join(ART, "textures")
st, lerp, rng = X.st, X.lerp, X.rng01
F = np.float32
PI = np.pi


def koerper():
    # Haut: winzige Körnerschuppen, Risse, Staub in den Fugen, abgeriebene Kuppen
    T = X.Tile(2048, 61)
    u, v = T.warp(6, 0.02)
    a, b, z = T.worley(58, 66, 1, 0.8, u, v)
    c, d, y = T.worley(150, 150, 2, 0.9)
    rand, rf = st(0.02, 0.34, b - a), st(0.02, 0.3, d - c)
    kup = np.sqrt(np.clip(1 - (a / 0.8) ** 2, 0, 1))
    gro = T.fbm(4, 6, 0.6, 3)
    riss = st(0.03, 0, np.abs(T.fbm(7, 6, 0.6, 9))) * st(0.05, 0.3, T.fbm(4, 3, seed=8))
    h = rng(rand * 0.5 + kup * 0.45 * (0.6 + 0.4 * z) + 0.10 * rf + 0.12 * gro - 0.35 * riss)
    col = lerp((0.020, 0.017, 0.016), (0.090, 0.072, 0.058), rng(0.5 * z + 0.9 * gro + 0.25 * kup))
    col = lerp(col, (0.045, 0.055, 0.050), 0.55 * st(0.05, 0.45, T.fbm(6, 6, 0.6, 14)))
    col = lerp(col, (0.16, 0.13, 0.10), 0.40 * st(0.72, 0.98, h))
    col = lerp(col, (0.055, 0.042, 0.030), 0.6 * (1 - rand))
    X.save(
        "l_haut",
        T,
        col,
        h,
        np.clip(0.50 + 0.28 * (1 - rand) - 0.14 * kup * z + 0.12 * gro, 0.22, 1),
        size=1.3,
        depth=0.018,
    )
    # Leder: Bauch, Narben, Kehle
    T = X.Tile(2048, 62)
    u, v = T.warp(5, 0.04)
    f = T.fbm((9, 26), 6, 0.58, 2, "ridge", u, v)
    a, b, z = T.worley(80, 80, 1, 0.9, u, v)
    r = st(0.02, 0.3, b - a)
    g = T.fbm(5, 6, 0.6, 4)
    h = rng(0.55 * f + 0.35 * r + 0.25 * g)
    col = lerp((0.115, 0.070, 0.044), (0.340, 0.235, 0.150), rng(h + 0.7 * g))
    col = lerp(col, (0.20, 0.065, 0.042), 0.5 * st(0.05, 0.4, T.fbm(4, 5, 0.6, 11)))
    col = lerp(col, (0.05, 0.034, 0.026), 0.7 * st(0.45, 0.15, h))
    X.save("l_leder", T, col, h, np.clip(0.56 + 0.25 * (1 - h), 0, 1), size=1.1, depth=0.02)
    T = X.Tile(1024, 63)
    f = T.fbm((60, 4), 5, 0.6, 1, "ridge")
    g = T.fbm(6, 6, 0.6, 2)
    r = st(0.55, 0.8, T.fbm((5, 40), 5, 0.6, 4, "ridge"))
    h = rng(0.6 * f + 0.5 * g - 0.5 * r)
    col = lerp((0.06, 0.048, 0.036), (0.33, 0.27, 0.19), rng(h + 0.4 * g))
    col = lerp(col, (0.03, 0.024, 0.02), 0.6 * r)
    X.save("l_horn", T, col, h, np.clip(0.48 + 0.3 * (1 - h), 0, 1), size=0.5, depth=0.008)
    T = X.Tile(1024, 64)
    f = T.fbm(8, 6, 0.6, 1)
    a, b, z = T.worley(40, 40, 1)
    h = rng(0.6 * f + 0.4 * np.sqrt(np.clip(1 - a * a * 1.6, 0, 1)))
    ad = st(0.6, 0.85, T.fbm((8, 5), 6, 0.6, 7, "ridge"))
    col = lerp((0.09, 0.022, 0.020), (0.30, 0.095, 0.080), h)
    col = lerp(col, (0.10, 0.015, 0.03), 0.6 * ad)
    X.save("l_maul", T, col, h, 0.28 + 0.2 * (1 - h), size=0.5, depth=0.008)
    # Auge: Bernstein mit Schlitz. v = 1 ist die Blickrichtung
    T = X.Tile(512, 65)
    th = (1 - T.v) * PI
    al = 2 * PI * T.u
    x, y = th * np.cos(al), th * np.sin(al)
    fas = T.fbm((46, 2), 4, 0.6, 2, "ridge")
    q = th / 0.80
    pup = st(0.03, -0.02, np.abs(x) - 0.13 * np.sqrt(np.clip(1 - (y / 0.66) ** 2, 0, 1)))
    pup = np.where(np.abs(y) > 0.66, 0, pup)
    iris = st(1.02, 0.93, q)
    c = np.broadcast_to(np.array([0.20, 0.12, 0.07], F), (512, 512, 3))
    ic = lerp((1.0, 0.62, 0.10), (0.42, 0.06, 0.01), np.clip(q * 1.1 + 0.35 * fas, 0, 1))
    ic = lerp(ic, (0.02, 0.005, 0.0), st(0.8, 0.97, q))
    c = lerp(c, ic, iris)
    c = lerp(c, (0.002, 0.002, 0.002), pup)
    X.save(
        "l_auge",
        T,
        c,
        np.clip(0.5 + 0.1 * fas * iris, 0, 1),
        0.09,
        size=0.25,
        depth=0.002,
        ao=0,
        mask=iris * (1 - pup) * st(1.0, 0.3, q) * (0.45 + 0.55 * rng(fas)),
    )


def auf(P, t):
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    s /= s[-1]
    return np.array([np.interp(t, s, P[:, i]) for i in range(2)])


def flughaut():
    """Eine Fläche für den ganzen Flügel, u entlang der Spannweite, v nach hinten. Adern folgen den Fingern, Alpha
    schneidet Risse und Löcher"""
    NX, NY = 4096, 2048
    T = X.Tile(4096, 66)
    XX, ZZ = np.meshgrid(
        ((np.arange(NX) + 0.5) / NX * 13.4 + 0.3).astype(F), ((np.arange(NY) + 0.5) / NY * 8.4 + 2.9).astype(F)
    )
    f = lambda *a, **k: T.fbm(*a, **k)[::2]
    # Winkel um das Handgelenk: Adern strahlen aus und verzweigen sich nach außen
    wx, wz = XX + 0.35 * f(5, 5, 0.55, 1), ZZ + 0.35 * f(5, 5, 0.55, 2)
    an = np.arctan2(wx - 6.7, wz - 3.4)
    r = np.hypot(wx - 6.7, wz - 3.4)
    ader = np.zeros((NY, NX), F)
    for k, (n, s, a) in enumerate(((5, 0.050, 1.0), (13, 0.030, 0.8), (29, 0.017, 0.6), (61, 0.009, 0.42))):
        d = np.abs(np.modf(an * n / PI + 9.5 + 0.22 * f(4 + 3 * k, 4, 0.55, 20 + k))[0] - 0.5) * 2
        ader = np.maximum(ader, a * st(s * 9 / np.maximum(r, 0.8) * n / 6, 0, d) * st(0.3 * k, 0.3 * k + 1.2, r))
    a, b, _ = T.worley(26, 26, 3, 0.95)
    ader = np.maximum(ader, 0.45 * st(0.05, 0, (b - a))[::2] * st(0.0, 0.2, f(7, 4, seed=31)))
    fein = f(90, 4, 0.6, 5, "ridge")
    fal = f((40, 9), 5, 0.58, 6, "ridge")
    fleck = f(4, 6, 0.6, 7)
    F3_ = [np.array(FING[k])[:, [0, 2]] for k in range(4)] + [np.array([[0.6, 4.45], [3.35, 5.75], [6.75, 3.45]])]
    h = rng(0.45 * ader + 0.25 * fal + 0.10 * fein + 0.12 * fleck)
    col = lerp((0.034, 0.023, 0.020), (0.120, 0.070, 0.050), rng(fleck + 0.5 * fal))
    col = lerp(col, (0.035, 0.010, 0.009), 0.94 * np.clip(ader * 1.5, 0, 1))
    col = lerp(col, (0.040, 0.022, 0.018), 0.75 * st(0.05, 0.55, f(5, 6, 0.62, 15)))
    col = lerp(col, (0.045, 0.034, 0.028), 0.55 * st(0.0, 0.45, f(9, 6, 0.6, 12)))
    col = col * (0.85 + 0.25 * fein)[..., None]
    # An den Fingern und zum Arm hin ist die Haut dicker und fast schwarz, in der Mitte der Felder dünn und rötlich
    ab = np.full((NY, NX), 9.0, F)
    for P in F3_:
        for a_, b_ in zip(P[:-1], P[1:]):
            d_ = b_ - a_
            q_ = np.clip(((XX - a_[0]) * d_[0] + (ZZ - a_[1]) * d_[1]) / (d_ @ d_), 0, 1)
            ab = np.minimum(ab, np.hypot(XX - a_[0] - q_ * d_[0], ZZ - a_[1] - q_ * d_[1]))
    dick = st(0.75, 0.05, ab + 0.35 * f(8, 5, 0.6, 51))
    col = lerp(col, col * (0.42, 0.46, 0.52), dick)
    # Löcher, vor allem außen, und Risse von der Hinterkante herein: ausgefranst, der Rand dunkel vernarbt
    rs = np.random.default_rng(4)
    F3 = [np.array(FING[k])[:, [0, 2]] for k in range(4)]
    loch = np.full((NY, NX), 9.0, F)
    fr = 0.20 * f(26, 5, 0.62, 40) + 0.10 * f(90, 3, 0.6, 41)
    hand = np.array([6.7, 3.4])
    for _ in range(34):
        k = rs.integers(0, 4)
        t = rs.uniform(0.35, 0.97)
        q = rs.uniform(0.25, 0.75)
        p = auf(F3[k], t) * q + (auf(F3[k + 1], t) if k < 3 else np.array([0.8, 4.5 + 4 * t])) * (1 - q)
        o = p - hand
        w = np.arctan2(o[0], o[1]) + rs.normal(0, 0.12)
        L, B = rs.uniform(0.03, 0.20) * (1 + 3 * (t > 0.8)), rs.uniform(0.012, 0.06)
        u = (XX - p[0]) * np.sin(w) + (ZZ - p[1]) * np.cos(w)
        v_ = (XX - p[0]) * np.cos(w) - (ZZ - p[1]) * np.sin(w)
        loch = np.minimum(loch, np.sqrt((u / L) ** 2 + (v_ / B) ** 2) - 1)
    wu = 0.55 * f(9, 5, 0.6, 44) + 0.16 * f(34, 4, 0.6, 45)
    rs_b = rs.uniform(0.05, 0.17, 11)
    for i in range(11):
        k = i % 3
        q = rs.uniform(0.12, 0.88)
        a = auf(F3[k], 0.99) * q + auf(F3[k + 1], 0.99) * (1 - q)
        l = np.linalg.norm(hand - a)
        d = (hand - a) / l
        L = rs.uniform(0.5, 2.1) + l * 0.8 * q * (1 - q)
        u = (XX - a[0]) * d[0] + (ZZ - a[1]) * d[1]
        v_ = np.abs(-(XX - a[0]) * d[1] + (ZZ - a[1]) * d[0] + 0.10 * np.sin(u * 3 + k))
        loch = np.minimum(
            loch, np.where(u < L, (v_ - rs_b[i] * np.clip(1 - u / L, 0, 1) ** 1.2 * (1 + 2 * np.abs(wu))) / 0.05, 9)
        )
    m = loch + fr * 3
    al = st(-0.05, 0.12, m)
    narbe = st(1.6, 0.1, m)
    col = lerp(col, (0.030, 0.018, 0.014), 0.8 * narbe)
    h = np.clip(h + 0.25 * narbe, 0, 1)
    k = 0.022 / 3.27e-3 * 0.5
    gx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * k
    gy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * k
    l = 1 / np.sqrt(gx * gx + gy * gy + 1)
    to = lambda a: (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)
    for n, a in (
        ("base", X.srgb(col)),
        ("alpha", al),
        ("norm", np.stack([-gx * l * 0.5 + 0.5, -gy * l * 0.5 + 0.5, np.ones_like(l)], -1)),
        ("orm", np.stack([np.clip(0.75 + 0.3 * h, 0, 1), np.clip(0.46 + 0.2 * (1 - h), 0, 1), 0 * h], -1)),
        ("height", h),
    ):
        Image.fromarray(to(a)).save(os.path.join(X.OUT, f"l_flughaut_{n}.png"), compress_level=1)


if __name__ == "__main__":
    for a in sys.argv[1:] or ["koerper", "flughaut"]:
        globals()[a]()
