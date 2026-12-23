"""Rennstrecke im Vorgebirge: Streckendatei, Gelände und Berge.
1. python strecke.py grund      tracks/fahrzeug_ring.toml und Gelände ohne Straße -> games/labor/fahrzeug_grund.hgt
2. skald --game labor track heights fahrzeug_ring --from fahrzeug_grund.hgt --to fahrzeug.hgt
3. python strecke.py netze      Modelle fahrzeug_{wiese,hang,berge} aus games/labor/fahrzeug.hgt"""

import os, struct, sys

import numpy as np
from scipy.ndimage import gaussian_filter, map_coordinates
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path[:0] = [HERE, os.path.join(ROOT, "art")]
from skraw import Part, write
from terrain import fbm, ss

GAME = os.path.join(ROOT, "games", "labor")
HALF, STEP = 900.0, 1.5
# x z y Breite Neigung. Gegen den Uhrzeigersinn beginnt es nach Norden (-z), rechts herum
POINTS = """
0 330 1.0 13 0
0 220 0.6 13 0
0 100 0.3 13 0
0 -20 0.4 13 0
0 -140 1.0 13 0
2 -250 2.0 13 0
14 -330 3.2 13 2
58 -388 4.8 13 4
122 -392 6.8 13 4
160 -345 8.4 12 3
172 -280 9.8 12 0
196 -218 11.6 12 -2
248 -188 13.8 12 -3
304 -206 16.4 12 0
346 -254 19.4 12 2
396 -312 22.8 12 0
458 -358 25.6 12 2
532 -366 27.2 12 4
588 -324 27.0 12 4
612 -254 24.6 12 2
618 -170 20.6 12 0
616 -84 16.0 12 0
624 -4 12.2 12 -1
664 58 9.6 12 -1
702 122 7.6 12 2
706 194 5.6 13 5
668 254 4.0 13 7
602 280 3.2 13 7
534 264 3.6 13 5
478 222 5.0 12 2
424 184 6.6 12 -2
362 180 7.8 12 -3
308 212 8.0 12 -3
278 268 7.2 12 0
258 332 5.8 12 2
218 392 4.4 12 4
156 424 3.0 12 4
88 426 2.0 13 4
30 398 1.4 13 3
""".strip()
P = np.array([[float(v) for v in l.split()] for l in POINTS.splitlines()])


def line(n=24):
    """Dichte Punkte der Mittellinie, genau genug für das Gelände"""
    q = np.r_[P[-1:], P, P[:2]]
    t = np.linspace(0, 1, n, endpoint=False)[:, None]
    out = []
    for a, b, c, d in zip(q[:-3], q[1:-2], q[2:-1], q[3:]):
        out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
    return np.concatenate(out)


LINE = line()


def far(x, z):
    """Abstand zur Straße und ihre Höhe, über die nächsten Stücke gemittelt"""
    d, i = cKDTree(LINE[:, :2]).query(np.stack([np.ravel(x), np.ravel(z)], 1), k=24)
    w = 1 / (d + 4) ** 2
    return d[:, 0].reshape(np.shape(x)), ((LINE[i, 2] * w).sum(1) / w.sum(1)).reshape(np.shape(x))


def ground(x, z):
    """Wiesenhügel, die zur Straße hin flach werden, am Rand steigt das Land zu den Bergen"""
    d, road = far(x, z)
    free = ss(14, 130, d)
    y = road + free * (15 * fbm(x * 0.0042 + 1.7, z * 0.0042 + 9, 5) + 3.0 * fbm(x * 0.017, z * 0.017 + 4, 4))
    y = y + ss(6, 40, d) * 0.5 * fbm(x * 0.06, z * 0.06, 4)
    r = np.hypot(x - 330, z - 20)
    return y + 95 * ss(520, 1150, r) * (0.7 + 0.5 * fbm(x * 0.0024, z * 0.0024 + 2, 4))


def save(path, y):
    n = len(y)
    with open(path + ".tmp", "wb") as f:
        f.write(struct.pack("<4sIff", b"SKHF", n, -HALF, STEP) + y.astype("<f4").tobytes())
    os.replace(path + ".tmp", path)


