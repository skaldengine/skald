"""Mauern, Turm, Pfeiler, Pflaster und das Gerüst davor"""

from formen import *


def reihen(hoehe, r):
    """Höhen der Steinlagen"""
    y, o = 0.0, []
    while y < hoehe - 0.12:
        h = r.uniform(0.21, 0.33)
        h = h if hoehe - y - h > 0.18 else hoehe - y
        o.append((y, h))
        y += h
    return o


def teilung(lang, r, lo, hi):
    """Fugen einer Lage"""
    o = [0.0]
    while o[-1] < lang:
        o.append(o[-1] + r.uniform(lo, hi))
    o = np.array(o) * (lang / o[-1])
    return list(zip(o[:-1], o[1:]))


def wand():
    r = np.random.RandomState(3)
    L, H, D = 5.6, 2.5, 0.5
    o = []
    for k, (y, h) in enumerate(reihen(H, r)):
        for a, b in teilung(L, r, 0.38, 0.74):
            # Die Krone ist schon angeschlagen
            if y + h > H - 0.05 and r.rand() < 0.4:
                continue
            f = 0.004
            d = D * r.uniform(0.92, 1.08)
            s = stein(((b - a) / 2 - f, h / 2 - f * 0.6, d / 2), 100 * k + len(o))
            o += rueck([s], weg=((a + b) / 2 - L / 2, y + h / 2, r.uniform(-0.02, 0.02)))
    return o


def turm():
    r = np.random.RandomState(8)
    R, D, H = 1.45, 0.52, 5.2
    o = []
    lagen = reihen(H, r)
    lagen += [(H, 0.34), (H + 0.34, 0.34)]
    for k, (y, h) in enumerate(lagen):
        zinne = y >= H - 1e-6
        for a, b in teilung(2 * np.pi * R, r, 0.42, 0.72) if not zinne else teilung(2 * np.pi * R, r, 0.56, 0.58):
            i = round(a / 0.57)
            w = (a + b) / 2 / R + (0 if zinne else k * 0.37)
            if zinne and i % 3 == 0:
                continue
            schlitz = (
                2.0 < y + h / 2 < 2.9
                and min(abs((w - s + np.pi) % (2 * np.pi) - np.pi) for s in (1.57, 3.7, 5.6)) < 0.14
            )
            if schlitz:
                continue
            tief = (0.15 if zinne else D / 2) * r.uniform(0.94, 1.06)
            s = stein(((b - a) / 2 - 0.004, h / 2 - 0.0025, tief), 1000 + 50 * k + i)
            p = s.pos.astype(float)
            g = p[:, 0] / R + w
            q = R + (0.12 if zinne else 0) + p[:, 2]  # Zinnen stehen außen, innen liegt der Boden auf
            s.pos = np.stack([np.sin(g) * q, p[:, 1] + y + h / 2, np.cos(g) * q], 1).astype(np.float32)
            t = s.tris
            s.nrm = normalen(s.pos.astype(float), t).astype(np.float32)
            o.append(s)
    return o


def pfeiler():
    """Brückenpfeiler 1,9 × 2,2 × 2 m aus großen Quadern"""
    r = np.random.RandomState(21)
    o = []
    for k, (y, h) in enumerate([(0, 0.46), (0.46, 0.42), (0.88, 0.45), (1.33, 0.42), (1.75, 0.45)]):
        b = 0.95 + 0.02 * (4 - k)
        for i, (z0, z1) in enumerate(teilung(2.0, r, 0.6, 0.8) if k % 2 else teilung(2.0, r, 0.45, 0.7)):
            for j, (x0, x1) in enumerate(teilung(2 * b, r, 0.8, 1.1)):
                s = stein(
                    ((x1 - x0) / 2 - 0.004, h / 2 - 0.002, (z1 - z0) / 2 - 0.004), 4000 + 100 * k + 10 * i + j, fein=12
                )
                o += rueck([s], weg=((x0 + x1) / 2 - b, y + h / 2, (z0 + z1) / 2 - 1.0))
    return o


