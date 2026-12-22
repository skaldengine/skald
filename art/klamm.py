"""Die Klamm: Gelände, Steinpfad, Karstgipfel und die Szene selbst. Felsen und Pflanzen kommen aus scripts/klamm.py.
-> games/klamm/models/{klamm,pfad,gipfel}.skraw, games/klamm/klamm.hgt, games/klamm/scenes/klamm.toml
python art/klamm.py [hoehen] [terrain] [pfad] [module] [gipfel] [wiese] [klang] [szene]"""

import numpy as np, os, sys, struct

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skraw import Part, write
from terrain import fbm, ss
from scipy.ndimage import gaussian_filter, map_coordinates
from scipy.spatial import cKDTree

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SPIEL = ROOT + "/games/klamm/"
POOL = (0.0, -36.0, 17.0)
STATUE = (-0.6, -36.0)
FAELLE = [
    dict(name="fall_rechts", x=10.2, z=-50.5, oben=15.2, b=5.4),
    dict(name="fall_links", x=-11.6, z=-46.5, oben=17.8, b=2.4),
]


def fluss_x(z):
    return (5.2 * np.sin((z + 12) * 0.047) + 1.6 * np.sin(z * 0.13 + 1)) * ss(-30, -8, z)


def breite(z):
    return 7.6 + 1.5 * np.sin(z * 0.09 + 2) + 1.1 * np.sin(z * 0.21)


def spiegel(z):
    return (
        -0.62 * ss(-20.5, -16.5, z)
        - 0.5 * ss(3, 7, z)
        - 0.62 * ss(31, 36, z)
        - 0.5 * ss(64, 70, z)
        - 0.006 * np.clip(z + 20, 0, 200)
    )


def pfad_x(z):
    return fluss_x(z) - breite(z) / 2 - 3.6 - 0.9 * np.sin(z * 0.11 + 0.6)


# Vom Ende der Platten am linken Ufer des Kessels entlang, durch den schmalen Fall in die Grotte: x, z, Höhe
UFER = np.array(
    [
        (-8.75, -18, 0.92),
        (-8.95, -21, 1.05),
        (-9.7, -24.5, 0.95),
        (-11.0, -28, 0.78),
        (-12.45, -32, 0.60),
        (-13.1, -36, 0.46),
        (-13.3, -39.6, 0.36),
        (-12.9, -42.6, 0.25),
        (-11.9, -44.8, 0.20),
        (-11.6, -46.6, 0.22),
        (-11.6, -49, 0.30),
        (-11.9, -52, 0.42),
        (-13.2, -55.6, 0.60),
        (-16.2, -58.6, 0.80),
        (-20.5, -60.2, 1.0),
        (-25.0, -60.4, 1.1),
    ]
)
_l = np.r_[0, np.cumsum(np.hypot(*np.diff(UFER[:, :2], axis=0).T))]


def _glatt(n=0.1):
    s = np.arange(0, _l[-1], n)
    return s, np.stack([gaussian_filter(np.interp(s, _l, UFER[:, a]), 9, mode="nearest") for a in range(3)], 1)


UFER_S, UFER_P = _glatt()
UFER_N = np.gradient(UFER_P[:, :2], axis=0)
UFER_N /= np.linalg.norm(UFER_N, axis=1, keepdims=True)
UFER_BAUM = cKDTree(UFER_P[:, :2])
MUND = -45.75


def ufer(x, z):
    """Abstand zum Uferweg und seine Höhe dort"""
    d, i = UFER_BAUM.query(np.stack([np.ravel(x), np.ravel(z)], 1), distance_upper_bound=6)
    ok = np.isfinite(d)
    i = np.where(ok, i, 0)
    return np.where(ok, d, 9.0).reshape(np.shape(x)), UFER_P[i, 2].reshape(np.shape(x))


# Karstnadeln: x, z, Radius, Höhe über dem Hochwald
TUERME = [
    (-66, -205, 24, 92),
    (30, -262, 28, 150),
    (4, -372, 36, 215),
    (104, -214, 22, 88),
    (-150, -262, 32, 130),
    (150, -345, 38, 175),
    (78, -430, 40, 215),
    (-120, -440, 42, 205),
    (-215, -120, 30, 100),
    (215, -140, 32, 118),
    (240, -300, 40, 160),
    (-255, -290, 40, 170),
    (-230, 60, 34, 110),
    (235, 60, 30, 105),
    (46, 250, 28, 128),
    (-38, 330, 36, 176),
    (112, 380, 36, 165),
    (-120, 270, 30, 120),
]


def abstand(x, z):
    """Entfernung zur Wand (negativ = im Tal) und zum Fluss"""
    d = x - fluss_x(z)
    w = np.where(d < 0, 13.5 + 2.5 * np.sin(z * 0.07 + 1), 9.5 + 2.0 * np.sin(z * 0.083 + 3))
    rand = np.where(z > POOL[1], np.abs(d) - w, 99)
    p = np.hypot(x - POOL[0], (z - POOL[1]) * 1.12) - POOL[2]
    k = 6.0
    h = np.clip(0.5 + 0.5 * (p - rand) / k, 0, 1)
    return p * (1 - h) + rand * h - k * h * (1 - h), d


