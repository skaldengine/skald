"""Alle Oberflächen von Skald/Winterwacht, komplett aus Mathematik erzeugt (keine Fotos, keine KI-Bilder).
Jeder Satz: Farbe, Höhe, Normale, Verdeckung/Rauheit/Metall, optional Maske. Alles kachelt nahtlos.
Aufruf: python art/textures.py [name ...]   (ohne Namen: alle)
"""

import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import leise
import sys, os, time
import numpy as np
from scipy.ndimage import gaussian_filter, map_coordinates
from scipy.spatial import cKDTree
from PIL import Image

OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "cache", "art", "textures")
F = np.float32


# ------------------------------------------------------------------ kachelbare Bausteine
class Tile:
    def __init__(s, n, seed):
        s.n = n
        s.seed = seed
        s.v, s.u = np.meshgrid((np.arange(n) + 0.5) / n, (np.arange(n) + 0.5) / n, indexing="ij")
        s.u = s.u.astype(F)
        s.v = s.v.astype(F)

    def perlin(s, fx, fy, seed, u=None, v=None):
        u = s.u if u is None else u
        v = s.v if v is None else v
        g = np.random.RandomState(s.seed * 977 + seed).uniform(0, 2 * np.pi, (fy, fx))
        gx, gy = np.cos(g).astype(F), np.sin(g).astype(F)
        x = u * fx
        y = v * fy
        x0 = np.floor(x)
        y0 = np.floor(y)
        dx = x - x0
        dy = y - y0
        x0 = x0.astype(np.int32)
        y0 = y0.astype(np.int32)
        w = lambda t: t * t * t * (t * (t * 6 - 15) + 10)
        wx = w(dx)
        wy = w(dy)
        r = 0
        for j in (0, 1):
            for i in (0, 1):
                a = (y0 + j) % fy
                b = (x0 + i) % fx
                r = r + (wx if i else 1 - wx) * (wy if j else 1 - wy) * (gx[a, b] * (dx - i) + gy[a, b] * (dy - j))
        return r * 1.55

    def fbm(s, f, oct=5, gain=0.5, seed=0, mode=None, u=None, v=None):
        fx, fy = f if isinstance(f, tuple) else (f, f)
        r = 0
        a = 1
        t = 0
        for o in range(oct):
            if max(fx, fy) > s.n / 2.5:
                break
            q = s.perlin(int(fx), int(fy), seed * 31 + o, u, v)
            if mode == "ridge":
                q = 1 - 2 * np.abs(q)
            elif mode == "billow":
                q = 2 * np.abs(q) - 0.5
            r = r + a * q
            t += a
            a *= gain
            fx *= 2
            fy *= 2
        return r / t

    def warp(s, f, amt, seed=0, oct=3):
        """verzerrte Koordinaten, weiterhin periodisch"""
        return (s.u + amt * s.fbm(f, oct, seed=seed + 501)) % 1, (s.v + amt * s.fbm(f, oct, seed=seed + 502)) % 1

    def worley(s, fx, fy=None, seed=0, jitter=1.0, u=None, v=None):
        """F1, F2 (in Zellgrößen), Zufallswert je Zelle"""
        fy = fy or fx
        r = np.random.RandomState(s.seed * 131 + seed)
        u = s.u if u is None else u
        v = s.v if v is None else v
        j, i = np.meshgrid(np.arange(fy), np.arange(fx), indexing="ij")
        p = np.stack(
            [
                (i.ravel() + 0.5 + (r.rand(fx * fy) - 0.5) * jitter) % fx,
                (j.ravel() + 0.5 + (r.rand(fx * fy) - 0.5) * jitter) % fy,
            ],
            1,
        )
        q = np.stack([(u * fx).ravel() % fx, (v * fy).ravel() % fy], 1)
        d, k = cKDTree(p, boxsize=[fx + 1e-6, fy + 1e-6]).query(q, 2, workers=4)
        return (
            d[:, 0].reshape(s.n, s.n).astype(F),
            d[:, 1].reshape(s.n, s.n).astype(F),
            r.rand(fx * fy)[k[:, 0]].reshape(s.n, s.n).astype(F),
        )

    def facetten(s, fx, fy, seed, kipp=1.0, u=None, v=None):
        """Bruchflächen: jede Zelle ist eine eigene schräge Ebene. Gibt Höhe, Rand (0 = Kante), Zufall"""
        r = np.random.RandomState(s.seed * 313 + seed)
        u = s.u if u is None else u
        v = s.v if v is None else v
        j, i = np.meshgrid(np.arange(fy), np.arange(fx), indexing="ij")
        p = np.stack([(i.ravel() + r.rand(fx * fy)) % fx, (j.ravel() + r.rand(fx * fy)) % fy], 1)
        q = np.stack([(u * fx).ravel() % fx, (v * fy).ravel() % fy], 1)
        d, k = cKDTree(p, boxsize=[fx + 1e-6, fy + 1e-6]).query(q, 2, workers=4)
        o = q - p[k[:, 0]]
        o[:, 0] -= fx * np.round(o[:, 0] / fx)
        o[:, 1] -= fy * np.round(o[:, 1] / fy)
        g = r.normal(size=(fx * fy, 2)) * kipp
        c = r.rand(fx * fy)
        sh = (s.n, s.n)
        return (
            ((g[k[:, 0]] * o).sum(1) + c[k[:, 0]]).reshape(sh).astype(F),
            (d[:, 1] - d[:, 0]).reshape(sh).astype(F),
            c[k[:, 0]].reshape(sh).astype(F),
        )

    def blur(s, a, r):
        return gaussian_filter(a, r * s.n / 2048, mode="wrap")

    def scratches(s, count, length, width, seed=0, angle=None, spread=3.2):
        """feine Kratzer als Linien mit weichem Rand"""
        r = np.random.RandomState(s.seed * 17 + seed)
        a = np.zeros((s.n, s.n), F)
        for _ in range(count):
            L = length * r.uniform(0.3, 1.4) * s.n
            th = (angle if angle is not None else 0) + r.uniform(-spread, spread) / 2
            m = int(L * 1.5) + 2
            t = np.linspace(0, 1, m)
            bend = r.normal() * 0.12
            x = r.uniform(0, s.n) + np.cos(th + bend * t) * L * t
            y = r.uniform(0, s.n) + np.sin(th + bend * t) * L * t
            amp = np.sin(t * np.pi) ** 0.6 * r.uniform(0.25, 1)
            a[y.astype(int) % s.n, x.astype(int) % s.n] = np.maximum(a[y.astype(int) % s.n, x.astype(int) % s.n], amp)
        return np.clip(gaussian_filter(a, width * s.n / 2048, mode="wrap") * width * 2.6, 0, 1)


