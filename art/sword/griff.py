"""Griff: gedrehte Zwinge, Ring und Knauf, dazwischen Leder mit Drahtwicklung"""

import numpy as np
from lib import fbm, grid_faces, lathe_x, merge, perlin, rope, sstep

from .werkstatt import add, blur

SY, SZ = 1.0, 0.88
NF = 14


def profile(s, knots):
    k = np.array(knots, float)
    return np.interp(s, k[:, 0], k[:, 1])


def lathe(name, s0, s1, n, seg, knots, gold, fn=None, enam=None):
    s = np.linspace(s0, s1, n)
    th = np.linspace(0, 2 * np.pi, seg, endpoint=False)
    S, TH = np.meshgrid(s, th, indexing="ij")
    r = np.repeat(profile(s, knots)[:, None], seg, 1)
    r = blur(r, 2, 0)
    if fn:
        r = fn(S, TH, r)
    e = enam(S, TH).astype(float) if enam else np.zeros_like(r)
    cav = np.clip(r - blur(r, 10, 4), -0.08, 0.08)
    add(name, lathe_x(s, r, seg, -1, 0, SY, SZ), gold, cav=np.where(e > 0, 0, cav).ravel(), enam=e.ravel())


def tor(S, r, c, w, h):
    return np.maximum(r, r * 0 + h + w * np.sqrt(np.clip(1 - ((S - c) / w) ** 2, 0, 1)) - 9 * (np.abs(S - c) > w))


def f_ferr(S, TH, r):
    for c, w, h in (
        (3.55, 0.17, 1.72),
        (3.92, 0.12, 1.72),
        (5.0, 0.10, 1.74),
        (5.62, 0.10, 1.66),
        (5.86, 0.10, 1.62),
        (6.1, 0.10, 1.57),
    ):
        r = tor(S, r, c, w, h)
    r += 0.045 * (np.abs(np.cos(TH * 8 + np.pi * 0)) ** 0.6 - 0.5) * (sstep(5.14, 5.2, S) * sstep(5.5, 5.44, S))
    return r


def f_ring(S, TH, r):
    for c, w, h in ((21.45, 0.11, 1.60), (21.72, 0.11, 1.66), (23.0, 0.13, 1.72), (23.3, 0.10, 1.66)):
        r = tor(S, r, c, w, h)
    u = (S - 22.35) / 0.5
    q = TH / (2 * np.pi) * 14
    d = np.abs(np.abs(q - np.round(q)) * 2 + np.abs(u) * 0.8 - 0.72)
    m = np.abs(u) < 0.95
    return (
        r
        - 0.055 * np.exp(-((d / 0.10) ** 2)) * m
        - 0.05 * np.exp(-((np.hypot((q - np.round(q)) * 2, u * 0.8) / 0.16) ** 2)) * m
    )


def f_pom(S, TH, r):
    q = np.abs(np.sin(TH * NF / 2))
    m = sstep(23.6, 24.0, S) * sstep(27.62, 27.25, S)
    pan = sstep(0.16, 0.30, q)
    r = (
        r * (1 - 0.035 * pan * m) + 0.10 * np.sin(np.clip((q - 0.2) / 0.8, 0, 1) * np.pi / 2) * m * pan * 0.9
    )  # pillowed enamel petals between gold ribs
    lobes = sstep(25.6, 27.2, S) * sstep(28.2, 27.4, S) * 0.10 * (q - 0.5)
    return r + lobes


def grip_r(s):
    return 1.40 + 0.14 * np.sin(np.clip((s - 6) / 15.5, 0, 1) * np.pi) ** 1.3 - 0.04 * (s - 6) / 15.5