def grob(x, z):
    D, d = abstand(x, z)
    D = D + 2.6 * fbm(x * 0.07, z * 0.07, 4) + 0.7 * fbm(x * 0.3, z * 0.3, 3)
    wy = spiegel(z)
    w = breite(z)
    boden = wy + 0.75 + 1.5 * ss(-9, 2, D) + 0.35 * fbm(x * 0.16, z * 0.16, 4)
    t = ss(-2.0, 1.6, w / 2 - np.abs(d) + 0.5 * fbm(x * 0.5, z * 0.5, 3))
    pool = ss(1.5, -3.5, np.hypot(x - POOL[0], (z - POOL[1]) * 1.12) - POOL[2] + 3 + 0.8 * fbm(x * 0.25, z * 0.25, 4))
    t = np.where(z < POOL[1] + 4, 0, t)
    t = np.maximum(t, pool)
    tief = wy - 1.05 - 0.35 * fbm(x * 0.3, z * 0.3, 4) - 0.5 * pool
    y = boden + (tief - boden) * t
    # Wand in Stufen, oben Hochwald, der nach außen ansteigt
    hoch = 25 + 5 * fbm(x * 0.02, z * 0.02, 4) + ss(18, 90, D) * (16 + 12 * fbm(x * 0.015 + 5, z * 0.015, 4))
    steil = 7 + 6 * ss(-36, -16, z)
    u = np.clip(D / steil, 0, 1)
    st = u + 0.055 * np.sin(u * 19 + 3 * fbm(x * 0.05, z * 0.05, 3))
    y = y + (hoch - y) * ss(0, 1, np.clip(st, 0, 1))
    y = y + ss(1, 6, D) * (1.6 * fbm(x * 0.12, z * 0.12, 5, 0.55, True) + 0.6 * fbm(x * 0.4, z * 0.4, 4))
    # Zulauf der Wasserfälle: Rinnen im Hochland, senkrechte Kante
    for f in FAELLE:
        k = ss(
            f["b"] * 0.5 + 2.2,
            f["b"] * 0.5 - 0.2,
            np.abs(x - f["x"] - 1.6 * np.sin((z - f["z"]) * 0.09) * ss(0, -12, z - f["z"]))
            + 0.5 * fbm(x * 0.4, z * 0.4, 3),
        )
        hin = ss(f["z"] + 1.2, f["z"] - 0.4, z)
        y = y + (f["oben"] - 0.75 - 0.03 * (f["z"] - z) - y) * k * hin * (z < f["z"] + 3)
        vor = k * ss(f["z"] - 0.2, f["z"] + 1.4, z) * ss(f["z"] + 9, f["z"] + 5, z)
        y = y + (np.minimum(y, -1.6) - y) * vor
    return y, D, d, t


def felder(x, z):
    y, D, d, t = grob(x, z)
    px = np.abs(x - pfad_x(z))
    auf = ss(-24, -19, z)
    weg = ss(2.4, 1.1, px + 0.5 * fbm(x * 0.4, z * 0.4, 3)) * auf
    frei = 1 - weg
    y = y + frei * (0.16 * fbm(x * 0.7, z * 0.7, 4) + 0.05 * fbm(x * 2.3, z * 2.3, 4)) + 0.012 * fbm(x * 6, z * 6, 3)
    ud, uy = ufer(x, z)
    uw = ss(1.9, 0.95, ud + 0.35 * fbm(x * 0.5, z * 0.5, 3)) * ss(-18.5, -21, z) * ss(MUND - 0.15, MUND + 0.25, z)
    y = y + (uy + 0.03 * fbm(x * 1.3, z * 1.3, 3) - 0.05 - y) * uw
    weg = np.maximum(weg, uw * 0.8)
    nass = np.abs(d) - breite(z) / 2
    ufer_ = ss(2.6, 0.2, nass + 1.1 * fbm(x * 0.35, z * 0.35, 4)) * (D < 3)
    kies = np.maximum(ufer_, np.maximum(t, 0.75 * ss(0.28, 0.5, fbm(x * 0.21 + 9, z * 0.21, 4)) * (1 - ss(0, 6, D))))
    kies = np.maximum(kies * (1 - 0.6 * weg), 0)
    moos = np.clip(ss(-0.18, 0.35, fbm(x * 0.33 + 30, z * 0.33, 5) + 0.25 * ss(-8, 3, D)) * (1 - t), 0, 1)
    return y, kies, moos


def kachel(x0, z0, size, step, skirt=0.6):
    n = int(round(size / step)) + 1
    a = np.linspace(0, size, n)
    X, Z = np.meshgrid(x0 + a, z0 + a, indexing="ij")
    e = min(step, 0.08)
    Y, so, mo = felder(X, Z)
    nx = -(felder(X + e, Z)[0] - felder(X - e, Z)[0]) / (2 * e)
    nz = -(felder(X, Z + e)[0] - felder(X, Z - e)[0]) / (2 * e)
    N = np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3)
    w = 3.0
    g = np.arange(-w, size + w + 0.1, 0.25)
    gx, gz = np.meshgrid(x0 + g, z0 + g, indexing="ij")
    weit = map_coordinates(
        gaussian_filter(felder(gx, gz)[0], 4, mode="nearest"), [(X - x0 + w) / 0.25, (Z - z0 + w) / 0.25], order=1
    )
    hell = np.clip(1 + (Y - weit) * 0.9, 0.4, 1)
    p = np.stack([X, Y, Z], -1).reshape(-1, 3)
    c = np.stack([hell, so, mo, 0 * so], -1).reshape(-1, 4)
    i = np.arange(n * n).reshape(n, n)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    mi = p[t].mean(1)
    t = t[~((np.abs(mi[:, 0] + 11.6) < 1.95) & (mi[:, 2] < MUND + 0.35) & (mi[:, 2] > MUND - 2.5) & (mi[:, 1] < 4.4))]
    ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]])
    m = len(ring)
    s = p[ring] - [0, skirt, 0]
    k = np.arange(m)
    k2 = (k + 1) % m
    o = n * n
    t = np.concatenate([t, np.stack([ring[k], ring[k2], o + k2], 1), np.stack([ring[k], o + k2, o + k], 1)])
    return Part("terrain", np.vstack([p, s]), np.vstack([N, N[ring]]), t, None, np.vstack([c, c[ring]]))


