"""Netze aus der Höhe: Boden in Kacheln, Flusseis, Bergkranz, dazu die Laufhöhen"""

import struct

import numpy as np
from scipy.ndimage import gaussian_filter, map_coordinates

from orte import ROOT
from plan import BRUECKE, BURG, EIS_Y, FLUSS_B, HAEUSER, TEMPEL, bruecke_y, fluss_x
from skraw import Part, write
from terrain import fbm, ss
from .form import TREE, fields, grob

OUT = ROOT + "/cache/art/"


def patch(x0, z0, size, step, skirt=0.6):
    n = int(round(size / step)) + 1
    a = np.linspace(0, size, n)
    X, Z = np.meshgrid(x0 + a, z0 + a, indexing="ij")
    e = min(step, 0.06)
    Xe, Ze = np.meshgrid(np.r_[x0 - e, x0 + a, x0 + size + e], np.r_[z0 - e, z0 + a, z0 + size + e], indexing="ij")
    Y, so, pk, em = fields(X, Z)
    nx = -(fields(X + e, Z)[0] - fields(X - e, Z)[0]) / (2 * e)
    nz = -(fields(X, Z + e)[0] - fields(X, Z - e)[0]) / (2 * e)
    N = np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3)
    so = np.maximum(
        so, 0.9 * ss(0.95, 1.5, np.hypot(nx, nz) + 0.5 * fbm(X * 0.3, Z * 0.3, 4))
    )  # an Steilhängen hält kein Schnee
    # Mulden dunkler. Der weite Blick braucht die Nachbarn, sonst sieht man den Rand jeder Kachel
    w = 3.0
    g = np.arange(-w, size + w + 0.1, 0.2)
    gx, gz = np.meshgrid(x0 + g, z0 + g, indexing="ij")
    weit = map_coordinates(
        gaussian_filter(fields(gx, gz)[0], 4.5, mode="nearest"), [(X - x0 + w) / 0.2, (Z - z0 + w) / 0.2], order=1
    )
    rand = np.minimum(np.minimum(X - x0, x0 + size - X), np.minimum(Z - z0, z0 + size - Z))
    k = max(int(round(0.9 / step)), 1)
    hell = np.clip(
        1 + (Y - weit) * 2.6 + (Y - gaussian_filter(Y, max(k / 4, 0.6), mode="nearest")) * 6 * ss(0, 0.7, rand), 0.45, 1
    )
    p = np.stack([X, Y, Z], -1).reshape(-1, 3)
    c = np.stack([hell, so, pk, em], -1).reshape(-1, 4)
    i = np.arange(n * n).reshape(n, n)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]])
    m = len(ring)
    s = p[ring] - [0, skirt, 0]
    k = np.arange(m)
    k2 = (k + 1) % m
    o = n * n
    t = np.concatenate([t, np.stack([ring[k], ring[k2], o + k2], 1), np.stack([ring[k], o + k2, o + k], 1)])
    return Part("terrain", np.vstack([p, s]), np.vstack([N, N[ring]]), t, None, np.vstack([c, c[ring]]))


def eis():
    s = np.arange(-200, 200, 0.13)
    u = np.linspace(-FLUSS_B - 2.2, FLUSS_B + 2.2, 118)
    U, Z = np.meshgrid(u, s, indexing="ij")
    X = fluss_x(Z) + U

    def h(X, Z):
        r = fbm(X * 0.35, Z * 0.35, 5, 0.5, True)
        return (
            EIS_Y
            + 0.045 * fbm(X * 0.25, Z * 0.25, 4)
            - 0.05 * np.clip(r - 0.72, 0, 1) * 3
            + 0.012 * fbm(X * 2, Z * 2, 4)
        )

    Y = h(X, Z)
    e = 0.05
    N = np.stack([-(h(X + e, Z) - h(X - e, Z)) / (2 * e), np.ones_like(X), -(h(X, Z + e) - h(X, Z - e)) / (2 * e)], -1)
    a, b = X.shape
    i = np.arange(a * b).reshape(a, b)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    schnee = ss(0.02, 0.34, fbm(X * 0.11 + 3, Z * 0.11, 5, 0.6) + 0.35 * ss(FLUSS_B - 2.5, FLUSS_B + 0.8, np.abs(U)))
    C = np.stack([np.ones_like(X), schnee, 0.5 + 0.5 * fbm(X * 0.5, Z * 0.5, 3), 0 * X], -1)
    write(
        OUT + "models/flusseis.skraw",
        [Part("flusseis", np.stack([X, Y, Z], -1).reshape(-1, 3), N.reshape(-1, 3), t, None, C.reshape(-1, 4))],
    )


