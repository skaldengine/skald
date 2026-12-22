"""Arme der Parierstange: Drachenschuppen, Ringe, gedrehte Knospe und Filigran"""

import numpy as np
from lib import beads, frames, grid_faces, merge, rope, sstep, tube

from .werkstatt import add, blur


def kontur(S, SS, TH, nt):
    """Halbmesser des Arms: Schuppen, Ringe, Kehlung, Knospe"""
    base = np.interp(S, [0, 0.9, 1.0, 6.0, 6.1, 7.0, 7.6, 8.0], [0.85, 0.92, 0.95, 0.60, 0.60, 0.50, 0.46, 0.60])
    base = np.where(
        S > 8.35,
        0.80
        * np.clip(1 - ((S - 8.35) / 3.25), 0, 1) ** 0.72
        * (1 + 0.35 * np.sin(np.clip((S - 8.35) / 1.9, 0, 1) * np.pi)),
        base,
    )
    r = np.repeat(base[:, None], nt, 1)

    def ring(c, wd, hh):
        return hh * np.sqrt(np.clip(1 - ((S - c) / wd) ** 2, 0, 1))[:, None]

    # dragon scales
    rows = (SS - 1.15) / 0.50
    nsc = 9
    best = np.zeros_like(r)
    for kk in (0, 1):
        rr = np.floor(rows) - kk
        u = rows - rr
        ph = TH / (2 * np.pi) * nsc + 0.5 * (rr % 2)
        dx = (ph - np.round(ph)) * 2
        edge = 1.62 * np.sqrt(np.clip(1 - (np.abs(dx) * 0.93) ** 2.2, 0, 1))
        ins = np.clip((edge - u) / 0.10, 0, 1)
        hgt = (0.055 + 0.085 * u / 1.62) * ins - 0.035 * np.exp(-((dx / 0.10) ** 2)) * ins * (u < 1.35)
        best = np.maximum(best, hgt)
    msk = (sstep(1.2, 1.35, S) * sstep(6.0, 5.8, S))[:, None]
    r = r + best * msk * np.interp(S, [1, 6], [1.15, 0.75])[:, None]
    for c, wd, hh in (
        (1.0, 0.13, 0.12),
        (1.24, 0.09, 0.08),
        (6.12, 0.13, 0.22),
        (6.42, 0.18, 0.32),
        (6.72, 0.11, 0.18),
        (8.02, 0.15, 0.66),
        (8.30, 0.09, 0.32),
    ):
        r = np.maximum(
            r, base[:, None] * 0 + np.interp(c, S, base) * (np.abs(S - c) < wd)[:, None] * 1 + ring(c, wd, hh) * 1
        )
    # fluted neck and twisted bud
    r += 0.035 * np.cos(TH * 10) * (sstep(6.85, 7.0, S) * sstep(7.8, 7.6, S))[:, None]
    tw = sstep(8.45, 8.9, S) * sstep(11.6, 10.6, S)
    r *= 1 + (0.17 * (np.abs(np.cos(TH * 3 + SS * 1.15)) - 0.55) * tw[:, None])
    r = np.maximum(r, 0.004)
    notch = 0.05 * np.cos(TH * 24) * (np.abs(S - 8.02) < 0.13)[:, None] * (1)
    r += notch * 0.5
    return r


def quillon(sg, gold):
    """Ein Arm der Parierstange, sg = Seite. Gibt Weglänge und Mittellinie zurück"""
    ns, nt = 1150, 290
    t = np.linspace(0, 1, ns)
    Lq = 11.6
    y = 2.6 + Lq * 0.93 * t
    xx = -0.1 + 3.1 * t**2.0 - 0.9 * np.sin(np.pi * t) ** 2 * 0.6
    path = np.stack([xx, y, 0 * t], 1)
    p, tg, _, _ = frames(path)
    nrm = np.stack([tg[:, 1], -tg[:, 0], 0 * t], 1)
    bz = np.array([0, 0, 1.0])
    S = t * Lq
    th = np.linspace(0, 2 * np.pi, nt, endpoint=False)
    SS, TH = np.meshgrid(S, th, indexing="ij")
    r = kontur(S, SS, TH, nt)
    cav = np.clip((r - blur(r, 18, 6)) * 1.0, -0.08, 0.08)
    en = ((SS > 6.88) & (SS < 7.72) & (np.cos(TH * 10) < -0.1)).astype(float)
    oval = np.array([1.0, 0.9])
    v = p[:, None] + r[..., None] * (
        np.cos(TH)[..., None] * nrm[:, None] * oval[0] + np.sin(TH)[..., None] * bz * oval[1]
    )
    v = v.reshape(-1, 3)
    f = grid_faces(ns, nt, wrap_v=True)
    if sg < 0:
        v = v * [1, -1, 1]
        f = f[:, ::-1]
    add("Quillon", (v, [f[:, ::-1]]), gold, cav=np.where(en > 0, 0, cav).ravel(), enam=en.ravel())
    return S, xx, y


def filigran(sg, gold, S, xx, y):
    """Streben, Perlen und Spiralen zwischen Arm und Block"""
    at = lambda s0: np.array([np.interp(s0, S, xx), np.interp(s0, S, y), 0])
    parts = []
    tris = [
        ((3.55, 1.95, 0), (4.35, 5.3, 0), at(5.4) + [0.35, 0, 0]),
        ((-2.4, 2.95, 0), (-2.35, 5.7, 0), at(5.4) - [0.35, 0, 0]),
    ]
    for si, (a, b, c) in enumerate(tris):
        a, b, c = map(np.array, (a, b, c))
        m = 1 if si == 0 else -1
        for q0, q1, bow in ((a, b, 0.22 * m), (b, c, -0.12 * m)):
            u = np.linspace(0, 1, 40)[:, None]
            d = q1 - q0
            nn = np.array([d[1], -d[0], 0]) / np.linalg.norm(d)
            pth = q0 + d * u + nn * bow * np.sin(np.pi * u)
            parts.append(rope(pth, 0.15, 3, 0.75, seg=12))
            for q in (0.33, 0.67):
                k = int(q * 39)
                parts.append(tube(pth[k - 1 : k + 2], 0.20, 16))
        parts += [
            beads([b], 0.27, 3),
            beads([a, c], 0.21, 3),
            beads([b + [0.30 * m, 0.1, 0]], 0.15, 3),
            beads([b + [0.46 * m, 0.16, 0]], 0.08, 2),
        ]
        # scroll inside of the triangle
        cen, rend = (np.array([2.15, 4.35, 0]), 1.75) if si == 0 else (np.array([-1.72, 4.45, 0]), 0.80)
        u = np.linspace(0, 1, 260)
        ph = np.pi + (u - 1) * 2.4 * 2 * np.pi
        for flip, rr, cc in ((1, 1, cen), (-1, 0.55, cen + np.array([0.15 * m, -1.25, 0]) if si == 0 else None)):
            if cc is None:
                continue
            rad = 0.09 + (0.50 * u + (rend * rr - 0.59) * u**5)
            ang = ph * flip
            spi = np.stack([cc[0] + m * rad * np.cos(ang), cc[1] + rad * np.sin(ang), 0 * u], 1)
            parts.append(tube(spi, np.linspace(0.06, 0.115, 260), 14))
            parts.append(beads([cc], 0.16, 3))
    v, f = merge(parts)
    if sg < 0:
        v = v * [1, -1, 1]
        f = [q[:, ::-1] for q in f]
    add("Filigree", (v, f), gold, cav=np.full(len(v), 0.004))