def boden():
    from concurrent.futures import ProcessPoolExecutor

    S = 10
    J = []
    for i in range(-12, 12):
        for j in range(-12, 12):
            gx, gz = np.meshgrid(i * S + np.arange(1, 10, 2.0), j * S + np.arange(1, 10, 2.0))
            D = abstand(gx, gz)[0].min()
            J.append((float(i * S), float(j * S), S, 0.085 if D < 0 and j < 6 else 0.14 if D < 12 else 0.5))
    with ProcessPoolExecutor(4) as ex:
        V = list(ex.map(kachel, *zip(*J), chunksize=6))
    write(SPIEL + "models/klamm.skraw", V)
    print("Boden", sum(len(v.tris) for v in V), flush=True)


def hoehen():
    a = np.arange(-120, 120.01, 0.25)
    X, Z = np.meshgrid(a, a, indexing="ij")
    Y = felder(X, Z)[0] + 0.045 * ss(1.9, 1.5, np.abs(X - pfad_x(Z))) * ss(-24, -22, Z) * ss(75, 73, Z)
    ud, uy = ufer(X, Z)
    Y = np.where((ud < 1.25) & (Z < MUND + 0.4), uy, Y).astype("<f4")
    open(SPIEL + "klamm.hgt", "wb").write(struct.pack("<4sIff", b"SKHF", len(a), -120.0, 0.25) + Y.tobytes())
    print("Höhen", Y.shape, Y.min(), Y.max(), flush=True)


def boden_y(x, z):
    return felder(np.asarray(x, float), np.asarray(z, float))[0]


def pfad():
    """Alte Steinplatten: unregelmäßige Vielecke, gekippt, abgetreten, manche fehlen"""
    r = np.random.default_rng(4)
    from scipy.spatial import Voronoi

    P = []
    s = np.arange(-22, 74, 0.62)
    for k, z in enumerate(s):
        for u in np.arange(-1.55, 1.6, 0.74):
            P.append((u + (k % 2) * 0.33 + r.uniform(-0.2, 0.2), z + r.uniform(-0.2, 0.2)))
    # Uferweg: Länge am Weg statt z, weit weg abgelegt
    for k, l in enumerate(np.arange(2.6, 29.5, 0.62)):
        for u in np.arange(-1.55, 1.6, 0.74):
            P.append((u + (k % 2) * 0.33 + r.uniform(-0.2, 0.2), 1000 + l + r.uniform(-0.2, 0.2)))
    P = np.array(P)
    V = Voronoi(P)
    teile = []
    for i, (u, z) in enumerate(P):
        reg = V.regions[V.point_region[i]]
        if -1 in reg or len(reg) < 4:
            continue
        am_ufer = z > 900
        rand = abs(u) / (1.25 if am_ufer else 1.6)
        weg = (
            (0.10 if not am_ufer else 0.22)
            + 0.55 * rand**3
            + 0.35 * ss(0.1, 0.4, fbm(np.array(u * 0.4), np.array(z * 0.25 + 3), 3))
        )
        if r.random() < weg:
            continue
        q = V.vertices[reg]
        if np.abs(q - P[i]).max() > 1.3:
            continue
        c = q.mean(0)
        w = np.arctan2(q[:, 1] - c[1], q[:, 0] - c[0])
        q = q[np.argsort(w)]
        # Umriss fein abtasten, Ecken rund, Kanten ausgebrochen
        L = np.vstack(
            [
                q[j] + (q[(j + 1) % len(q)] - q[j]) * np.linspace(0, 1, 10, endpoint=False)[:, None]
                for j in range(len(q))
            ]
        )
        L = np.stack([gaussian_filter(L[:, a], 1.6, mode="wrap") for a in (0, 1)], 1) - c
        m = len(L)
        L *= (0.93 + 0.05 * fbm(L[:, 0] * 5 + i, L[:, 1] * 5, 3))[:, None]
        H = 0.16
        ringe = [(1.0, -H), (1.0, -0.035), (0.975, -0.010), (0.93, 0.0), (0.72, 0.002), (0.48, 0.003), (0.24, 0.002)]
        X = []
        for f, h in ringe:
            X.append(np.column_stack([L[:, 0] * f, np.full(m, h), L[:, 1] * f]))
        X.append([[0, 0.002, 0]])
        X = np.vstack(X)
        ob = X[:, 1] > -0.03
        X[ob, 1] += 0.010 * fbm(X[ob, 0] * 4 + i * 3.1, X[ob, 2] * 4, 4) - 0.012 * ss(
            0.35, 0, np.hypot(X[ob, 0], X[ob, 2])
        )
        T = []
        for a in range(len(ringe) - 1):
            o, p = a * m, (a + 1) * m
            j = np.arange(m)
            j2 = (j + 1) % m
            T += [np.stack([o + j, p + j, p + j2], 1), np.stack([o + j, p + j2, o + j2], 1)]
        o = (len(ringe) - 1) * m
        j = np.arange(m)
        T.append(np.stack([o + j, np.full(m, len(X) - 1), o + (j + 1) % m], 1))
        T = np.concatenate(T)
        kx, kz = r.normal(0, 0.035, 2)
        R = np.array([[1, -kx, 0], [kx, 1, -kz], [0, kz, 1]])
        X = X @ R.T
        wx, wz = c[0] + float(pfad_x(np.array(c[1]))), c[1]
        if am_ufer:
            j = min(np.searchsorted(UFER_S, c[1] - 1000), len(UFER_S) - 1)
            tx, tz = UFER_N[j]
            nx, nz = -tz, tx
            X = np.column_stack([X[:, 0] * nx + X[:, 2] * tx, X[:, 1], X[:, 0] * nz + X[:, 2] * tz])
            wx, wz = UFER_P[j, 0] + nx * c[0], UFER_P[j, 1] + nz * c[0]
        X = X + [
            wx,
            (float(boden_y([wx], [wz])[0]) if wz > MUND + 0.3 else float(ufer(wx, wz)[1]) - 0.05)
            + 0.045
            + r.normal(0, 0.014),
            wz,
        ]
        fn = np.cross(X[T[:, 1]] - X[T[:, 0]], X[T[:, 2]] - X[T[:, 0]])
        N = np.zeros_like(X)
        for a in range(3):
            np.add.at(N, T[:, a], fn)
        if N[-1, 1] < 0:
            T = T[:, ::-1]
            N = -N
        C = np.column_stack([np.where(ob, 1, 0.55), np.zeros(len(X)), np.full(len(X), r.random()), np.zeros(len(X))])
        teile.append(Part("platte", X, N, T, None, C))
    write(SPIEL + "models/pfad.skraw", teile)
    print("Platten", len(teile), flush=True)


