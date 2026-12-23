"""Ritter aus Teilen an Knochen: python scripts/flat_art/knight.py <Spielordner>. Malt sprites/knochen/ neben die
Beschreibung, die dort schon liegt: Jedes Teil kommt an seine Stelle aus `rect`, gemalt wird es dort, wo es an der
stehenden Figur sitzt."""

import sys
import tomllib
from pathlib import Path

import numpy as np

import court
from brush import Sheet, area, circle, limb, melt, oval, rough, stroke
from core import save_color, save_glow, save_normal

STEEL, DIM = "d3dee9 8595ab 47546b", "8c9ab0 56647b 2e384c"
RIM, CLOTH, DEEP = "f7fbff", "c23b45 7c1c33", "7f2036 40101f"
GOLD, DARK, LEATHER = "ffdc8a b57a2c", "12131d", "8a5a3a 4a2c1f"


def up(*pts):
    """Punkte mit y nach oben auf das Papier, dort geht y nach unten"""
    return [(x, -y) for x, y in pts]


def bone(s, p, q, r0, r1):
    return limb(s.x, s.y, (p[0], -p[1]), (q[0], -q[1]), r0, r1)


def disc(s, x, y, r):
    return circle(s.x, s.y, x, -y, r)


def plate(s, d, near, **more):
    """Ein Stück Rüstung: vorn hell, auf der abgewandten Seite dunkler"""
    s.lay(d, STEEL if near else DIM, bulge=7, rim=RIM if near else "a9b6c9", dry=0.05, **more)


def helmet(s, shut):
    s.lay(bone(s, (3, 142), (5, 152), 8, 9), DARK, bulge=5)
    bowl = melt(
        oval(s.x, s.y, 4, -167, 19, 20), area(s.x, s.y, up((-12, 158), (14, 156), (12, 142), (-9, 143)), 6), 6
    )
    plate(s, bowl, True, seed=1)
    if shut:
        face = area(s.x, s.y, up((2, 176), (22, 170), (27, 158), (20, 145), (4, 147)), 5)
        s.lay(face, "e3ebf3 7d8da4 414e65", bulge=9, height=3, rim=RIM, dry=0.05, seed=2)
        s.lay(
            area(s.x, s.y, up((7, 168.5), (25, 165.5), (25, 162.5), (7, 164.5))), DARK, bulge=1, height=1, flat=True
        )
        for k in range(4):
            s.lay(disc(s, 11 + k * 3.4, 155 - k * 0.7, 1.0), DARK, bulge=1, flat=True)
        s.lay(disc(s, 17, 165.4, 1.3), "ffcf7a", bulge=1, height=2, glow=2.0, flat=True)
    else:
        face = area(s.x, s.y, up((6, 171), (20, 169), (22, 158), (17, 149), (6, 150)), 5)
        s.lay(face, DARK, bulge=2, flat=True)
        s.lay(area(s.x, s.y, up((9, 168), (19, 167), (22, 160), (17, 151), (9, 152)), 5), "f0bd92 b06f55", bulge=6)
        s.lay(oval(s.x, s.y, 17.5, -162.5, 1.3, 2.1), DARK, bulge=1, height=4, flat=True)
        s.lay(
            stroke(s.x, s.y, up((13.5, 166), (17, 166.6), (20, 165.4)), [0.6, 0.9, 0.5]), "5a2f22", bulge=1, height=4
        )
        # Hochgeklapptes Visier
        s.lay(
            area(s.x, s.y, up((0, 184), (18, 184), (25, 174), (20, 170), (2, 174)), 5),
            STEEL,
            bulge=7,
            height=3,
            rim=RIM,
        )
    s.lay(
        stroke(s.x, s.y, up((-13, 160), (-13, 178), (0, 188), (14, 184)), [1.4, 2.4, 2.6, 1.2]),
        GOLD,
        bulge=3,
        height=5,
    )
    s.lay(disc(s, 1, 166, 2.7), GOLD, bulge=3, height=8)


def plume(s):
    for k, (dy, w) in enumerate(((-6, 4.5), (0, 6.5), (6, 5.0))):
        line = up((-4, 185), (-18, 194 + dy * 0.4), (-34, 186 + dy), (-46, 171 + dy * 1.4))
        s.lay(
            rough(s.x, s.y, stroke(s.x, s.y, line, [2.5, w, w * 0.9, 0.8]), 1.2, 6, k),
            CLOTH,
            bulge=5,
            height=k,
            rim="ff8a7a",
            seed=k,
        )


