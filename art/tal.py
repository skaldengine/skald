"""Gelände von Weltenflug: Tal, Flusseis, Bergkranz und Laufhöhen. -> cache/art/models/{tal,flusseis,talberge}.skraw,
cache/art/tal.hgt.  python art/tal.py"""

import numpy as np, os, sys, struct

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skraw import Part, write
from terrain import fbm, ss
from plan import *
from scipy.spatial import cKDTree
from scipy.ndimage import gaussian_filter, map_coordinates

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = ROOT + "/cache/art/"
W = [spline(p, 0.25) for p in (WEG, GASSE, STEG)]
TREE = [cKDTree(w) for w in W]
TAN = np.gradient(W[0], axis=0)
TAN /= np.linalg.norm(TAN, axis=1)[:, None]
PF = np.vstack([spline(p, 0.25) for p in pfade()])
PT = cKDTree(PF)


def wege(x, z):
    q = np.stack([x.ravel(), z.ravel()], 1)
    d0, i = TREE[0].query(q)
    side = ((q - W[0][i]) * np.stack([-TAN[i, 1], TAN[i, 0]], 1)).sum(1)
    d = np.minimum(d0, np.minimum(TREE[1].query(q)[0] + 0.5, TREE[2].query(q)[0] + 0.9))
    return d.reshape(x.shape), d0.reshape(x.shape), side.reshape(x.shape)


def grob(x, z):
    """Große Formen ohne Kleinkram"""
    f = x - fluss_x(z)
    west = ss(-42, -150, x + 8 * fbm(x * 0.02, z * 0.02, 3))
    ost = ss(58, 165, x + 8 * fbm(x * 0.02 + 5, z * 0.02, 3))
    nord = ss(-52, -88, z + 0.0 * x)
    y = (
        1.6 * fbm(x * 0.018, z * 0.018, 4) * ss(10, 60, np.hypot(x + 4, z - 8))
        + west * (46 + 22 * fbm(x * 0.016 + 3, z * 0.016, 5))
        + ost * (40 + 24 * fbm(x * 0.017 + 9, z * 0.017, 5))
    )
    y = y * (1 - 0.55 * nord) + nord * (TEMPEL[2] + 5 * ss(30, 90, np.abs(x)) * (1 + fbm(x * 0.03, z * 0.03, 4)))
    y = y + ss(-125, -200, z) * (16 + 14 * fbm(x * 0.02, z * 0.02 + 3, 5))
    t = np.hypot(x - TEMPEL[0], z - TEMPEL[1])
    y = y + (TEMPEL[2] - y) * ss(27, 15, t)
    b = np.hypot(x - BURG[0], (z - BURG[1]) * 1.05) + 4.5 * fbm(x * 0.05, z * 0.05, 4)
    k = ss(BURG[3] + 20, BURG[3] + 1, b) ** 0.8
    y = y + (BURG[2] + 0.8 * fbm(x * 0.1, z * 0.1, 3) - y) * k
    s = 4 * k * (1 - k)
    y = y + s * (
        6.5 * fbm(x * 0.085, z * 0.085, 6, 0.55, True) + 2.2 * np.sin(y * 0.75 + 2 * fbm(x * 0.06, z * 0.06, 3))
    )
    u = np.hypot(x - TURM[0], z - TURM[1]) + 2 * fbm(x * 0.09, z * 0.09, 3)
    y = y + (TURM[2] - y) * ss(TURM[3] + 13, TURM[3] - 3, u)
    return y, f