def berge():
    R = np.concatenate([np.linspace(168, 260, 110), 260 * np.exp(np.linspace(0, np.log(2600 / 260), 420))[1:]])
    th = np.linspace(0, 2 * np.pi, 2000, endpoint=False)
    RR, T = np.meshgrid(R, th, indexing="ij")

    def mh(x, z):
        r = np.hypot(x, z)
        inner = grob(x * np.minimum(1, 198 / r), z * np.minimum(1, 198 / r))[0]
        a = np.arctan2(z, x)
        wall = 0.55 + 0.35 * np.sin(a * 2 + 2.4) + 0.25 * np.sin(a * 3 + 0.4)
        offen = 1 - 0.75 * np.exp(-(((a - np.pi / 2 + 0.25) / 0.38) ** 2))
        m = (ss(190, 900, r) * (230 + 210 * wall) + ss(700, 2000, r) * 330) * offen
        wx, wz = x + 110 * fbm(x * 0.0026 + 7, z * 0.0026, 4), z + 110 * fbm(x * 0.0026, z * 0.0026 + 9, 4)
        q = lambda f, o, g: fbm(wx * f, wz * f, o, g, True)
        big = np.clip(q(0.0019, 3, 0.40) * 0.62 + 0.42, 0, 1)
        rid = np.clip(q(0.0052, 7, 0.46) * 0.5 + 0.5, 0, 1)
        h = m * (0.10 + 0.78 * big**1.5 * (0.55 + 0.45 * rid) + 0.10 * rid * big) + ss(190, 420, r) * 14 * fbm(
            x * 0.024, z * 0.024, 6, 0.55, True
        )
        return inner + h * 1.05 - 3.0 * ss(200, 172, r)

    X, Z = RR * np.cos(T), RR * np.sin(T)
    Y = mh(X, Z)
    e = np.maximum(RR * 0.002, 0.3)
    nx = -(mh(X + e, Z) - mh(X - e, Z)) / (2 * e)
    nz = -(mh(X, Z + e) - mh(X, Z - e)) / (2 * e)
    n, m = X.shape
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
    t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    pos = np.stack([X, Y, Z], -1).reshape(-1, 3)
    fn = np.cross(pos[t[0, 1]] - pos[t[0, 0]], pos[t[0, 2]] - pos[t[0, 0]])
    t = t if fn[1] > 0 else t[:, ::-1]
    ao = np.clip(0.75 + (Y - (np.roll(Y, 9, 1) + np.roll(Y, -9, 1)) / 2) / RR * 6, 0.4, 1)
    write(
        OUT + "models/talberge.skraw",
        [
            Part(
                "mountain",
                pos,
                np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3),
                t,
                None,
                np.stack([ao, 0 * ao, 0 * ao + 0.5, 0 * ao], -1).reshape(-1, 4),
            )
        ],
    )


def boden():
    from concurrent.futures import ProcessPoolExecutor

    S = 10
    J = []
    H = np.array([(h[1], h[2]) for h in HAEUSER])
    for i in range(-20, 20):
        for j in range(-20, 20):
            cx, cz = i * S + 5.0, j * S + 5.0
            d = min(t.query((cx, cz))[0] for t in TREE)
            h = np.hypot(*(H - [cx, cz]).T).min()
            f = abs(cx - float(fluss_x(cz)))
            b = np.hypot(cx - BURG[0], cz - BURG[1])
            near = d < 9 and cz < 130
            mid = d < 32 or h < 20 or f < 18 or np.hypot(cx - TEMPEL[0], cz - TEMPEL[1]) < 32
            J.append(
                (float(i * S), float(j * S), S, 0.07 if near else 0.16 if mid else 0.30 if b < 60 or d < 75 else 0.7)
            )
    with ProcessPoolExecutor(4) as ex:
        V = list(ex.map(patch, *zip(*J), chunksize=6))
    write(OUT + "models/tal.skraw", V)


def hoehen():
    """Laufhöhe: wie das Gelände, aber mit Eis und Brücke, damit Figuren darauf gehen können"""
    a = np.arange(-200, 200.01, 0.25)
    X, Z = np.meshgrid(a, a, indexing="ij")
    Y = np.maximum(fields(X, Z)[0], np.where(np.abs(X - fluss_x(Z)) < FLUSS_B + 2, EIS_Y, -99))
    m = (np.abs(X - BRUECKE[0]) < BRUECKE[2] + 0.6) & (np.abs(Z - BRUECKE[1]) < 1.75)
    Y = np.where(m, np.maximum(Y, bruecke_y(X)), Y).astype("<f4")
    open(OUT + "tal.hgt", "wb").write(struct.pack("<4sIff", b"SKHF", len(a), -200.0, 0.25) + Y.tobytes())
    print("Höhen", Y.shape, Y.min(), Y.max(), flush=True)
