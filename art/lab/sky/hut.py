import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "..", "..")]
import figure  # noqa: F401
import woodgrain
import numpy as np
import skraw
from arena import hsh, cuboid, rough, snow
from village import House, X, down, bx, joint, grain, tl, varia
from sdf import F, box, noise, rot, seg, smax, torus

TARGET = os.path.join(HERE, "..", "..", "..", "tests", "lab", "models")
GROUND = 0.42
WINDOW = [
    ("v", 1.35, 1.55, 1.3, 0.95),
    ("h", -0.9, 1.55, 1.4, 0.95),
    ("l", 0.2, 1.55, 1.3, 0.95),
    ("l", 0.0, 3.75, 0.7, 0.7),
]


class Hut(House):
    def __init__(s):
        super().__init__(23, 6.6, 5.4, 2.55, 1.05, -1.3, WINDOW, (2.62, 0.0), 0.55)

    def beam(s, p):
        x, y, z = X(p)
        h, d = 0.265, np.full(len(p), 9.0, F)
        for ax, half, across, down_, wall in ((x, s.L / 2, z, 0.0, s.W / 2), (z, s.W / 2, x, 0.5, s.L / 2)):
            j = np.clip(np.round((y - 0.50) / h - down_), 0, np.floor((s.H - 0.42) / h - down_))
            k = hsh(j, down_ * 7 + s.s, np.sign(across))
            wave = 0.018 * np.sin(ax * 1.7 + k * 20)
            e = np.hypot(y - 0.50 - (j + down_) * h - wave, down(across) - wall - wave * 0.6) - 0.15 * (0.95 + 0.1 * k)
            e = np.maximum(e, down(ax) - half - 0.34 - 0.10 * (hsh(j, s.s + 3, np.sign(ax)) - 0.5))
            d = np.minimum(d, e + grain(p, 0 if down_ == 0 else 2, s.s, 0.006))
            core = np.maximum(
                down(down(across) - wall) - 0.075, np.maximum(down(ax) - half, np.maximum(0.3 - y, y - s.H))
            )
            d = np.minimum(d, core + 0.008 * noise(p, 14, 2, seed=5))
        return smax(np.maximum(d, -s.hole(p)), s.roof(p)[0] + 0.03, 0.02)

    def window(s, p):
        d = np.full(len(p), 9.0, F)
        for sd, u, y, w, h in s.fen:
            a, v, b = s.local(p, sd, u, y)
            q = np.stack([a, v, b], 1)
            inside = np.maximum(down(a) - w / 2 + 0.035, down(v) - h / 2 + 0.035)
            e = np.maximum(np.maximum(np.maximum(down(a) - w / 2, down(v) - h / 2) - 0.05, down(b) - 0.19), -inside)
            for sims in (0.2, -0.2):
                e = np.minimum(e, box(q, (0, -h / 2 - 0.03, sims), (w / 2 + 0.14, 0.03, 0.10), 0.01))
            cross = np.maximum(np.minimum(down(a) - 0.022, down(v) - 0.02), np.maximum(down(b - 0.05) - 0.022, inside))
            e = np.minimum(e, cross)
            if y < 3:
                for sg in (-1, 1):
                    c = sg * (w / 2 + 0.10 + w / 4)
                    l = box(q, (c, 0, 0.21), (w / 4, h / 2 + 0.03, 0.018), 0.004) + 0.010 * joint(a - c, 0.16, 0.004)
                    for r in (-0.3, 0.3):
                        l = np.minimum(l, box(q, (c, r * h, 0.24), (w / 4 - 0.02, 0.035, 0.014), 0.004))
                    e = np.minimum(e, l)
            d = np.minimum(d, e)
        return d

    def frontdoor(s, p):
        x, y, z = X(p)
        a, b, v = x - s.door, z - s.W / 2, y - 1.23
        e = np.maximum(
            np.maximum(np.maximum(down(a) - 0.60, down(v - 0.05) - 1.05), down(b) - 0.20),
            -np.maximum(down(a) - 0.49, v - 0.95),
        )
        threshold = bx(p, (s.door - 0.58, 0.3, s.W / 2 - 0.2), (s.door + 0.58, GROUND + 0.02, s.W / 2 + 0.2), 0.01)
        e = np.minimum(e, threshold)
        r = np.radians(172)
        px, pz = a + 0.47, b + 0.24
        u, t = px * np.cos(r) - pz * np.sin(r), px * np.sin(r) + pz * np.cos(r)
        q = np.stack([u - 0.48, y - GROUND - 0.93, t], 1)
        leaf = box(q, (0, 0, 0), (0.475, 0.89, 0.028), 0.006) + 0.012 * joint(u, 0.19)
        for r in (-0.6, 0.6):
            leaf = np.minimum(leaf, box(q, (0, r, 0.04), (0.44, 0.06, 0.016), 0.004))
        leaf = np.minimum(leaf, seg(q, (-0.4, -0.54, 0.04), (0.4, 0.54, 0.04))[0] - 0.035)
        leaf = np.minimum(leaf, torus(q, (0.38, 0.0, -0.05), 0.05, 0.010, rot("x", 90)))
        return np.minimum(e, leaf)

    def plinth(s, p):
        x, y, z = X(p)
        d = np.maximum(np.maximum(down(x) - s.L / 2 - 0.16, down(z) - s.W / 2 - 0.16), np.maximum(y - 0.35, -1.1 - y))
        d, _ = cuboid(d, np.where(down(z) > s.W / 2 + 0.12, x, z + 7.7), y + 3, s.s, 0.46, 0.27, 0.035)
        kx, kz = s.fireplace
        kh = s.first + 0.95
        tight = np.clip((y - 1.75) / 0.6, 0, 1)
        k = np.maximum(
            np.maximum(down(x - kx - 0.04) - 0.62 + 0.24 * tight, down(z - kz) - 0.95 + 0.57 * tight), y - kh
        )
        k = np.maximum(k * 0.85, 0.3 - y)
        k, _ = cuboid(k, np.where(down(x - kx) < 0.5, x - kx, z + 4), y, s.s + 4, 0.34, 0.20, 0.030)
        k = np.minimum(k, bx(p, (kx - 0.48, kh - 0.02, kz - 0.44), (kx + 0.48, kh + 0.12, kz + 0.44), 0.02))
        k = np.minimum(k, bx(p, (kx - 0.95, 0.3, kz - 0.8), (kx, 0.52, kz + 0.8), 0.02))
        arc = np.maximum(np.hypot(z - kz, np.maximum(y - 0.98, 0)) - 0.46, 0.54 - y)
        k = np.maximum(k, -np.maximum(arc, np.maximum(kx - 0.9 - x, x - kx - 0.32)))
        k = np.maximum(k, -bx(p, (kx - 0.17, 0.9, kz - 0.17), (kx + 0.17, kh + 1, kz + 0.17)))
        return rough(np.minimum(d, k), p, s.s, 0.014)

    def floorboards(s, p):
        x, y, z = X(p)
        lx, lz = s.L / 2 - 0.08, s.W / 2 - 0.08
        thickness = 0.006 * hsh(np.floor(z / 0.21), 3)
        return (
            bx(p, (-lx, 0.33, -lz), (lx, GROUND, lz))
            + thickness
            + 0.012 * joint(z, 0.21, 0.007)
            + grain(p, 0, 7, 0.002)
        )

    def rooftruss(s, p):
        x, y, z = X(p)
        lx, d = s.L / 2 - 0.08, np.full(len(p), 9.0, F)
        kx, kz = s.fireplace
        for bx_ in (-2.0, -0.4, 1.2):
            e = np.maximum(box(p, (bx_, s.H + 0.02, 0), (0.09, 0.11, s.W / 2 + 0.05), 0.02), s.roof(p)[0] + 0.1)
            d = np.minimum(d, e + grain(p, 2, 9, 0.004))
        a, t = s.roof(p)
        g = x - 0.55 * np.round(x / 0.55)
        rafter = np.maximum(
            np.maximum(down(g) - 0.045, down(a + 0.16) - 0.07), np.maximum(down(x) - lx, t - s.W / 2 / s.c)
        )
        d = np.minimum(d, rafter + grain(p, 2, 11, 0.003))
        boards = np.maximum(down(a + 0.075) - 0.013, np.maximum(down(x) - lx, t - s.W / 2 / s.c))
        d = np.minimum(d, boards + 0.008 * joint(t, 0.19, 0.004))
        flue = np.maximum(down(x - kx) - 0.44, down(z - kz) - 0.42)
        return np.maximum(d, -np.maximum(flue, 1.0 - y))

    def furniture(s, p):
        x, y, z = X(p)
        d = np.full(len(p), 9.0, F)

        def extra(e):
            return np.minimum(d, e)

        tx, tz, o = -0.9, -1.45, GROUND
        d = extra(bx(p, (tx - 0.95, o + 0.70, tz - 0.4), (tx + 0.95, o + 0.75, tz + 0.4), 0.01) + 0.01 * joint(z, 0.2))
        for q in (tz - 0.8, tz + 0.75):
            d = extra(bx(p, (tx - 0.85, o + 0.40, q - 0.15), (tx + 0.85, o + 0.45, q + 0.15), 0.01))
        for sx in (-0.7, 0.7):
            d = extra(bx(p, (tx + sx - 0.05, o, tz - 0.32), (tx + sx + 0.05, o + 0.71, tz + 0.32), 0.012))
            for q in (tz - 0.8, tz + 0.75):
                d = extra(bx(p, (tx + sx - 0.04, o, q - 0.12), (tx + sx + 0.04, o + 0.41, q + 0.12), 0.01))
        bl, br, bv, bh = 0.55, 1.75, -2.5, -0.55
        for c in (bv + 0.04, bh - 0.04):
            d = extra(bx(p, (bl, o, c - 0.04), (br, o + 0.72, c + 0.04), 0.015) + 0.01 * joint(x, 0.2))
        for c in (bl + 0.03, br - 0.03):
            d = extra(bx(p, (c - 0.03, o + 0.18, bv), (c + 0.03, o + 0.44, bh), 0.01))
        d = extra(bx(p, (0.2, 2.02, -2.55), (1.8, 2.06, -2.28), 0.008))
        for c in (0.4, 1.6):
            d = extra(bx(p, (c - 0.02, 1.84, -2.55), (c + 0.02, 2.03, -2.34), 0.006))
        i, j = np.round((z - 1.75) / 0.135), np.clip(np.round((y - o - 0.07) / 0.12), 0, 5)
        i = np.clip(i, -3, 4)
        k = hsh(i, j, 4)
        r = np.hypot(z - 1.75 - i * 0.135 - 0.05 * (j % 2), y - o - 0.07 - j * 0.12) - 0.058 - 0.008 * k
        d = extra(np.maximum(r, down(x - 2.75) - 0.22 - 0.05 * k))
        return d + grain(p, 0, 21, 0.003)

    def ceiling(s, p):
        q = noise(p, 3.0, 3, seed=8)
        sack = box(p, (1.15, GROUND + 0.42, -1.52), (0.54, 0.13, 0.90), 0.09) + 0.02 * q
        cushion = box(p, (1.15, GROUND + 0.61, -2.18), (0.38, 0.09, 0.19), 0.08) + 0.012 * q
        over = box(p, (1.15, GROUND + 0.46, -1.2), (0.62, 0.13, 0.55), 0.10) + 0.035 * q
        return np.minimum(np.minimum(sack, cushion), over)

    def jug(s, p):
        x, y, z = X(p)
        d = np.full(len(p), 9.0, F)
        for cx, cy, cz, r, h in (
            (0.55, 2.06, -2.41, 0.075, 0.20),
            (0.85, 2.06, -2.43, 0.06, 0.15),
            (1.35, 2.06, -2.41, 0.085, 0.24),
            (-0.5, GROUND + 0.75, -1.5, 0.045, 0.10),
            (-1.15, GROUND + 0.75, -1.35, 0.13, 0.07),
        ):
            v = np.clip((y - cy) / h, 0, 1)
            belly = r * (0.72 + 0.55 * np.sin(np.pi * (0.12 + 0.62 * v))) * 0.85
            e = np.maximum(np.hypot(x - cx, z - cz) - belly, np.maximum(cy - y, y - cy - h))
            e = np.maximum(e, -np.maximum(np.hypot(x - cx, z - cz) - belly + 0.012, cy + 0.02 - y))
            d = np.minimum(d, e)
        return d * 0.8

    def parts(s):
        w, t = s.L / 2 + s.before + 0.3, s.W / 2 + s.before + 0.35
        lx, lz, o = s.L / 2, s.W / 2, s.first

        def soden(P, N, C):
            C[:, 0], C[:, 1] = C[:, 0] ** 0.5, 0

        w2, t2 = w + 0.2, t + 0.4
        return {
            "hut": [
                (s.beam, (-lx - 0.6, 0.2, -lz - 0.6), (lx + 0.6, s.H + 0.2, lz + 0.6), 0.0150, "blockwood", varia()),
                (s.gable, (-w, s.H - 0.6, -t - 0.3), (w, o + 1.2, t + 0.3), 0.0125, "beam", varia()),
                (s.frame, (-lx - 0.4, -0.15, -lz - 0.9), (lx + 0.4, s.H + 2.5, lz + 0.9), 0.0105, "beam", varia()),
                (s.plinth, (-lx - 0.4, -1.15, -lz - 0.4), (lx + 0.4, o + 1.3, lz + 0.4), 0.0150, "ruin", snow()),
            ],
            "hut_roof": [
                (s.shingles, (-w, s.H - 1.3, -t - 0.2), (w, o + 0.3, t + 0.2), 0.0140, "shingle", varia(0.5, 0.5, 2)),
                (s.rooftruss, (-lx, 1.8, -lz - 0.2), (lx, o, lz + 0.2), 0.0120, "beam", varia()),
            ],
            "hut_soden": [(s.snowroof, (-w2, s.H - 1.4, -t2), (w2, o + 0.6, t2), 0.0260, "snowcover", soden)],
            "hut_parlour": [
                (s.floorboards, (-lx, 0.3, -lz - 0.1), (lx, 0.5, lz + 0.1), 0.0100, "floorboard", varia()),
                (s.furniture, (-2.0, 0.4, -2.6), (3.2, 2.2, 2.5), 0.0090, "beam", varia()),
                (s.ceiling, (0.4, 0.6, -2.5), (1.9, 1.3, -0.4), 0.0110, "wool", None),
                (s.jug, (-1.4, 1.1, -2.6), (1.6, 2.4, -1.1), 0.0045, "clay", None),
            ],
        }


def make(job):
    name, coarse = job
    clock, parts = time.time(), []
    for f, lo, hi, h, textile, colour in Hut().parts()[name]:
        q = tl(f, lo, hi, h * coarse, "sky_" + textile, colour)
        if textile == "floorboard":
            q.uv = np.tile(woodgrain.oct(np.array([[1.0, 0.0, 0.0]])) + 3, (len(q.pos), 1)).astype(np.float32)
        elif textile in woodgrain.WOOD:
            q.uv = woodgrain.axes(q.pos, q.nrm, textile)
        parts.append(q)
    target = os.path.join(TARGET, f"sky_{name}.skraw")
    skraw.write(target + ".tmp", parts)
    os.replace(target + ".tmp", target)
    return f"{name} {time.time() - clock:.0f} s"


if __name__ == "__main__":
    from multiprocessing import Pool

    coarse = 2.0 if "coarse" in sys.argv else 1.0
    names = [n for n in Hut().parts() if n in sys.argv] or list(Hut().parts())
    with Pool(min(4, len(names))) as p:
        for text in p.imap_unordered(make, [(n, coarse) for n in names]):
            print(text, flush=True)