def st(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def lerp(a, b, t):
    a = np.asarray(a, F)
    b = np.asarray(b, F)
    t = np.asarray(t, F)
    if a.ndim == 1 or b.ndim == 1 or a.ndim == 3:
        t = t[..., None]
    return a + (b - a) * t


def rng01(a):
    lo, hi = np.percentile(a, [0.2, 99.8])
    return np.clip((a - lo) / (hi - lo), 0, 1).astype(F)


def srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


def save(name, T, col, h, rough, metal=0.0, size=1.0, depth=0.01, ao=1.0, mask=None, extra_n=None):
    """h: 0..1, depth: Höhenunterschied in Metern bei Kachelgröße `size`"""
    n = T.n
    h = np.broadcast_to(h, (n, n)).astype(F)
    k = depth / size * n / 2
    gx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * k
    gy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * k
    nx, ny = -gx, -gy
    if extra_n is not None:
        nx = nx + extra_n[0]
        ny = ny + extra_n[1]
    l = 1 / np.sqrt(nx * nx + ny * ny + 1)
    nx, ny = nx * l, ny * l
    # Verdeckung aus der Höhe auf mehreren Größen
    occ = 0
    for r, w in ((3, 0.8), (10, 0.9), (32, 0.8), (90, 0.5)):
        occ = occ + w * np.clip((T.blur(h, r) - h) * depth / size * 2048 / (r * 1.6), 0, 1)
    occ = np.clip(1 - occ * 0.75 * ao, 0.12, 1)
    os.makedirs(OUT, exist_ok=True)
    P = lambda s: os.path.join(OUT, f"{name}_{s}.png")
    to8 = lambda a: (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)
    full = lambda a: np.broadcast_to(np.asarray(a, F), (n, n))
    dith = np.random.RandomState(1).uniform(-0.5, 0.5, (n, n, 1)) / 255
    Image.fromarray(to8(srgb(np.broadcast_to(col, (n, n, 3))) + dith)).save(P("base"), compress_level=1)
    Image.fromarray(to8(np.stack([nx * 0.5 + 0.5, ny * 0.5 + 0.5, np.ones_like(nx)], -1))).save(
        P("norm"), compress_level=1
    )
    Image.fromarray(to8(np.stack([occ, full(rough), full(metal)], -1))).save(P("orm"), compress_level=1)
    Image.fromarray(to8(h)).save(P("height"), compress_level=1)
    if mask is not None:
        Image.fromarray(to8(full(mask))).save(P("mask"), compress_level=1)


# ------------------------------------------------------------------ Schnee und Boden
def snow_fresh():
    T = Tile(4096, 1)
    big = T.fbm(3, 4, seed=1)
    drift = T.fbm((5, 9), 4, 0.45, 2, "billow")
    clump = T.fbm(24, 5, 0.55, 3, "billow")
    f1, f2, c = T.worley(260, seed=4)
    g1, g2, gc = T.worley(700, seed=5)
    grain = (1 - np.clip(f1 * 1.5, 0, 1)) * (0.4 + 0.6 * c)
    fine = 1 - np.clip(g1 * 1.4, 0, 1)
    pits = st(0.18, 0.5, T.fbm(60, 4, 0.55, 7))
    h = rng01(0.55 * big + 0.28 * drift + 0.20 * clump + 0.055 * grain + 0.02 * fine - 0.06 * pits)
    col = lerp((0.80, 0.86, 0.94), (0.93, 0.95, 0.98), rng01(clump + 0.6 * big))
    col = lerp(col, (0.70, 0.79, 0.90), 0.45 * pits)
    col = lerp(col, (0.97, 0.98, 1.0), 0.4 * grain)
    # Maske: einzelne spiegelnde Eiskristalle für das Glitzern
    save(
        "snow_fresh",
        T,
        col,
        h,
        0.58 + 0.18 * fine - 0.10 * grain,
        size=2.0,
        depth=0.055,
        ao=0.55,
        mask=(gc > 0.93) * fine,
    )


def snow_packed():
    """festgetretener Schnee: überlagerte Mulden, Krümel, vereiste Stellen"""
    T = Tile(2048, 2)
    u, v = T.warp(5, 0.05)
    soft = T.fbm(6, 5, 0.52, 3)
    f1, _, c = T.worley(9, seed=1, u=u, v=v)
    dent = st(0.75, 0.15, f1) * (0.35 + 0.65 * c)
    chunk = T.fbm(16, 6, 0.58, 3, "billow", u, v)
    k1, _, kc = T.worley(46, seed=6, u=u, v=v)
    crumb = st(0.42, 0.12, k1) * (kc > 0.72)
    g1, _, gc = T.worley(300, seed=5)
    grain = 1 - np.clip(g1 * 1.4, 0, 1)
    h = rng01(0.55 * soft - 0.42 * dent + 0.26 * chunk + 0.30 * crumb + 0.05 * grain)
    ice = st(0.05, 0.35, T.fbm(5, 5, 0.6, 12)) * dent
    col = lerp((0.66, 0.75, 0.86), (0.89, 0.93, 0.97), rng01(h + 0.25 * chunk))
    col = lerp(col, (0.50, 0.63, 0.76), ice * 0.5)
    dirt = st(0.10, 0.5, T.fbm(9, 6, 0.65, 20))
    col = lerp(col, (0.45, 0.40, 0.35), dirt * 0.14)
    save(
        "snow_packed",
        T,
        col,
        h,
        0.60 - 0.30 * ice + 0.1 * grain,
        size=1.5,
        depth=0.05,
        ao=0.6,
        mask=(gc > 0.95) * grain,
    )


def soil():
    """Aufgetaute Erde: Klumpen, Kiesel in vielen Größen, nasse Mulden, Nadeln, Halme"""
    T = Tile(4096, 3)
    u, v = T.warp(5, 0.05)
    kl, e, c = T.facetten(20, 20, 1, 0.7, u, v)
    klump = T.fbm(13, 7, 0.62, 2, "billow", u, v)
    fein = T.fbm(90, 5, 0.62, 5, "billow")
    stein = np.zeros((T.n, T.n), F)
    sc = stein.copy()
    for n, w, q in ((17, 0.80, 0.42), (41, 0.70, 0.40), (95, 0.62, 0.38)):
        f1, _, k = T.worley(n, seed=n, u=u, v=v)
        m = np.sqrt(np.clip(1 - ((f1 + 0.06 * T.fbm(n * 3, 3, seed=n + 1)) / q) ** 2, 0, 1)) * (k > w)
        s = m * 17 / n * 1.15
        sc = np.where(s > stein, k * 7 % 1, sc)
        stein = np.maximum(stein, s)
    da = st(0.02, 0.10, stein)
    h = rng01(0.50 * klump + 0.16 * T.blur(kl, 3) + 0.10 * fein + 0.85 * stein + 0.35 * T.fbm(3, 4, seed=8))
    nass = st(0.52, 0.30, h) * (1 - da)
    col = lerp((0.034, 0.022, 0.014), (0.150, 0.102, 0.066), rng01(klump + 0.5 * fein + 0.2 * c))
    col = lerp(col, lerp((0.075, 0.072, 0.070), (0.27, 0.25, 0.225), sc), da * 0.95)
    col = col * (1 - 0.55 * nass[..., None])
    n1 = T.scratches(2600, 0.016, 1.0, 5)
    n2 = T.scratches(700, 0.045, 1.0, 6)
    col = lerp(col, (0.20, 0.105, 0.038), n1)
    col = lerp(col, (0.36, 0.29, 0.15), n2)
    h = np.clip(h + 0.05 * n1 + 0.08 * n2, 0, 1)
    save("soil", T, col, h, 0.88 - 0.50 * nass, size=1.5, depth=0.075)


def ash():
    T = Tile(2048, 4)
    u, v = T.warp(7, 0.05)
    f1, f2, c = T.worley(18, seed=1, u=u, v=v)
    coal = st(0.55, 0.40, f1) * (c > 0.42)
    q1, q2, qc = T.worley(64, seed=6)
    crack = st(0.12, 0, q2 - q1)
    fluff = T.fbm(14, 6, 0.6, 3, "billow")
    h = rng01(
        0.4 * fluff
        + 0.9 * coal * np.sqrt(np.clip(1 - f1 * 1.2, 0, 1))
        - 0.14 * crack * coal
        + 0.05 * T.fbm(200, 3, seed=9)
    )
    col = lerp((0.14, 0.135, 0.13), (0.42, 0.41, 0.395), rng01(fluff))
    col = lerp(col, lerp((0.006, 0.006, 0.007), (0.045, 0.042, 0.040), qc), coal)
    col = lerp(col, (0.33, 0.32, 0.31), coal * st(0.35, 0.6, T.fbm(30, 5, 0.6, 13)) * 0.7)
    glow = coal * crack * st(0.0, 0.35, T.fbm(4, 4, 0.55, 17))
    save("ash", T, col, h, 0.88 - 0.25 * coal, size=1.0, depth=0.05, mask=glow)


# ------------------------------------------------------------------ Stein, Eis
def rock():
    """Gebrochener Fels: schräge Bruchflächen in drei Größen, Schichtung, wenige Risse, Flechten in Mulden"""
    T = Tile(4096, 5)
    u, v = T.warp(3, 0.10, 0, 5)
    a, ea, ca = T.facetten(4, 6, 1, 0.9, u, v)
    u2, v2 = T.warp(9, 0.022, 3, 4)
    b, eb, cb = T.facetten(11, 19, 2, 0.9, u2, v2)
    c, ec, cc = T.facetten(34, 60, 3, 0.9, *T.warp(24, 0.008, 5, 4))
    lay = T.fbm((2, 22), 6, 0.58, 3, "ridge", u, v)
    korn = T.fbm(40, 6, 0.66, 4)
    grob = T.fbm(5, 8, 0.55, 6)
    riss = st(0.05, 0, np.abs(T.fbm(4, 6, 0.55, 10, u=u, v=v))) * st(0.0, 0.3, T.fbm(3, 3, seed=21))
    kante = 0.5 * st(0.10, 0, ea) + 0.35 * st(0.12, 0, eb)
    h = rng01(
        0.95 * T.blur(a, 2)
        + 0.42 * T.blur(b, 1)
        + 0.13 * c
        + 0.30 * lay
        + 0.55 * grob
        + 0.085 * korn
        - 0.55 * riss
        - 0.10 * kante
    )
    hohl = np.clip((T.blur(h, 60) - h) * 7, 0, 1)
    grat = np.clip((h - T.blur(h, 14)) * 16, 0, 1)
    col = lerp(
        (0.062, 0.062, 0.066),
        (0.215, 0.203, 0.188),
        rng01(0.55 * ca + 0.35 * cb + 0.25 * cc + 0.8 * grob + 0.35 * lay + 0.25 * korn),
    )
    col = lerp(col, (0.175, 0.118, 0.070), 0.62 * st(0.02, 0.42, T.fbm(4, 7, 0.62, 9) + 0.25 * lay))
    col = lerp(col, (0.040, 0.040, 0.046), 0.75 * hohl)
    col = lerp(col, (0.36, 0.345, 0.32), 0.55 * grat)
    col = lerp(col, (0.012, 0.012, 0.014), 0.85 * riss)
    quarz = st(0.014, 0.0, np.abs(T.fbm((3, 5), 6, 0.6, 12, u=u, v=v)))
    col = lerp(col, (0.50, 0.48, 0.45), quarz * 0.6)
    li = st(0.10, 0.26, T.fbm(10, 8, 0.74, 11)) * st(0.0, 0.22, T.fbm(3, 4, seed=13))
    col = lerp(col, lerp((0.10, 0.115, 0.055), (0.30, 0.29, 0.17), rng01(T.fbm(70, 4, seed=14))), li * 0.7)
    save("rock", T, col, h, np.clip(0.84 - 0.22 * quarz + 0.08 * li - 0.14 * grat, 0.3, 1), size=2.0, depth=0.17)


def granit():
    """verwitterter Granit: Korn aus Quarz, Feldspat und Glimmer, Abplatzungen, wenige Risse, Flechten"""
    T = Tile(4096, 31)
    u, v = T.warp(3, 0.05)
    big = T.fbm(3, 6, 0.58, 1)
    mid = T.fbm(9, 7, 0.58, 2, "billow", u, v)
    scal = T.fbm((4, 11), 7, 0.56, 3, "ridge", u, v)
    pit = T.fbm(64, 6, 0.62, 4)
    f1, f2, c = T.worley(13, seed=1, u=(u + 0.03 * T.fbm(20, 4, seed=40)) % 1, v=(v + 0.03 * T.fbm(20, 4, seed=41)) % 1)
    spall = (c > 0.60) * st(0.62, 0.50, f1 + 0.12 * T.fbm(30, 5, seed=42))
    p1, _, pc = T.worley(110, seed=2)
    hole = st(0.36, 0.10, p1) * (pc > 0.80)
    ln_ = np.abs(T.fbm(3, 7, 0.55, 10, u=u, v=v))
    gate = st(-0.02, 0.22, T.fbm(4, 3, seed=11))
    crack = st(0.011, 0.001, ln_) * gate
    hair = st(0.010, 0.0, np.abs(T.fbm(8, 6, 0.58, 12, u=u, v=v))) * st(0.05, 0.3, T.fbm(5, 3, seed=13))
    k1, k2, kc = T.worley(430, seed=6)
    g1, g2, gc = T.worley(230, seed=7)
    q = st(0.0, 0.30, k2 - k1)
    h = rng01(
        0.40 * big
        + 0.36 * mid
        + 0.22 * scal
        + 0.13 * pit
        - 0.30 * spall * (0.6 + 0.4 * mid)
        - 0.55 * crack
        - 0.10 * hair
        - 0.22 * hole
        + 0.035 * (kc - 0.5)
        + 0.03 * (gc - 0.5)
    )
    col = lerp((0.075, 0.078, 0.086), (0.250, 0.246, 0.238), rng01(big + 0.8 * mid + 0.6 * pit))
    gr = lerp((0.055, 0.055, 0.060), (0.50, 0.49, 0.47), kc**1.6)
    col = lerp(col, gr, 0.34 * q * (0.4 + 0.6 * st(0.2, 0.8, rng01(mid))))
    col = lerp(col, (0.30, 0.245, 0.205), 0.30 * (gc > 0.72) * st(0.0, 0.3, g2 - g1))
    col = lerp(col, (0.31, 0.30, 0.285), 0.45 * spall)
    rust = st(0.12, 0.5, T.fbm((6, 3), 6, 0.62, 20))
    col = lerp(col, (0.150, 0.098, 0.058), 0.30 * rust)
    streak = st(0.05, 0.45, T.fbm((26, 3), 5, 0.6, 21))
    col = lerp(col, (0.050, 0.052, 0.056), 0.38 * streak)
    col = lerp(col, (0.020, 0.020, 0.022), 0.85 * crack + 0.4 * hair + 0.55 * hole)
    # Flechten: runde, vom Rand her wachsende Rosetten in zwei Arten
    li = 0
    for n, sd, thr, a, b in (
        (9, 50, 0.86, (0.17, 0.19, 0.145), (0.33, 0.35, 0.28)),
        (26, 51, 0.955, (0.20, 0.105, 0.022), (0.36, 0.20, 0.045)),
        (22, 52, 0.86, (0.20, 0.21, 0.185), (0.38, 0.39, 0.355)),
    ):
        r1, _, rc = T.worley(
            n,
            seed=sd,
            u=(u + 0.55 / n * T.fbm(2 * n, 6, 0.68, sd + 20)) % 1,
            v=(v + 0.55 / n * T.fbm(2 * n, 6, 0.68, sd + 21)) % 1,
        )
        R = 0.14 + 0.34 * np.modf(rc * 17.3)[0]
        ring = r1 / R
        tex = rng01(T.fbm(170, 4, 0.7, sd + 23, "billow") + 0.5 * T.fbm(60, 5, 0.65, sd + 24))
        m = (rc > thr) * st(1.05, 0.80, ring + 0.35 * (tex - 0.5))
        m = m * st(0.18, 0.52, tex * 0.75 + 0.45 * st(0.15, 0.9, ring))
        col = lerp(col, lerp(a, b, np.clip(ring * 0.55 + tex * 0.5, 0, 1)), m * 0.78)
        li = np.maximum(li, m)
        h = h + 0.030 * m * (tex - 0.1)
    col = col * (0.62 + 0.62 * rng01(h))[..., None]
    save(
        "granit",
        T,
        col,
        np.clip(h, 0, 1),
        np.clip(0.80 + 0.10 * li - 0.16 * q * (kc > 0.8) + 0.06 * pit - 0.12 * streak, 0.3, 1),
        size=2.0,
        depth=0.10,
    )


def rost():
    """altes Eisen: Schmiedehaut, Rostblüten, tiefe Narben"""
    T = Tile(2048, 33)
    u, v = T.warp(6, 0.04)
    big = T.fbm(4, 6, 0.6, 1)
    r = st(-0.15, 0.30, T.fbm(7, 7, 0.66, 2, u=u, v=v))
    f1, _, c = T.worley(70, seed=3, u=u, v=v)
    scar = st(0.45, 0.1, f1) * (c > 0.62) * r
    fl = T.fbm(40, 6, 0.64, 4, "billow")
    g1, _, gc = T.worley(300, seed=5)
    h = rng01(0.4 * big + 0.45 * r * fl - 0.55 * scar + 0.05 * gc)
    col = lerp((0.060, 0.058, 0.058), (0.150, 0.148, 0.150), rng01(fl + big))
    rc = lerp((0.070, 0.022, 0.009), (0.310, 0.112, 0.030), rng01(fl + 0.7 * big + 0.5 * gc))
    col = lerp(col, rc, r)
    col = lerp(col, (0.028, 0.012, 0.008), 0.8 * scar)
    save(
        "rost",
        T,
        col,
        h,
        np.clip(0.46 + 0.42 * r + 0.1 * fl, 0, 1),
        metal=np.clip(1 - r * 1.1, 0, 1),
        size=0.5,
        depth=0.010,
    )


def cloth_banner():
    cloth("cloth_banner", 34, (0.030, 0.006, 0.007), (0.175, 0.022, 0.024), 170)


def ruin():
    """behauene, verwitterte Steinquader mit Fugen und eingeritzten Bändern"""
    T = Tile(4096, 6)
    rows = 6
    y = T.v * rows
    r = np.floor(y).astype(int)
    fy = y - r
    rs = np.random.RandomState(5)
    edges = [np.sort((np.arange(3) + rs.uniform(-0.17, 0.17, 3) + 0.5 * (i % 2) / 1.0) / 3 % 1) for i in range(rows)]
    wu = T.u + 0.006 * T.fbm(9, 4, seed=1)
    wy = fy + 0.05 * T.fbm(8, 4, seed=2)
    dx = np.ones_like(T.u)
    bid = np.zeros_like(T.u)
    for i in range(rows):
        m = r == i
        uu = wu[m] % 1
        e = edges[i]
        d = np.min(np.abs((uu[:, None] - e[None] + 0.5) % 1 - 0.5), 1)
        dx[m] = d * rows
        bid[m] = (np.searchsorted(e, uu) % 3) * 0.31 + i * 0.173
    dist = np.minimum(dx, np.minimum(wy, 1 - wy))
    bid = np.modf(np.sin(bid * 91.7) * 437.5)[0] * 0.5 + 0.5
    joint = st(0.045, 0.012, dist)
    bev = st(0.0, 0.11, dist)
    pit = T.fbm(30, 7, 0.64, 3)
    tool = T.fbm((90, 24), 4, 0.55, 4, "ridge")
    dmg = st(0.12, 0.42, T.fbm(6, 7, 0.62, 6) + 0.5 * (1 - bev))
    g1, g2, gc = T.worley(26, seed=7)
    chip = st(0, 0.1, g2 - g1) * (0.5 + 0.5 * gc)
    h = np.clip(
        0.30 + 0.42 * bev + 0.10 * (bid - 0.5) + 0.09 * pit + 0.035 * tool - dmg * (0.20 + 0.12 * chip) - 0.18 * joint,
        0,
        1,
    )
    big = T.fbm(3, 5, 0.6, 8)
    col = lerp((0.105, 0.100, 0.098), (0.265, 0.250, 0.230), rng01(pit + 0.8 * big + 0.9 * bid))
    col = lerp(col, (0.20, 0.165, 0.125), 0.4 * st(0.1, 0.5, T.fbm(4, 5, 0.6, 9)))
    col = lerp(col, (0.035, 0.032, 0.032), 0.85 * joint + 0.25 * dmg)
    streak = st(0.1, 0.5, T.fbm((28, 3), 5, 0.6, 21))
    col = lerp(col, (0.055, 0.056, 0.058), 0.45 * streak)
    li = st(0.17, 0.28, T.fbm(9, 8, 0.7, 11))
    col = lerp(col, (0.20, 0.22, 0.11), li * 0.6)
    moss = joint * st(-0.1, 0.2, T.fbm(7, 5, seed=30))
    col = lerp(col, (0.045, 0.065, 0.022), moss * 0.8)
    save("ruin", T, col, h, np.clip(0.84 - 0.10 * streak + 0.05 * li, 0, 1), size=3.0, depth=0.10)


def ice():
    T = Tile(2048, 7)
    u, v = T.warp(3, 0.10)
    f1, f2, c = T.worley(4, seed=1, u=u, v=v)
    cr = st(0.035, 0.0, f2 - f1)
    g1, g2, _ = T.worley(9, seed=2, u=u, v=v)
    cr2 = st(0.022, 0, g2 - g1) * st(-0.1, 0.3, T.fbm(3, 3, seed=3))
    cloud = st(-0.2, 0.5, T.fbm(5, 6, 0.6, 4))
    b1, _, bc = T.worley(90, seed=5)
    bub = st(0.30, 0.12, b1) * (bc > 0.82) * cloud
    frost = st(0.10, 0.42, T.fbm(7, 7, 0.66, 6))
    h = rng01(0.4 * T.fbm(4, 4, seed=8) - 0.45 * cr - 0.2 * cr2 + 0.12 * frost + 0.05 * c)
    col = lerp((0.035, 0.120, 0.190), (0.22, 0.42, 0.54), cloud)
    col = lerp(col, (0.70, 0.84, 0.92), np.clip(cr * 0.85 + cr2 * 0.6 + bub * 0.7, 0, 1))
    col = lerp(col, (0.86, 0.91, 0.96), frost * 0.75)
    save("ice", T, col, h, np.clip(0.07 + 0.55 * frost + 0.25 * cr, 0, 1), size=1.5, depth=0.02, ao=0.4, mask=1 - frost)


# ------------------------------------------------------------------ Holz
def bark():
    T = Tile(4096, 8)
    u, v = T.warp(5, 0.035)
    f1, f2, c = T.worley(15, 5, seed=1, u=u, v=v)
    e = f2 - f1
    plate = st(0.02, 0.26, e)
    g1, g2, gc = T.worley(44, 18, seed=2, u=u, v=v)
    flake = st(0, 0.16, g2 - g1)
    fib = T.fbm((160, 14), 5, 0.6, 3, "ridge", u, v)
    n = T.fbm(20, 7, 0.62, 4)
    h = rng01(0.70 * plate * (0.62 + 0.38 * c) + 0.12 * plate * flake * (0.5 + 0.5 * gc) + 0.08 * fib + 0.09 * n)
    col = lerp((0.045, 0.026, 0.016), (0.200, 0.130, 0.084), rng01(n + 0.6 * fib))
    col = lerp(col, (0.27, 0.205, 0.150), 0.55 * plate * gc * flake)
    col = lerp(col, (0.012, 0.007, 0.005), st(0.32, 0.02, h))
    li = st(0.10, 0.22, T.fbm(10, 8, 0.7, 9)) * plate
    col = lerp(col, (0.24, 0.27, 0.185), 0.7 * li)
    save("bark", T, col, h, np.clip(0.88 - 0.12 * plate * gc + 0.05 * li, 0, 1), size=0.7, depth=0.028)


def wood():
    """gespaltenes Holz, Faser entlang V"""
    T = Tile(2048, 9)
    u, v = T.warp((3, 2), 0.035)
    ring = T.fbm((14, 1), 5, 0.62, 1, None, u, v)
    fib = T.fbm((240, 5), 4, 0.62, 2, "ridge", u, v)
    fine = T.fbm((420, 16), 2, 0.6, 3)
    sp = st(0.40, 0.75, T.fbm((60, 3), 4, 0.6, 4, "ridge", u, v))
    line = np.sin((u * 26 + ring * 5) * 2 * np.pi) * 0.5 + 0.5
    h = rng01(0.45 * fib + 0.35 * ring + 0.15 * fine - 0.55 * sp + 0.15 * line)
    col = lerp((0.205, 0.115, 0.055), (0.520, 0.355, 0.205), rng01(0.8 * ring + 0.35 * fib + 0.5 * line))
    col = lerp(col, (0.095, 0.052, 0.026), sp * 0.75)
    grey = st(0.0, 0.5, T.fbm((8, 3), 5, 0.6, 8))
    col = lerp(col, (0.26, 0.235, 0.205), grey * 0.45)
    save("wood", T, col, h, np.clip(0.72 + 0.1 * fine - 0.08 * line, 0, 1), size=0.5, depth=0.006)


def wood_end():
    """Stirnholz: Jahresringe um die Bildmitte (nicht kachelnd)"""
    T = Tile(2048, 10)
    x = T.u - 0.5
    y = T.v - 0.5
    th = np.arctan2(y, x)
    r = np.hypot(x, y) * (1 + 0.05 * T.fbm(3, 4, seed=1) + 0.02 * np.sin(3 * th + 1))
    k = r * 62 + 1.1 * T.fbm(5, 4, seed=2)
    ring = np.modf(k)[0]
    late = st(0.35, 0.98, ring) * st(1.0, 0.97, ring)
    var = np.random.RandomState(3).uniform(0.4, 1, 90)[np.clip(k.astype(int), 0, 89)]
    ray = np.clip(T.fbm(260, 2, seed=4), -1, 1)
    crack = 0 * x
    rs = np.random.RandomState(6)
    for i in range(9):
        a = rs.uniform(-np.pi, np.pi)
        L = rs.uniform(0.15, 0.46)
        d = np.abs(np.angle(np.exp(1j * (th - a - 0.35 * np.sin(r * 9 + i) * 0.4)))) * r
        crack = np.maximum(crack, st(0.0045 * (1.2 - r / L), 0.001, d) * st(L, L * 0.8, r) * st(0.02, 0.06, r))
    saw = T.fbm((6, 300), 3, 0.6, 7)
    col = lerp((0.58, 0.41, 0.245), (0.27, 0.155, 0.075), late * var)
    col = lerp(col, (0.185, 0.090, 0.045), st(0.075, 0.02, r))
    col = lerp(col, (0.14, 0.10, 0.075), 0.55 * st(0.05, 0.5, T.fbm(6, 6, 0.65, 9)))
    col = lerp(col, (0.012, 0.008, 0.006), crack)
    h = rng01(0.6 - 0.16 * late + 0.10 * ray + 0.12 * saw - 0.9 * crack)
    save("wood_end", T, col, h, 0.80, size=0.3, depth=0.006)


# ------------------------------------------------------------------ Metall, Stoff, Leder
def gold():
    T = Tile(2048, 11)
    ham = T.worley(26, seed=1)[0]
    d = T.fbm(5, 6, 0.6, 2)
    fine = T.scratches(2600, 0.05, 1.0, 3)
    deep = T.scratches(120, 0.10, 1.7, 4)
    pit = st(0.26, 0.5, T.fbm(80, 4, 0.6, 5))
    tar = st(0.05, 0.45, d + 0.25 * T.fbm(30, 5, 0.6, 7))
    h = np.clip(0.62 + 0.22 * ham * ham - 0.20 * deep - 0.05 * fine - 0.16 * pit, 0, 1)
    col = lerp((0.90, 0.585, 0.205), (0.98, 0.72, 0.34), rng01(d))
    col = lerp(col, (0.42, 0.235, 0.075), tar * 0.55)
    col = lerp(col, (0.12, 0.065, 0.025), pit * 0.6)
    save(
        "gold",
        T,
        col,
        h,
        np.clip(0.17 + 0.12 * fine + 0.24 * tar + 0.3 * pit + 0.1 * deep, 0, 1),
        1 - 0.25 * pit,
        size=0.25,
        depth=0.0022,
        ao=0.6,
    )


def steel():
    """geschliffene Klinge, Schliff entlang U"""
    T = Tile(2048, 12)
    br = T.fbm((6, 380), 3, 0.65, 1)
    br2 = T.fbm((3, 90), 3, 0.6, 2)
    sc = T.scratches(500, 0.12, 1.0, 3, 0.0, 0.5)
    dm = np.sin((T.v * 9 + 1.1 * T.fbm(4, 5, 0.55, 5) + 0.6 * T.fbm((2, 8), 3, seed=6)) * 2 * np.pi) * 0.5 + 0.5
    stain = st(0.15, 0.5, T.fbm(6, 6, 0.62, 7))
    h = np.clip(0.6 + 0.10 * br + 0.05 * br2 - 0.3 * sc + 0.05 * dm, 0, 1)
    col = lerp((0.52, 0.535, 0.56), (0.70, 0.715, 0.735), dm * 0.6 + 0.4 * rng01(br2))
    col = lerp(col, (0.33, 0.33, 0.335), stain * 0.25)
    save(
        "steel",
        T,
        col,
        h,
        np.clip(0.16 + 0.05 * br + 0.10 * dm + 0.18 * sc + 0.16 * stain, 0.05, 1),
        1.0,
        size=0.25,
        depth=0.0008,
        ao=0.2,
    )


def iron():
    """dunkles, geschmiedetes Rüstungseisen mit Rost und Schrammen"""
    T = Tile(4096, 13)
    u, v = T.warp(6, 0.02)
    ham, _, hc = T.worley(20, seed=1, u=u, v=v)
    ham = np.clip(ham, 0, 1)
    f = T.fbm(20, 8, 0.6, 2)
    rust = st(0.10, 0.42, T.fbm(5, 8, 0.66, 3) + 0.10 * ham)
    pit = st(0.20, 0.5, T.fbm(70, 5, 0.62, 4)) * (0.35 + 0.65 * rust)
    deep = T.scratches(260, 0.09, 2.0, 5)
    fine = T.scratches(3500, 0.04, 1.0, 6)
    edge = st(0.55, 0.8, T.fbm(9, 5, seed=9))
    h = np.clip(0.55 + 0.28 * ham**2 + 0.05 * f - 0.22 * deep - 0.22 * pit + 0.05 * rust, 0, 1)
    col = lerp((0.085, 0.090, 0.098), (0.200, 0.205, 0.215), rng01(f + 0.3 * hc))
    col = lerp(col, (0.46, 0.47, 0.49), np.clip(deep * 0.8 + fine * 0.35, 0, 1))
    rc = lerp((0.085, 0.030, 0.012), (0.300, 0.120, 0.045), T.fbm(40, 5, 0.6, 12) * 0.5 + 0.5)
    col = lerp(col, rc, rust * 0.62)
    col = lerp(col, (0.02, 0.016, 0.014), pit * 0.6)
    save(
        "iron",
        T,
        col,
        h,
        np.clip(0.36 + 0.34 * rust + 0.2 * pit - 0.10 * deep + 0.06 * f - 0.08 * edge, 0.1, 1),
        np.clip(1 - 0.8 * rust - 0.3 * pit, 0, 1),
        size=0.8,
        depth=0.007,
    )


def enamel():
    T = Tile(2048, 14)
    cl = T.fbm(7, 6, 0.6, 1)
    sw = T.fbm(3, 5, 0.55, 2)
    sp, _, sc = T.worley(150, seed=3)
    fl = st(0.25, 0.1, sp) * (sc > 0.8)
    cr1, cr2, _ = T.worley(12, seed=5)
    crack = st(0.015, 0, cr2 - cr1) * st(0, 0.3, T.fbm(4, 4, seed=7))
    h = np.clip(0.6 + 0.12 * sw - 0.35 * crack, 0, 1)
    col = lerp((0.006, 0.018, 0.120), (0.018, 0.085, 0.400), rng01(cl + 0.5 * sw))
    col = lerp(col, (0.32, 0.42, 0.62), fl * 0.35)
    col = lerp(col, (0.01, 0.01, 0.02), crack)
    save(
        "enamel", T, col, h, np.clip(0.10 + 0.08 * rng01(cl) + 0.4 * crack, 0, 1), 0.0, size=0.12, depth=0.0006, ao=0.3
    )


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


def chain():
    """Kettenhemd: verschränkte Ringe mit echter Tiefe"""
    T = Tile(2048, 20)
    k = 18
    H = np.zeros((T.n, T.n), F)
    tone = np.zeros_like(H)
    rs = np.random.RandomState(4)
    for row in range(2):
        for tilt in (1,):
            x = T.u * k + (0.5 * row)
            y = T.v * k * 1.15 // 1 * 0 + T.v * 21 - 0.5 * row
            ix, iy = np.floor(x), np.floor(y)
            for ox in (-1, 0, 1):
                for oy in (-1, 0, 1):
                    cx, cy = ix + ox + 0.5, iy + oy + 0.5
                    dx, dy = x - cx, y - cy
                    r = np.hypot(dx, dy)
                    q = np.clip(1 - ((r - 0.56) / 0.155) ** 2, 0, 1)
                    s = 1 if row else -1
                    z = np.sqrt(q) * 0.42 + 0.30 + s * 0.26 * dy
                    z = np.where(q > 0, z, 0)
                    m = z > H
                    H = np.where(m, z, H)
                    tone = np.where(m, rs.rand(41, 41)[(cy.astype(int)) % 21, (cx.astype(int)) % k], tone)
    h = np.clip(H, 0, 1).astype(F)
    rust = st(0.1, 0.45, T.fbm(6, 7, 0.64, 6))
    col = lerp((0.12, 0.125, 0.135), (0.36, 0.37, 0.385), tone * 0.6 + 0.4 * h)
    col = lerp(col, (0.19, 0.080, 0.032), rust * 0.55)
    col = lerp(col, (0.008, 0.007, 0.007), st(0.12, 0.0, h))
    save(
        "chain",
        T,
        col,
        h,
        np.clip(0.34 + 0.34 * rust, 0, 1),
        np.where(h > 0.05, 1 - 0.7 * rust, 0.0),
        size=0.16,
        depth=0.005,
    )


# ------------------------------------------------------------------ Kleinzeug
def twig():
    T = Tile(1024, 21)
    n = T.fbm((40, 10), 6, 0.62, 1)
    col = lerp((0.022, 0.014, 0.010), (0.120, 0.078, 0.052), rng01(n))
    save("twig", T, col, rng01(n), 0.8, size=0.1, depth=0.002)


def needle():
    T = Tile(1024, 22)
    n = T.fbm(12, 6, 0.6, 1)
    b = T.fbm(5, 4, seed=2)
    col = lerp((0.012, 0.030, 0.016), (0.052, 0.088, 0.032), rng01(n))
    col = lerp(col, (0.115, 0.066, 0.026), st(0.25, 0.5, b) * 0.6)
    save("needle", T, col, rng01(n), 0.52, size=0.3, depth=0.0005)


def drygrass():
    T = Tile(1024, 23)
    n = T.fbm((60, 6), 5, 0.6, 1)
    save("drygrass", T, lerp((0.19, 0.12, 0.05), (0.45, 0.33, 0.17), rng01(n)), rng01(n), 0.7, size=0.1, depth=0.0006)


def bone():
    T = Tile(2048, 24)
    u, v = T.warp(5, 0.03)
    n = T.fbm((40, 8), 6, 0.6, 1, None, u, v)
    g1, g2, _ = T.worley(9, seed=2, u=u, v=v)
    cr = st(0.02, 0, g2 - g1)
    p = st(0.25, 0.5, T.fbm(60, 4, 0.6, 4))
    h = np.clip(0.65 + 0.12 * n - 0.5 * cr - 0.25 * p, 0, 1)
    col = lerp((0.34, 0.27, 0.18), (0.66, 0.58, 0.45), rng01(n))
    col = lerp(col, (0.09, 0.06, 0.035), np.clip(cr + 0.6 * p + 0.4 * st(0.1, 0.5, T.fbm(4, 6, 0.6, 7)), 0, 1))
    save("bone", T, col, h, 0.58, size=0.25, depth=0.003)


def skin():
    """Haut: Poren, feine Fältchen, unregelmäßige Durchblutung"""
    T = Tile(2048, 25)
    u, v = T.warp(12, 0.01)
    p1, p2, _ = T.worley(170, seed=1, u=u, v=v)
    pore = st(0.34, 0.05, p1)
    g1, g2, _ = T.worley(95, seed=2, u=u, v=v)
    line = st(0.10, 0, g2 - g1)
    n = T.fbm(5, 6, 0.6, 3)
    red = st(-0.1, 0.5, T.fbm(4, 5, 0.6, 4))
    h = np.clip(0.62 + 0.08 * n - 0.30 * pore - 0.16 * line, 0, 1)
    col = lerp((0.40, 0.235, 0.165), (0.56, 0.365, 0.265), rng01(n))
    col = lerp(col, (0.47, 0.185, 0.135), red * 0.45)
    col = lerp(col, (0.22, 0.11, 0.075), pore * 0.45 + line * 0.12)
    fr, _, fc = T.worley(46, seed=6)
    col = lerp(col, (0.24, 0.125, 0.075), st(0.24, 0.08, fr) * (fc > 0.86) * 0.6)
    save("skin", T, col, h, np.clip(0.50 + 0.10 * pore - 0.06 * rng01(n), 0, 1), size=0.12, depth=0.0004, ao=0.4)


def eye():
    T = Tile(1024, 26)
    r = T.fbm(9, 6, 0.62, 1, "ridge")
    col = lerp((0.62, 0.58, 0.54), (0.58, 0.20, 0.15), st(0.62, 0.95, r) * 0.35)
    save("eye", T, col, 0.5 + 0 * r, 0.10, size=0.05, depth=0.0001, ao=0.0)


ALL = [
    granit,
    rost,
    cloth_banner,
    skin,
    eye,
    snow_fresh,
    snow_packed,
    soil,
    ash,
    rock,
    ruin,
    ice,
    bark,
    wood,
    wood_end,
    gold,
    steel,
    iron,
    enamel,
    leather,
    cloth_cloak,
    cloth_tunic,
    cloth_boss,
    fur,
    chain,
    twig,
    needle,
    drygrass,
    bone,
]
if __name__ == "__main__":
    want = sys.argv[1:]
    for f in ALL:
        if not want or f.__name__ in want:
            t = time.time()
            f()
            print(f.__name__, "%.1fs" % (time.time() - t), flush=True)