def load(path):
    b = open(path, "rb").read()
    _, n, corner, step = struct.unpack("<4sIff", b[:16])
    return np.frombuffer(b, "<f4", n * n, 16).reshape(n, n), corner, step


TRACK = """# The lab's race track: 3 km in the foothills. The points come from art/labor/fahrzeug/strecke.py
title = "Foothill Ring"
width = 12
shoulder = 3.2
blend = 24
start = 300
height = "fahrzeug.hgt"
sectors = 3
columns = "x z y width bank"
points = \"\"\"
%s
\"\"\"
[grid]
slots = 12
gap = 8
[lines]
edge = 0.14
rubber = 0.75

[[kerb]]
from = "auto"
kind = "ridges"
width = 1.1
height = 0.045

# Pit wall and rail along the straight
[[wall]]
from = 40
to = 560
side = "left"
gap = 5.5
kind = "concrete"
[[wall]]
from = 0
to = 540
side = "right"
gap = 9
kind = "rail"
# Pit lane behind the wall
[[patch]]
from = 120
to = 480
side = "left"
gap = 5.8
width = 15
surface = "asphalt"
# Outside of the first corner: gravel, then tyres
[[patch]]
from = 590
to = 840
side = "left"
gap = 3.4
width = 15
surface = "gravel"
[[wall]]
from = 585
to = 850
side = "left"
gap = 20
kind = "tyres"
[[wall]]
from = 1080
to = 1560
side = "left"
gap = 8
kind = "rail"
[[wall]]
from = 1560
to = 2050
side = "left"
gap = 7
kind = "rail"
[[patch]]
from = 2120
to = 2420
side = "left"
gap = 3.4
width = 12
surface = "gravel"
[[wall]]
from = 2110
to = 2440
side = "left"
gap = 17
kind = "fence"
"""


def grund():
    a = np.arange(int(2 * HALF / STEP) + 1) * STEP - HALF
    # Die Strecke liegt um den Ursprung verschoben, damit die Karte sie ganz fasst
    X, Z = np.meshgrid(a, a, indexing="ij")
    y = ground(X + SHIFT[0], Z + SHIFT[1])
    save(os.path.join(GAME, "fahrzeug_grund.hgt"), y)
    if not os.path.exists(os.path.join(GAME, "fahrzeug.hgt")):
        save(os.path.join(GAME, "fahrzeug.hgt"), y)
    rows = "\n".join("%g %g %g %g %g" % (p[0] - SHIFT[0], p[1] - SHIFT[1], *p[2:]) for p in P)
    os.makedirs(os.path.join(GAME, "tracks"), exist_ok=True)
    open(os.path.join(GAME, "tracks", "fahrzeug_ring.toml"), "w", encoding="utf8", newline="\n").write(TRACK % rows)
    print("Karte", y.shape, y.min(), y.max(), "Strecke", np.linalg.norm(np.diff(LINE[:, :2], axis=0), axis=1).sum())


SHIFT = np.array([330.0, 20.0])


def tile(at, x0, z0, size, step, mat="fahrzeug_wiese"):
    n = int(round(size / step)) + 1
    a = np.linspace(0, size, n)
    X, Z = np.meshgrid(x0 + a, z0 + a, indexing="ij")
    Y = at(X, Z)
    e = step
    N = np.stack([(at(X - e, Z) - at(X + e, Z)) / (2 * e), np.ones_like(X), (at(X, Z - e) - at(X, Z + e)) / (2 * e)], -1).reshape(-1, 3)
    d, _ = far(X + SHIFT[0], Z + SHIFT[1])
    # Zweite Schicht: getretene Erde nahe der Straße und in Flecken
    earth = 0.55 * ss(16, 7, d) + 0.6 * ss(0.30, 0.62, fbm(X * 0.02 + 3, Z * 0.02, 5))
    col = np.stack([np.ones_like(X), np.clip(earth, 0, 1), 0 * X, 0 * X], -1).reshape(-1, 4)
    p = np.stack([X, Y, Z], -1).reshape(-1, 3)
    i = np.arange(n * n).reshape(n, n)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]])
    k = np.arange(len(ring))
    k2, o = (k + 1) % len(ring), n * n
    t = [q[:, [0, 1, 2]], q[:, [0, 2, 3]], np.stack([ring[k], ring[k2], o + k2], 1), np.stack([ring[k], o + k2, o + k], 1)]
    return Part(mat, np.vstack([p, p[ring] - [0, 1.0, 0]]), np.vstack([N, N[ring]]), np.concatenate(t), None, np.vstack([col, col[ring]]))