def grotte():
    """Felsgang hinter dem linken Fall: vorn wölbt sich der Rand auf die Wand, hinten biegt er ins Dunkle ab"""
    s0 = UFER_S[np.argmin(np.abs(UFER_P[:, 1] - MUND) + (UFER_P[:, 1] > MUND + 1) * 9)]
    S = np.arange(s0 - 0.1, UFER_S[-1] - 0.2, 0.07)
    A = np.linspace(0, 2 * np.pi, 260, endpoint=False)
    ringe = []

    def ring(s, f, vor):
        j = min(np.searchsorted(UFER_S, s), len(UFER_S) - 1)
        m, n = UFER_P[j], np.array([-UFER_N[j, 1], UFER_N[j, 0]])
        weit = 1 + 0.45 * ss(5, 11, s - s0)
        u, v = np.sin(A), -np.cos(A)
        X = m[0] + n[0] * u * 1.45 * f * weit
        Z = m[1] + n[1] * u * 1.45 * f * weit
        h = np.where(v > 0, v * 1.75 * f * weit + 1.35, 1.35 + v * 1.42 * f)
        Y = m[2] + h
        return np.stack([X + UFER_N[j, 0] * vor, Y, Z + UFER_N[j, 1] * vor], 1)

    for f, vor in (
        (2.5, 0.9),
        (2.15, 0.45),
        (1.85, 0.1),
        (1.62, -0.18),
        (1.42, -0.36),
        (1.26, -0.42),
        (1.14, -0.38),
        (1.05, -0.22),
    ):
        ringe.append(ring(S[0], f, vor))
    ringe = (
        [a + (b - a) * t for a, b in zip(ringe[:-1], ringe[1:]) for t in np.arange(0, 1, 0.25)]
        + [ringe[-1]]
        + [ring(s, 1.0, 0) for s in S]
        + [ring(S[-1], f, 0) for f in (0.8, 0.6, 0.4, 0.2, 0.02)]
    )
    P = np.array(ringe)
    n, m = P.shape[:2]
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
    T = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    X = P.reshape(-1, 3)

    def nrm(X):
        fn = np.cross(X[T[:, 1]] - X[T[:, 0]], X[T[:, 2]] - X[T[:, 0]])
        N = np.zeros_like(X)
        [np.add.at(N, T[:, a], fn) for a in range(3)]
        return N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)

    N = nrm(X)
    k = (n // 2) * m + m // 2
    innen = 1 if N[k, 1] < 0 else -1
    T = T if innen > 0 else T[:, ::-1]
    N *= innen
    x, y, z = X.T
    bank = (
        0.5 * fbm(x * 0.25 + y * 2.1 + 3, z * 0.3, 4)
        + 0.42 * fbm(x * 0.55 + 7, y * 0.6 + z * 0.55, 5, 0.55, True)
        + 0.16 * fbm(x * 1.9 + y, z * 1.9 - y, 4)
        + 0.05 * fbm(x * 6 + y * 3, z * 6 - y * 2, 3)
    )
    boden = ss(0.55, 0.15, y - ufer(x, z)[1])
    d = (-0.62 * bank - 0.10) * (1 - boden) + boden * (-0.06 + 0.05 * fbm(x * 1.5, z * 1.5, 3))
    X = X + N * np.minimum(d, 0.22)[:, None] * [1, 1, 1]
    # Tropfsteine hängen vom Scheitel
    r = np.random.default_rng(8)
    decke = (N[:, 1] < -0.7) & (np.arange(len(X)) >= 40 * m)
    for q in X[r.choice(np.flatnonzero(decke), 70)]:
        l = r.uniform(0.12, 0.75)
        e = np.hypot(X[:, 0] - q[0], X[:, 2] - q[2]) / (0.05 + 0.11 * l)
        X[:, 1] -= decke * l * np.exp(-e * 1.6) * (e < 4)
    N = nrm(X)
    nass = np.clip(0.75 - 0.045 * np.arange(n) / 4, 0.35, 0.75).repeat(m)
    C = np.stack(
        [np.clip(0.55 + 0.5 * N[:, 1] + 0.5 * (1 - boden), 0.35, 1), 0 * x, 0.5 + 0.5 * fbm(x, z + y, 3), 0 * x], 1
    )
    write(SPIEL + "models/grotte.skraw", [Part("grotte", X.astype("f4"), N.astype("f4"), T, None, np.clip(C, 0, 1))])
    print("Grotte", len(T), X.min(0), X.max(0), flush=True)


def stele():
    """Drei verwitterte Steine mit eingehauener Schrift, 1,8 m hoch. Vorn ist +z"""
    from PIL import Image, ImageDraw

    for k in range(3):
        r = np.random.default_rng(40 + k)
        B, D, H = (0.42, 0.17, 1.85), (0.47, 0.15, 1.65), (0.38, 0.20, 2.0)
        b, d, h = (B, D, H)[k]
        # Zeichen aus Strichen auf einem Raster, in Spalten wie auf alten Siegeln. 1 Pixel = 1 mm
        W, Q = int(2 * b * 1000), int(h * 1000)
        im = Image.new("L", (W, Q))
        z = ImageDraw.Draw(im)
        g = 150 if k != 1 else 128
        sp = 3 if k != 1 else 5
        x0 = W / 2 - (sp - 1) * g * 1.12 / 2
        for c in range(sp):
            for l in range(int((h - 0.75) * 1000 / (g * 1.08))):
                cx, cy = x0 + c * g * 1.12, 260 + l * g * 1.08
                R = lambda a: (cx + (a[0] - 1.5) * g * 0.24, cy + (a[1] - 1.5) * g * 0.24)
                w = int(g * 0.085)
                kn = [(i, j) for i in range(4) for j in range(4)]
                r.shuffle(kn)
                if r.random() < 0.55:
                    z.rounded_rectangle([*R((0, 0)), *R((3, 3))], g * 0.08, outline=255, width=w)
                for a, e in zip(kn[:5], kn[5:10]):
                    a, e = tuple(a), tuple(e)
                    e = (a[0], e[1]) if r.random() < 0.5 else (e[0], a[1])
                    if a != e:
                        z.line([R(a), R(e)], 255, w)
                        [
                            z.ellipse([R(q)[0] - w / 2, R(q)[1] - w / 2, R(q)[0] + w / 2, R(q)[1] + w / 2], 255)
                            for q in (a, e)
                        ]
                if r.random() < 0.4:
                    q = R((1.5, 1.5))
                    z.ellipse(
                        [q[0] - g * 0.13, q[1] - g * 0.13, q[0] + g * 0.13, q[1] + g * 0.13], outline=255, width=w
                    )
        T = gaussian_filter(np.asarray(im) / 255.0, 2.2)
        nu, nv = 560, 470
        t = np.linspace(0, 2 * np.pi, nu, endpoint=False)
        f = np.sign
        e = 0.28
        X, Z = b * f(np.cos(t)) * np.abs(np.cos(t)) ** e, d * f(np.sin(t)) * np.abs(np.sin(t)) ** e
        s = np.r_[0, np.cumsum(np.hypot(np.diff(np.r_[X, X[0]]), np.diff(np.r_[Z, Z[0]])))]
        q = np.linspace(0, s[-1], nu, endpoint=False)
        X, Z = np.interp(q, s, np.r_[X, X[0]]), np.interp(q, s, np.r_[Z, Z[0]])
        V = np.r_[np.linspace(-0.35, h, nv), np.full(24, h)]
        eng = np.r_[np.ones(nv), np.linspace(1, 0.02, 24)]
        PX = np.outer(eng, X) * (1 - 0.10 * np.clip(V / h, 0, 1) ** 2)[:, None]
        PZ = np.outer(eng, Z) * (1 - 0.14 * np.clip(V / h, 0, 1))[:, None]
        PY = np.repeat(V[:, None], nu, 1)
        P = np.stack([PX, PY, PZ], -1).reshape(-1, 3)
        n, m = len(V), nu
        i = np.arange(n * m).reshape(n, m)
        a, bb, c, dd = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
        F = np.concatenate([np.stack([a, c, bb], -1).reshape(-1, 3), np.stack([a, dd, c], -1).reshape(-1, 3)])

        def nrm(X):
            fn = np.cross(X[F[:, 1]] - X[F[:, 0]], X[F[:, 2]] - X[F[:, 0]])
            N = np.zeros_like(X)
            [np.add.at(N, F[:, a], fn) for a in range(3)]
            return N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)

        N = nrm(P)
        x, y, zz = P.T
        oben = ss(h - 0.3, h, y)
        o = k * 7.3
        # Der Kopf ist schräg abgebrochen, Kanten sind bestoßen, die Fläche ist gewellt
        P[:, 1] -= oben * (0.16 * ss(-b, b, x * (1 if k % 2 else -1)) + 0.10 * (0.5 + 0.5 * fbm(x * 4 + o, zz * 4, 3)))
        kante = np.clip((np.abs(x) / b) ** 6 + (y / h) ** 14, 0, 1)
        tief = (
            0.020 * fbm(x * 2.2 + o, y * 2.2 + zz * 2, 4)
            + 0.006 * fbm(x * 11, y * 11 + zz * 9 + o, 4)
            - kante * 0.045 * np.maximum(fbm(x * 5 + zz * 5 + o, y * 5, 4), 0)
        )
        vorn = (N[:, 2] > 0.6) & (y > 0.05) & (y < h)
        schrift = np.where(
            vorn, map_coordinates(T, [np.clip((h - y) * 1000, 0, Q - 1), np.clip((x + b) * 1000, 0, W - 1)], order=1), 0
        )
        weg = ss(0.15, 0.55, 0.5 + 0.6 * fbm(x * 3 + o, y * 2.4, 4) + 0.25 * (y > 0.5))
        schrift *= weg
        P += N * (tief - 0.013 * schrift)[:, None]
        N = nrm(P)
        C = np.stack(
            [
                np.clip(0.95 - 0.55 * schrift - 0.25 * ss(0.25, -0.05, y), 0, 1),
                0 * x,
                np.clip(0.35 + 0.6 * fbm(x * 2, y * 2 + o, 3), 0, 1),
                np.clip(ss(0.7, 0, y) + 0.6 * oben + 0.8 * schrift * (fbm(x * 2 + 3, y * 2, 2) > 0), 0, 1),
            ],
            1,
        )
        write(SPIEL + f"models/stele{k}.skraw", [Part("stele", P.astype("f4"), N.astype("f4"), F, None, C)])
        print("Stele", k, len(F), flush=True)