def body(s):
    # Rock unter dem Harnisch
    skirt = area(s.x, s.y, up((-13, 100), (15, 100), (19, 79), (8, 82), (2, 78), (-6, 82), (-16, 79)), 4)
    s.lay(rough(s.x, s.y, skirt, 0.6, 7, 3), CLOTH, bulge=6, rim="ff8a7a", seed=4)
    chest = area(
        s.x, s.y, up((-15, 136), (-6, 143), (10, 142), (19, 130), (18, 112), (12, 98), (-11, 98), (-17, 114)), 6
    )
    plate(s, chest, True, height=2, seed=5)
    s.lay(
        stroke(s.x, s.y, up((8, 141), (14, 124), (8, 100)), [0.5, 0.9, 0.5]), "5c6b83", bulge=1, height=6, alpha=0.7
    )
    s.lay(stroke(s.x, s.y, up((-14, 99), (0, 96.5), (14, 99)), [2.6, 3.0, 2.6]), LEATHER, bulge=3, height=5)
    s.lay(disc(s, 9, 97.5, 3.2), GOLD, bulge=3, height=7)


def cape(s):
    cloth = area(
        s.x,
        s.y,
        up(
            (-8, 144), (4, 140), (0, 110), (-6, 72), (-12, 48), (-24, 42), (-38, 46), (-50, 40), (-38, 84), (-22, 124)
        ),
        6,
    )
    s.lay(rough(s.x, s.y, cloth, 1.4, 9, 7), DEEP, bulge=12, rim="d9505c", dry=0.14, seed=8)
    for a, b in ((-30, -44), (-19, -32), (-9, -20)):
        fold = stroke(s.x, s.y, up((a * 0.35, 132), (a * 0.8, 96), (b, 48)), [0.6, 1.8, 2.6])
        s.lay(np.maximum(fold, cloth + 1), "a22c40 5a1628", bulge=3, height=6, alpha=0.75, seed=9)


def upper_arm(s, a, b, near):
    s.lay(bone(s, a, b, 6.5, 6.0), LEATHER, bulge=5)
    plate(s, bone(s, a, (a[0] * 0.4 + b[0] * 0.6, a[1] * 0.4 + b[1] * 0.6), 8, 6.6), near, height=2, seed=11)
    plate(s, oval(s.x, s.y, a[0], -a[1] - 0.5, 10.5, 8.6), near, height=5, seed=12)
    s.lay(
        stroke(s.x, s.y, up((a[0] - 9, a[1] - 4), (a[0], a[1] - 8), (a[0] + 9, a[1] - 4)), [0.7, 1.2, 0.7]),
        GOLD,
        bulge=1,
        height=9,
    )


def forearm(s, a, b, near):
    plate(s, bone(s, a, b, 6.4, 5.2), near, seed=13)
    plate(s, disc(s, a[0], a[1], 6.6), near, height=3, seed=14)
    way = np.array(b, float) - a
    cuff = np.array(a) + way * 0.72
    s.lay(bone(s, cuff, cuff + way * 0.08, 6.6, 6.8), GOLD, bulge=3, height=4)
    s.lay(disc(s, *b, 5.8), LEATHER, bulge=5, height=4)
    s.lay(disc(s, b[0] + 2.4, b[1] - 1.8, 3.4), LEATHER, bulge=3, height=6)


def thigh(s, a, b, near):
    s.lay(bone(s, a, b, 8.2, 6.2), LEATHER, bulge=6)
    plate(s, bone(s, (a[0] + 1.5, a[1] - 6), (b[0] + 1, b[1] + 6), 7.8, 6.4), near, height=2, seed=15)


def shin(s, a, b, near):
    s.lay(bone(s, a, b, 6.2, 4.6), LEATHER, bulge=5)
    plate(s, bone(s, (a[0] + 1.2, a[1] - 5), (b[0] + 1, b[1] + 3), 6.4, 5.0), near, height=2, seed=16)
    plate(s, oval(s.x, s.y, a[0] + 2, -a[1], 7.4, 6.8), near, height=5, seed=17)


def foot(s, a, near):
    x, y = a
    sole = area(s.x, s.y, up((x - 7, y + 3), (x + 4, y + 4), (x + 17, y - 3), (x + 21, y - 9), (x - 8, y - 9.6)), 4)
    plate(s, sole, near, seed=18)
    s.lay(
        area(s.x, s.y, up((x - 8, y - 7.6), (x + 20, y - 7.6), (x + 20, y - 9.8), (x - 8, y - 9.8))),
        DARK,
        bulge=1,
        height=1,
    )