def netze():
    h, corner, step = load(os.path.join(GAME, "fahrzeug.hgt"))
    at = lambda x, z: map_coordinates(h, [(np.ravel(x) - corner) / step, (np.ravel(z) - corner) / step], order=1, mode="nearest").reshape(np.shape(x))
    near, wide = [], []
    S = 48.0
    for i in range(int(-HALF / S), int(HALF / S)):
        for j in range(int(-HALF / S), int(HALF / S)):
            x, z = i * S, j * S
            d = far(np.array([x + S / 2 + SHIFT[0]]), np.array([z + S / 2 + SHIFT[1]]))[0][0]
            (near if d < 90 else wide).append(tile(at, x, z, S, 1.5 if d < 62 else 3.0 if d < 150 else 8.0))
    write(os.path.join(GAME, "models", "fahrzeug_wiese.skraw"), near)
    write(os.path.join(GAME, "models", "fahrzeug_hang.skraw"), wide)
    berge(at)


def berge(at):
    """Ringe bis 9 km. Die Gipfel stammen aus dem Abtrag des Wetterlabors, weiter und höher gezogen"""
    sys.path.insert(0, os.path.join(HERE, "..", "himmel"))
    import importlib.util

    spec = importlib.util.spec_from_file_location("himmel_form", os.path.join(HERE, "..", "himmel", "form.py"))
    f = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(f)
    n, m = 420, 1800
    inner = HALF - 36
    R = inner * (9000 / inner) ** np.linspace(0, 1, n)
    T = np.linspace(0, 2 * np.pi, m, endpoint=False)
    RR, TT = np.meshgrid(R, T, indexing="ij")
    q = 1 / np.maximum(np.abs(np.cos(TT)), np.abs(np.sin(TT)))
    RR = RR * (1 + (q - 1) * ss(1900, 880, RR))
    X, Z = RR * np.cos(TT), RR * np.sin(TT)
    k = 0.55

    def high(x, z):
        r = np.hypot(x, z)
        edge = np.clip(np.maximum(np.abs(x), np.abs(z)), 1, None)
        c = np.minimum(1, (HALF - 38) / edge)
        rim = at(x * c, z * c)
        peak = f.grob(x * k, z * k) * 1.35 + 40 * fbm(x * 0.004, z * 0.004, 5) + 6 * fbm(x * 0.03, z * 0.03, 4)
        return rim + (np.maximum(peak, 0) - 0.4 * rim) * ss(HALF, 3000, r)

    Y = high(X, Z)
    Y[np.maximum(np.abs(X), np.abs(Z)) < HALF - 37] -= 0.8
    e = np.maximum(RR * 0.003, 2.0)
    nx, nz = (high(X - e, Z) - high(X + e, Z)) / (2 * e), (high(X, Z - e) - high(X, Z + e)) / (2 * e)
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
    t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    pos = np.stack([X, Y, Z], -1).reshape(-1, 3)
    if np.cross(pos[t[0, 1]] - pos[t[0, 0]], pos[t[0, 2]] - pos[t[0, 0]])[1] < 0:
        t = t[:, ::-1]
    steep = np.hypot(nx, nz)
    grass = ss(0.95, 0.5, steep + 0.35 * fbm(X * 0.007, Z * 0.007, 5)) * ss(1000, 520, Y + 140 * fbm(X * 0.0025, Z * 0.0025, 4))
    ao = np.clip(0.82 + (Y - gaussian_filter(Y, 5, mode="nearest")) / RR * 14, 0.45, 1)
    col = np.stack([ao, 0 * ao, 0.5 + 0 * ao, grass], -1).reshape(-1, 4)
    write(os.path.join(GAME, "models", "fahrzeug_berge.skraw"), [Part("fahrzeug_berg", pos, np.stack([nx, 0 * nx + 1, nz], -1).reshape(-1, 3), t, None, col)])


if __name__ == "__main__":
    for n in sys.argv[1:]:
        globals()[n]()