def lade(name):
    """Liest ein Modell aus games/klamm/models"""
    import json

    f = open(SPIEL + f"models/{name}.skraw", "rb")
    f.read(4)
    (k,) = struct.unpack("<I", f.read(4))
    h = json.loads(f.read(k))
    v, t = h["verts"], h["tris"]
    g = lambda d, n, c: np.frombuffer(f.read(n * c * np.dtype(d).itemsize), d).reshape(n, c)
    P, N, U, C, T = g("<f4", v, 3), g("<f4", v, 3), g("<f4", v, 2), g("u1", v, 4) / 255.0, g("<u4", t, 3)
    M = np.frombuffer(f.read(t * 4), "<u4")
    return P, N, U, C, T, M, h["materials"]


def wiese():
    """Büschel zu Flecken von gut einem Meter zusammenfassen: dichter Bewuchs mit wenigen Dingen in der Szene"""
    r = np.random.default_rng(3)
    G1 = ["mid_a", "mid_b", "mid_c", "small_a", "small_b", "tall_a", "tall_b", "tall_c", "large_a", "tiny_a"]
    alle = {}

    def fleck(name, n, wahl, radius, gr):
        teile = []
        for k in range(n):
            m = wahl[r.integers(len(wahl))]
            alle.setdefault(m, lade(m))
            P, N, U, C, T, M, mats = alle[m]
            a = r.uniform(0, 2 * np.pi)
            q = radius * np.sqrt(r.random())
            w = r.uniform(0, 2 * np.pi)
            s = r.uniform(*gr) * (1.12 - 0.35 * q / radius)
            c, d = np.cos(a), np.sin(a)
            R = np.array([[c, 0, d], [0, 1, 0], [-d, 0, c]])
            X = P @ R.T * s + [q * np.cos(w), -0.012, q * np.sin(w)]
            Cc = C.copy()
            Cc[:, 2] = r.random()
            Cc[:, 0] *= 0.55 + 0.45 * np.clip(X[:, 1] / 0.12, 0, 1)
            for j, mat in enumerate(mats):
                teile.append(Part(mat, X, N @ R.T, T[M == j], U, Cc))
        # je Material zusammenlegen
        raus = []
        for mat in dict.fromkeys(p.mat for p in teile):
            V = [p for p in teile if p.mat == mat]
            o = np.cumsum([0] + [len(p.pos) for p in V])
            raus.append(
                Part(
                    mat,
                    np.vstack([p.pos for p in V]),
                    np.vstack([p.nrm for p in V]),
                    np.vstack([p.tris + a for p, a in zip(V, o)]),
                    np.vstack([p.uv for p in V]),
                    np.vstack([p.col for p in V]),
                )
            )
        write(SPIEL + f"models/{name}.skraw", raus)

    g1 = [f"grass_medium_01_{a}" for a in G1]
    g2 = [f"grass_medium_02_{a}" for a in "abcde"]
    kr = [
        "weed_plant_02_a",
        "weed_plant_02_b",
        "weed_plant_02_c",
        "celandine_01_a",
        "celandine_01_b",
        "celandine_01_e",
        "dandelion_01_d",
        "shrub_sorrel_01_a",
        "shrub_sorrel_01_d",
        "shrub_sorrel_01_e",
    ]
    for i in range(3):
        fleck(f"wiese{i}", 34, g1 + g1 + g2 + kr[:3], 0.62, (1.1, 1.9))
    for i in range(2):
        fleck(
            f"hoch{i}",
            30,
            g2 + [f"grass_medium_01_{a}" for a in ("tall_a", "tall_b", "tall_c", "mid_a")],
            0.55,
            (1.6, 2.7),
        )
    for i in range(2):
        fleck(f"kraut{i}", 30, kr + g1[3:5] + ["grass_medium_01_tiny_a", "grass_medium_01_tiny_b"], 0.55, (1.1, 2.0))