def metallteile(gold):
    """Zwinge, Ring, Knauf und seine Kappe"""
    lathe(
        "Ferrule",
        3.3,
        6.2,
        480,
        320,
        [
            (3.3, 1.72),
            (4.05, 1.72),
            (4.07, 1.80),
            (4.32, 1.82),
            (4.34, 1.74),
            (4.72, 1.74),
            (4.74, 1.82),
            (4.88, 1.80),
            (5.1, 1.72),
            (5.6, 1.66),
            (6.2, 1.5),
        ],
        gold,
        f_ferr,
        lambda S, TH: (S > 4.36) & (S < 4.70),
    )
    lathe(
        "GripRing",
        21.3,
        23.5,
        420,
        392,
        [(21.3, 1.5), (21.55, 1.62), (21.85, 1.76), (22.35, 1.80), (22.85, 1.76), (23.1, 1.62), (23.5, 1.5)],
        gold,
        f_ring,
    )
    lathe(
        "Pommel",
        23.35,
        27.95,
        640,
        616,
        [
            (23.35, 1.45),
            (23.8, 1.42),
            (24.4, 1.50),
            (25.2, 1.70),
            (26.0, 1.98),
            (26.7, 2.22),
            (27.2, 2.30),
            (27.5, 2.26),
            (27.75, 2.08),
            (27.9, 1.8),
            (27.95, 1.55),
        ],
        gold,
        f_pom,
        lambda S, TH: (np.abs(np.sin(TH * NF / 2)) > 0.27) & (S > 23.95) & (S < 27.3),
    )
    # pommel end cap as polar height field
    rr = np.linspace(1.62, 0.001, 260)
    th = np.linspace(0, 2 * np.pi, 420, endpoint=False)
    R, TH = np.meshgrid(rr, th, indexing="ij")
    z = (
        27.9
        + 0.10 * np.sqrt(np.clip(1 - ((R - 1.45) / 0.12) ** 2, 0, 1))
        + 0.16 * sstep(1.3, 1.2, R) * (np.abs(np.cos(TH * 4)) ** 0.5 * sstep(0.4, 1.0, R) + 0.2)
        - 0.10 * sstep(0.62, 0.56, R)
        + 0.42 * np.sqrt(np.clip(1 - (R / 0.5) ** 2, 0, 1))
    )
    add(
        "PommelCap",
        (
            np.stack([-z, R * np.cos(TH) * SY, R * np.sin(TH) * SZ], -1).reshape(-1, 3),
            [grid_faces(260, 420, wrap_v=True)],
        ),
        gold,
        cav=np.clip(z - blur(z, 14, 6), -0.08, 0.08).ravel(),
        enam=(R < 0.5).astype(float).ravel(),
    )


def leder_draht(leder, gold):
    """Lederwicklung und zwei gekreuzte Drähte"""
    ns, nt = 1750, 280
    s = np.linspace(5.9, 21.6, ns)
    th = np.linspace(0, 2 * np.pi, nt, endpoint=False)
    S, TH = np.meshgrid(s, th, indexing="ij")
    wob = 0.05 * perlin(np.stack([S * 0.9, np.cos(TH) * 1.2, np.sin(TH) * 1.2], -1))
    fr = (S / 1.02 + TH / (2 * np.pi) + wob) % 1.0
    hh = (
        0.015
        + 0.075 * fr**0.8
        + 0.05 * np.sin(fr * np.pi)
        - 0.10 * np.exp(-((fr / 0.035) ** 2))
        - 0.10 * sstep(0.965, 1.0, fr)
    )
    hh += 0.018 * fbm(np.stack([S * 1.6, np.cos(TH) * 4, np.sin(TH) * 4], -1), 4)
    r = grip_r(S) + hh
    add("Grip", lathe_x(s, r, nt, -1, 0, SY, SZ), leder, cav=np.clip(r - blur(r, 27, 8), -0.09, 0.09).ravel())
    parts = []
    for hand in (1, -1):
        for ph0 in (0.3,):
            q = np.linspace(6.05, 21.45, 900)
            a = hand * 2 * np.pi * (q - 6) / 5.2 + ph0 * hand + 1.2
            fr = (q / 1.02 + (a % (2 * np.pi)) / (2 * np.pi)) % 1.0
            rad = grip_r(q) + 0.135 + (0.03 if hand > 0 else 0.0) + 0.05 * np.cos((q - 6) / 5.2 * 4 * np.pi) * 0
            parts.append(rope(np.stack([-q, rad * np.cos(a) * SY, rad * np.sin(a) * SZ], 1), 0.078, 2, 0.42, seg=9))
    add("GripWire", merge(parts), gold, cav=np.full(len(merge(parts)[0]), 0.003))