def pflaster():
    """Hof: große Platten in Lehm, 20 × 20 m, leicht gesenkt"""
    r = np.random.RandomState(12)
    o = []
    z = -10.0
    while z < 10:
        d = r.uniform(0.62, 1.05)
        for a, b in teilung(20, r, 0.6, 1.35):
            x = (a + b) / 2 - 10
            rand = max(abs(x), abs(z + d / 2)) / 10
            if r.rand() < (rand - 0.72) * 3.2:
                continue
            p, t, e = kasten(((b - a) / 2 - 0.022, 0.09, d / 2 - 0.022), 0.03, 14, len(o), 0.004, 0.03, 0.012)
            s = teil(
                "physik_platte",
                p,
                t,
                e,
                None,
                r.uniform(0.25, 0.75),
                np.clip(noise(p + len(o), 1.3, 3) * 1.5 - 0.2, 0, 1),
            )
            o += rueck(
                [s], (0, r.uniform(-0.8, 0.8), r.uniform(-0.8, 0.8)), (x, -0.075 + r.uniform(-0.012, 0.012), z + d / 2)
            )
        z += d
    return o


def boden():
    """Bretterboden, der oben auf dem Turm liegt"""
    o = []
    for i, x in enumerate(np.arange(-1.26, 1.27, 0.21)):
        l = np.sqrt(max(1.4**2 - x * x, 0.1)) - 0.02
        o.append(balken((x, 0.13, -l), (x, 0.13, l), 0.2, 0.045, 50 + i))
    for i, z in enumerate((-0.7, 0.7)):
        o.append(balken((-1.2, 0.055, z), (1.2, 0.055, z), 0.12, 0.11, 70 + i))
    return o


def geruest():
    """Holzgerüst 3,6 × 1,7 × 5 m: Stangen, Riegel, Bretter, Streben"""
    o, n = [], 0
    X, Z = (-1.8, 0.0, 1.8), (-0.85, 0.85)
    E = (0.0, 1.75, 3.5, 5.0)
    for x in X:
        for z in Z:
            n += 1
            for a, b in zip(E[:-1], E[1:]):
                n += 1
                o.append(stab((x, a, z), (x, b + 0.004, z), 0.062, n, spitz=0.94))
    for y in E[1:]:
        for z in Z:
            for a, b in zip(X[:-1], X[1:]):
                n += 1
                o.append(
                    stab((a, y - 0.09, z + 0.095 * np.sign(z)), (b + 0.02, y - 0.09, z + 0.095 * np.sign(z)), 0.05, n)
                )
        for x in X:
            n += 1
            o.append(balken((x + 0.09, y - 0.04, -1.02), (x + 0.09, y - 0.04, 1.02), 0.09, 0.09, n))
    for y in E[1:3]:
        for i, z in enumerate(np.linspace(-0.68, 0.68, 6)):
            for a, b in zip(X[:-1], X[1:]):
                n += 1
                o.append(
                    balken(
                        (a - 0.05, y + 0.03, z),
                        (b + 0.04, y + 0.03, z + 0.01 * (n % 3 - 1)),
                        0.225,
                        0.04,
                        n,
                        dreh=n % 3 - 1,
                    )
                )
    for i, (a, b) in enumerate((((-1.8, 0.25), (0, 1.55)), ((1.8, 1.9), (0, 3.3)))):
        for z in Z:
            n += 1
            o.append(stab((a[0], a[1], z - 0.1 * np.sign(z)), (b[0], b[1], z - 0.1 * np.sign(z)), 0.045, n))
    # Stricke um die Knoten
    for y in E[1:]:
        for x in X:
            for z in Z:
                w = np.linspace(0, 6 * np.pi, 40)
                c = 0.075 + 0.004 * np.sin(w * 3)
                o.append(
                    schlauch(
                        np.stack([x + c * np.cos(w), y - 0.13 + w * 0.0045, z + c * np.sin(w)], 1),
                        0.011,
                        6,
                        False,
                        SEIL,
                    )
                )
    return o