MODULE = [
    ("coastal_cliff_04", 6),
    ("coastal_cliff_02", 3),
    ("namaqualand_cliff_02", 1),
    ("mountainside", 1),
    ("namaqualand_cliff_01", 1),
    ("rock_face_01", 1),
]


def module():
    """Die langen Klippenscans in Stücke zerlegen, aus denen klamm_szene.py die Wände schichtet. Die Ränder verschwinden
    im Nachbarn"""
    n = 0
    for name, k in MODULE:
        P, N, U, C, T, M, mats = lade(name)
        m = P[T].mean(1)
        x, y, z = m.T
        g = np.linspace(P[:, 0].min(), P[:, 0].max(), k + 1)
        gr = np.ptp(np.percentile(y, (2, 98)))
        u = 8.7 / gr
        from scipy.sparse import coo_matrix
        from scipy.sparse.csgraph import connected_components

        for a, b in zip(g[:-1], g[1:]):
            # Der Umriss bricht unregelmäßig: große Ausbrüche, darin kleine Zacken
            bruch = lambda s, o: (
                gr
                * (
                    0.075
                    + 0.19 * fbm(s * 0.55 * u + o, s * 0 + n * 3.1 + z * 0.25 * u, 3)
                    + 0.05 * fbm(s * 2.6 * u + o, z * 1.4 * u, 3)
                )
            )
            rand = 0.07 * gr if k > 1 else 0
            t = T[
                (x - a + rand > bruch(y, 1))
                & (b - x + rand > bruch(y, 9))
                & (y - np.percentile(y, 1) > bruch(x, 17) * 0.8)
            ]
            _, w = np.unique(np.round(P * 500).astype("i8"), axis=0, return_inverse=True)
            w = w.ravel()
            q = w[t]
            nn = w.max() + 1
            _, h = connected_components(
                coo_matrix((np.ones(2 * len(q)), (np.r_[q[:, 0], q[:, 1]], np.r_[q[:, 1], q[:, 2]])), (nn, nn)), False
            )
            gross = np.bincount(h[q[:, 0]]).argmax()
            t = t[h[q[:, 0]] == gross]
            v, i = np.unique(t, return_inverse=True)
            i = i.reshape(-1, 3)
            p = P[v] - np.array([(a + b) / 2, P[v][:, 1].min(), 0], "f4")
            write(SPIEL + f"models/wand{n}.skraw", [Part(mats[0], p, N[v], i, U[v], C[v]), flanke(p, i, n)])
            print(f"wand{n}", name, len(i), np.ptp(p, 0).round(1), flush=True)
            n += 1