def sword(s):
    a, b = np.array([2.0, 78.0]), np.array([70.0, 50.0])
    d = (b - a) / np.linalg.norm(b - a)
    n = np.array([-d[1], d[0]])
    at = lambda t, w: tuple(a + d * t + n * w)
    s.lay(
        area(s.x, s.y, up(at(8, 3.4), at(62, 2.6), at(73, 0), at(62, -2.6), at(8, -3.4))),
        "f4f9ff a9b9cd",
        bulge=3,
        rim=RIM,
        dry=0.03,
    )
    s.lay(bone(s, at(9, 0), at(56, 0), 0.7, 0.4), "6f8198", bulge=1, height=1)
    s.lay(bone(s, at(-9, 0), at(6, 0), 1.9, 1.9), LEATHER, bulge=2, height=2)
    s.lay(bone(s, at(7, 8.5), at(7, -8.5), 1.9, 1.9), GOLD, bulge=2, height=4)
    s.lay(disc(s, *at(-11, 0), 2.9), GOLD, bulge=3, height=4)


def lantern(s):
    s.lay(np.abs(disc(s, 24, 80, 4.2)) - 0.9, GOLD, bulge=1)
    s.lay(area(s.x, s.y, up((15, 68), (24, 76), (33, 68))), GOLD, bulge=4, height=2)
    s.lay(area(s.x, s.y, up((16.5, 68), (31.5, 68), (30, 51), (18, 51))), "ffe9a8 ffb347", bulge=5, glow=1.6)
    s.lay(oval(s.x, s.y, 24, -58, 3.0, 5.4), "fffbe6", bulge=3, height=3, glow=2.6, soft=1.2)
    for x0, x1 in ((16.5, 18), (24, 24), (31.5, 30)):
        s.lay(bone(s, (x0, 68), (x1, 51), 0.8, 0.8), "6b4418", bulge=1, height=6)
    s.lay(area(s.x, s.y, up((15.5, 51.5), (32.5, 51.5), (31, 47), (17, 47))), GOLD, bulge=3, height=3)


def shield(s):
    edge = up((4, 112), (22, 114.5), (41, 112), (40, 82), (22, 54), (5, 82))
    d = area(s.x, s.y, edge, 3)
    s.lay(d, GOLD, bulge=4, rim="fff2c4")
    s.lay(d + 3.2, "355a8c 1d3158", bulge=12, height=3, dry=0.08, seed=20)
    s.lay(np.maximum(bone(s, (22, 110), (22, 60), 2.6, 2.6), d + 4), "f1e6cf b9a57e", bulge=2, height=12)
    s.lay(np.maximum(bone(s, (4, 94), (42, 94), 2.6, 2.6), d + 4), "f1e6cf b9a57e", bulge=2, height=12)
    s.lay(disc(s, 22, 94, 5.0), GOLD, bulge=5, height=13)


def parts(bones):
    """Name des Teils und wer es malt"""
    ends = {n: (b["at"], b["to"]) for n, b in bones.items()}
    out = {
        "head": lambda s: helmet(s, False),
        "visor": lambda s: helmet(s, True),
        "plume": plume,
        "cape": cape,
        "body": body,
        "sword": sword,
        "lantern": lantern,
        "shield": shield,
    }
    for side, near in (("r", True), ("l", False)):
        for n, f in (("arm", upper_arm), ("hand", forearm), ("thigh", thigh), ("shin", shin)):
            out[f"{n}_{side}"] = lambda s, f=f, e=ends[f"{n}_{side}"], near=near: f(s, *e, near)
        out[f"foot_{side}"] = lambda s, e=ends[f"foot_{side}"], near=near: foot(s, e[0], near)
    return out


def figure(folder):
    d = tomllib.loads((folder / "knight.toml").read_text(encoding="utf8"))
    bones, all_parts = d["bone"], d["part"]
    paint = parts(bones)
    missing = set(paint) ^ set(all_parts)
    if missing:
        sys.exit(f"knight.toml and knight.py do not name the same parts: {', '.join(sorted(missing))}")
    w = max(p["rect"][0] + p["rect"][2] for p in all_parts.values()) + 2
    h = max(p["rect"][1] + p["rect"][3] for p in all_parts.values()) + 2
    color, light = np.zeros((h, w, 4)), np.zeros((h, w, 4)) + [0, 0, 0, 1]
    normal = np.zeros((h, w, 4)) + [0.5, 0.5, 1, 1]
    for n, p in all_parts.items():
        x, y, pw, ph = p["rect"]
        start = bones[p.get("bone", n)]["at"]
        s = Sheet(pw, ph, 4)
        s.x += start[0] - p["pin"][0]
        s.y -= start[1] + p["pin"][1]
        paint[n](s)
        for whole, one in zip((color, normal, light), s.out(1.0, 0.15)):
            if one is not None:
                whole[y : y + ph, x : x + pw] = one
    save_color(folder / "knight.png", color)
    save_normal(folder / "knight_n.png", normal)
    save_glow(folder / "knight_g.png", light)


def main(game):
    folder = Path(game) / "sprites" / "knochen"
    figure(folder)
    court.slab(folder)
    court.wisp(folder)
    court.arches(folder)


if __name__ == "__main__":
    main(sys.argv[1])