def fields(x, z):
    """Höhe und Masken (Erde, festgetreten, Glut)"""
    y, f = grob(x, z)
    d, d0, side = wege(x, z)
    wob = 0.7 * fbm(x * 0.35, z * 0.35, 4)
    nah = ss(13, 3, d)
    y = y * (1 - 0.0 * nah)
    # Vom Wind geformter Schnee: lange Wellen mit scharfer Kante, Buckel über Steinen und Büschen
    g = PT.query(np.stack([x.ravel(), z.ravel()], 1))[0].reshape(x.shape)
    a, b = 0.93 * x + 0.37 * z, -0.37 * x + 0.93 * z
    frei = (
        ss(1.4, 4.5, np.minimum(d, g + 0.6) + wob * 0.6)
        * ss(5.5, 9.0, np.min([np.hypot(x - h[1], z - h[2]) for h in HAEUSER], 0))
        * ss(19, 25, np.hypot(x - TEMPEL[0], z - TEMPEL[1]))
    )
    w = a * 0.36 + 1.3 * fbm(x * 0.09, z * 0.09, 4) + 0.25 * fbm(b * 0.5, a * 0.2, 3)
    w = w - np.floor(w)
    duene = np.where(w < 0.74, (w / 0.74) ** 1.7, 1 - ss(0, 1, (w - 0.74) / 0.26)) * ss(
        -0.35, 0.35, fbm(x * 0.055 + 4, z * 0.055, 4)
    )
    y = y + frei * (
        0.30 * duene
        + 0.46 * np.clip(fbm(x * 0.40 + 2, z * 0.40, 4, 0.5) - 0.08, 0, 1)
        + 0.10 * np.abs(fbm(a * 0.7, b * 2.2, 4))
    )
    rau = 1 - 0.85 * ss(7, 1.5, d + wob)
    y = (
        y
        + (1.15 * fbm(x * 0.075, z * 0.075, 5) + 0.38 * np.clip(fbm(x * 0.22 + 9, z * 0.22, 5, 0.55), -0.35, 1))
        * rau
        * ss(6, 20, np.hypot(x - TEMPEL[0], z - TEMPEL[1]) - 9)
        + 0.055 * fbm(x * 0.6, z * 0.6, 4)
    )
    for _, hx, hz, _ in HAEUSER:
        r = np.hypot(x - hx, z - hz)
        y = y + (grob(np.array([[float(hx)]]), np.array([[float(hz)]]))[0][0, 0] - y) * ss(8.8, 5.6, r)
    r = np.hypot(x - PLATZ[0], z - PLATZ[1])
    platz = ss(PLATZ[2] + 2.5, PLATZ[2] - 1.5, r + 1.5 * wob)
    y = y * (1 - 0.8 * platz) + 0.8 * platz * grob(x, z)[0]
    # Flussbett mit Böschung, dahinter leicht aufgeworfener Uferschnee
    u = np.abs(f) + 1.1 * fbm(x * 0.13, z * 0.13, 4)
    y = y + 0.35 * np.exp(-(((u - FLUSS_B - 3.4) / 1.3) ** 2))
    y = y + (EIS_Y - 1.0 - y) * ss(FLUSS_B + 3.0, FLUSS_B - 0.8, u) * (z > -400)
    # Brückenrampen
    bx = np.abs(x - BRUECKE[0])
    ramp = (
        ss(BRUECKE[2] + 9, BRUECKE[2] - 0.5, bx)
        * ss(BRUECKE[2] - 3.4, BRUECKE[2] - 1.6, bx)
        * ss(4.6, 2.3, np.abs(z - BRUECKE[1]))
    )
    y = y + (-0.12 - y) * ramp
    # Fahrspuren: zwei Rinnen, dazwischen Schnee
    spur = (
        np.exp(-(((np.abs(side + 0.25 * fbm(x * 0.12, z * 0.12, 3)) - 0.62) / 0.17) ** 2))
        * ss(3, 1.2, d0)
        * (d0 < 4)
        * (0.7 + 0.5 * fbm(x * 0.7, z * 0.7, 3))
    )
    y = y - 0.055 * spur - 0.05 * ss(2.1, 0.5, d + wob * 0.5)
    # Trampelpfade und unzählige alte Fußspuren
    tr = ss(0.95, 0.30, g + 0.35 * wob)
    y = y - 0.085 * tr
    tritt = np.maximum(tr, np.maximum(ss(2.7, 1.0, d + 0.6 * wob), 0.85 * platz))
    m = fbm(x * 2.1 + 7, z * 2.1, 3, 0.6)
    y = y - 0.034 * tritt * np.clip(m * 2.4, 0, 1) + 0.02 * tritt * np.clip(-m * 2, 0, 1)
    y = y + 0.016 * fbm(x * 2.7, z * 2.7, 4) + 0.0035 * fbm(x * 12, z * 12, 3)
    fl = fbm(x * 0.42 + 31, z * 0.42, 5)
    soil = np.maximum(
        0.75 * spur * ss(-0.25, 0.3, fl), 0.8 * ss(0.10, 0.48, fl) * np.maximum(ss(2.6, 0.5, d), 0.8 * platz)
    )
    soil = np.maximum(soil, 0.8 * ss(FLUSS_B + 0.8, FLUSS_B - 0.2, u))
    soil = np.maximum(soil, 0.85 * tr * ss(-0.05, 0.35, fbm(x * 0.9 + 3, z * 0.9, 4)))
    gras = frei * ss(0.42, 0.62, fbm(x * 0.16 + 40, z * 0.16, 5, 0.55) + 0.5 * (1 - duene) * 0)
    soil = np.maximum(soil, 0.75 * gras)
    feuer = np.hypot(x - PLATZ[0], z - PLATZ[1])
    melt = ss(1.6, 0.6, feuer + 0.45 * fbm(x * 1.6, z * 1.6, 5))
    soil = np.maximum(soil, melt)
    em = ss(0.48, 0.16, feuer + 0.12 * fbm(x * 6, z * 6, 3))
    y = y - 0.07 * melt
    pack = np.maximum(0.9 * ss(2.4, 0.7, d + 0.7 * fbm(x * 0.5, z * 0.5, 4)), 0.75 * platz)
    pack = np.maximum(pack, 0.45 * ss(20, 9, np.hypot(x - TEMPEL[0], z - TEMPEL[1]) + 3 * fbm(x * 0.2, z * 0.2, 4)))
    return y, soil, np.maximum(pack, 0.85 * tr), em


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


if __name__ == "__main__":
    A = sys.argv[1:] or ["hoehen", "eis", "berge", "boden"]
    for n in A:
        globals()[n]()