def flanke(P, T, saat):
    """Die Scans sind offene Schalen. Vom Rand aus wächst eine unregelmäßige Felsflanke nach hinten, damit von der Seite
    keine Kante zu sehen ist"""
    _, w = np.unique(np.round(P * 500).astype("i8"), axis=0, return_inverse=True)
    w = w.ravel()
    erst = np.zeros(w.max() + 1, int)
    erst[w] = np.arange(len(P))
    t = w[T]
    t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 2] != t[:, 0])]
    E = np.concatenate([t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]])
    q = np.sort(E, 1)
    _, i, z = np.unique(q, axis=0, return_index=True, return_counts=True)
    E = E[i[z == 1]]
    # nur lange Ränder, keine kleinen Löcher
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components

    m = len(erst)
    _, g = connected_components(coo_matrix((np.ones(len(E)), (E[:, 0], E[:, 1])), (m, m)), False)
    lang = np.bincount(g[E[:, 0]], np.linalg.norm(P[erst[E[:, 0]]] - P[erst[E[:, 1]]], axis=1), len(g))
    E = E[lang[g[E[:, 0]]] > np.ptp(P[:, 0]) * 0.8]
    v, e = np.unique(E, return_inverse=True)
    e = e.reshape(-1, 2)
    R = P[erst[v]].astype(float)
    mitte = np.array([(P[:, 0].min() + P[:, 0].max()) / 2, np.ptp(P[:, 1]) * 0.5])
    gr = np.ptp(P[:, 1])
    X = [R]
    hin = mitte - R[:, :2]
    hin /= np.maximum(np.linalg.norm(hin, axis=1, keepdims=True), 1e-3)
    tiefen = np.r_[0.012, 0.03, 0.055, 0.085, 0.12, 0.16, np.linspace(0.21, 0.75, 9)] * gr
    for d in tiefen:
        a = R + 0
        wild = lambda f, o: fbm(
            R[:, 0] * f + R[:, 1] * f * 0.7 + saat * 7, (R[:, 1] + R[:, 2]) * f * 0.6 + d * f + o, 5
        )
        ein = min(d, gr * 0.35) * (0.28 + 0.9 * wild(0.45 / gr * 8.7, 3)) - gr * 0.05 * ss(0, 0.06 * gr, d) * (
            1 + 1.6 * wild(1.6 / gr * 8.7, 9)
        )
        a[:, 2] = np.maximum(R[:, 2], P[:, 2].min() * 0.2) * 0 + R[:, 2] + d * (1 + 0.35 * wild(0.8, 5))
        a[:, :2] += hin * ein[:, None]
        X.append(a)
    # Nur der Saum ist so fein wie der Scan, dahinter trägt jede sechste Randecke die Flanke
    n = len(v)
    nach = np.full(n, -1)
    nach[e[:, 0]] = e[:, 1]
    vor = np.full(n, -1)
    vor[nach[nach >= 0]] = np.flatnonzero(nach >= 0)
    fuehrt = np.full(n, -1)
    for anfang in np.r_[np.flatnonzero(vor < 0), np.arange(n)]:
        i, j = anfang, 0
        while i >= 0 and fuehrt[i] < 0:
            k0 = i if j % 6 == 0 else k0
            fuehrt[i] = k0
            i = nach[i]
            j += 1
    lage = lambda k: (np.arange(n) if k < 2 else fuehrt) + k * n
    T2 = np.concatenate(
        [
            np.concatenate(
                [
                    np.stack([lage(k)[e[:, 1]], lage(k)[e[:, 0]], lage(k + 1)[e[:, 0]]], 1),
                    np.stack([lage(k)[e[:, 1]], lage(k + 1)[e[:, 0]], lage(k + 1)[e[:, 1]]], 1),
                ]
            )
            for k in range(len(tiefen))
        ]
    )
    T2 = T2[(T2[:, 0] != T2[:, 1]) & (T2[:, 1] != T2[:, 2]) & (T2[:, 2] != T2[:, 0])]
    X = np.vstack(X)
    fn = np.cross(X[T2[:, 1]] - X[T2[:, 0]], X[T2[:, 2]] - X[T2[:, 0]])
    N = np.zeros_like(X)
    for a in range(3):
        np.add.at(N, T2[:, a], fn)
    N /= np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)
    k = np.repeat(np.r_[0, tiefen] / gr, n)
    C = np.stack([np.clip(1 - 0.8 * k, 0.5, 1), 0 * k, np.full(len(k), 0.5), 0 * k], 1)
    return Part("flanke", X.astype("f4"), N.astype("f4"), T2, None, C)


def gipfel():
    """Karstnadeln im Dunst hinter der Klamm"""
    r = np.random.default_rng(11)
    R = 100 * np.exp(np.linspace(0, np.log(16), 520))
    th = np.linspace(0, 2 * np.pi, 2400, endpoint=False)
    RR, T = np.meshgrid(R, th, indexing="ij")
    X, Z = RR * np.cos(T), RR * np.sin(T)
    K = []
    for _ in range(190):
        a, q = r.uniform(0, 2 * np.pi), 170 * np.exp(r.uniform(0, 1.9))
        K.append(
            (q * np.cos(a), q * np.sin(a), r.uniform(18, 46) * (q / 260) ** 0.55, r.uniform(75, 190) * (q / 300) ** 0.5)
        )
    K = [k for k in K if np.hypot(k[0], k[1]) > 520] + [(a, b, c * 0.92, d * 0.97) for a, b, c, d in TUERME]

    def h(x, z):
        wx, wz = x + 13 * fbm(x * 0.013, z * 0.013, 4), z + 13 * fbm(x * 0.013 + 7, z * 0.013, 4)
        y = 18 + 14 * fbm(x * 0.008, z * 0.008, 5) + ss(100, 125, np.hypot(x, z)) * 0
        for kx, kz, b, o in K:
            n = np.hypot(x - kx, z - kz) < b * 2.4
            if not n.any():
                continue
            d = np.hypot(wx[n] - kx, (wz[n] - kz) * 1.1) / b
            rau = fbm(x[n] * 0.05, z[n] * 0.05, 5, 0.55, True)
            k = np.clip(1.15 - d + 0.16 * rau, 0, 1)
            f = ss(0, 0.42, k) * (0.80 + 0.2 * ss(0.4, 1, k)) + 0.06 * np.sin(k * 24) * ss(0, 0.3, k) * ss(0.9, 0.5, k)
            y[n] = np.maximum(y[n], 14 + o * f * (1 + 0.10 * rau))
        return y - 26 * ss(135, 100, np.hypot(x, z))

    Y = h(X, Z)
    e = np.maximum(RR * 0.0028, 0.35)
    nx = -(h(X + e, Z) - h(X - e, Z)) / (2 * e)
    nz = -(h(X, Z + e) - h(X, Z - e)) / (2 * e)
    n, m = X.shape
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
    t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    p = np.stack([X, Y, Z], -1).reshape(-1, 3)
    fn = np.cross(p[t[0, 1]] - p[t[0, 0]], p[t[0, 2]] - p[t[0, 0]])
    t = t if fn[1] > 0 else t[:, ::-1]
    ny = 1 / np.sqrt(1 + nx**2 + nz**2)
    gruen = ss(0.34, 0.66, ny + 0.30 * fbm(X * 0.05, Z * 0.05, 5))
    ao = np.clip(0.8 + (Y - gaussian_filter(Y, (4, 6), mode=("nearest", "wrap"))) / RR * 7, 0.4, 1)
    write(
        SPIEL + "models/gipfel.skraw",
        [
            Part(
                "gipfel",
                p,
                np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3),
                t,
                None,
                np.stack([ao, 0 * ao, 0.5 + 0.5 * fbm(X * 0.02, Z * 0.02, 3), gruen], -1).reshape(-1, 4),
            )
        ],
    )
    print("Gipfel", len(t), flush=True)


def klang():
    """Bach und Wasserfall als nahtlose Schleifen: gefiltertes Rauschen, darüber viele kleine Tropfentöne"""
    from scipy.io import wavfile

    r = np.random.default_rng(5)
    sr = 44100
    os.makedirs(SPIEL + "sounds", exist_ok=True)

    def rausch(n, kurve):
        s = np.fft.rfft(r.normal(size=n))
        f = np.fft.rfftfreq(n, 1 / sr)
        return (lambda x: x / np.abs(x).max())(np.fft.irfft(s * kurve(np.maximum(f, 1)), n))

    def huelle(n, k, tief):
        return (
            1
            - tief
            + tief
            * (lambda x: (x - x.min()) / np.ptp(x))(
                np.fft.irfft(np.where(np.arange(n // 2 + 1) < k, 1, 0) * np.exp(2j * np.pi * r.random(n // 2 + 1)), n)
            )
        )

    def tropfen(n, zahl, f0, f1, d0, d1):
        y = np.zeros(n)
        for _ in range(zahl):
            d = int(sr * r.uniform(d0, d1))
            t = np.arange(d) / sr
            f = np.exp(r.uniform(np.log(f0), np.log(f1)))
            y[(r.integers(n) + np.arange(d)) % n] += (
                np.sin(2 * np.pi * (f * t + f * r.uniform(1, 5) * t * t))
                * np.exp(-t * r.uniform(35, 90))
                * np.minimum(t * 900, 1)
                * r.random() ** 2
            )
        return y / np.abs(y).max()

    n = sr * 12
    for name, spur in (
        (
            "bach",
            lambda: (
                rausch(n, lambda f: f**-0.35 * np.exp(-((np.log(f / 900) / 1.1) ** 2))) * 0.32 * huelle(n, 40, 0.5)
                + tropfen(n, 5200, 380, 2600, 0.02, 0.07) * 0.55
            ),
        ),
        (
            "fall",
            lambda: (
                rausch(n, lambda f: f**-0.55 * (f > 45) * np.exp(-((f / 7500) ** 2))) * 0.75 * huelle(n, 60, 0.25)
                + rausch(n, lambda f: np.exp(-((np.log(f / 3200) / 0.8) ** 2))) * 0.22 * huelle(n, 220, 0.6)
            ),
        ),
    ):
        y = np.stack([spur(), spur()], 1)
        y = 0.8 * y / np.abs(y).max()
        wavfile.write(SPIEL + f"sounds/{name}.wav", sr, (y * 32767).astype("<i2"))


if __name__ == "__main__":
    A = sys.argv[1:] or ["hoehen", "boden", "pfad", "module", "gipfel", "wiese", "klang", "szene"]
    if "szene" in A:
        A.remove("szene")
        import klamm_szene

        klamm_szene.szene()
    for a in A:
        globals()[a]()
