"""Einzelne Pflanzen für die Felder: Halme mit Ähren, junge Saat, Stoppeln, Kohlköpfe, Lavendel und Garben. Sie stehen
über die Platten aus felder.py hinaus, damit ein Feld einen lebendigen Umriss hat.
python art/labor/simulation/pflanzen.py"""

import numpy as np
from form import Form


def blatt(f, mat, fuss, richtung, hoch, biegung, breit, stufen=3, var=0.5, wind=0.14):
    """Schmales Blatt, das sich nach `richtung` neigt. Unten hält es der Boden, oben bewegt es der Wind"""
    d = np.array([np.cos(richtung), 0, np.sin(richtung)])
    q = np.array([-d[2], 0, d[0]])
    t = np.linspace(0, 1, stufen + 1)
    mitte = fuss + np.outer(t * hoch * (1 - 0.35 * biegung * t), [0, 1, 0]) + np.outer(t**2 * biegung * hoch, d)
    b = breit * (1 - t**2) * 0.5
    links, rechts = mitte[:-1] - np.outer(b, q)[:-1], mitte[:-1] + np.outer(b, q)[:-1]
    pos = np.concatenate([np.stack([links, rechts], 1).reshape(-1, 3), mitte[-1:]])
    tri = [z for i in range(stufen - 1) for z in ([2 * i, 2 * i + 1, 2 * i + 3], [2 * i, 2 * i + 3, 2 * i + 2])]
    tri.append([2 * stufen - 2, 2 * stufen - 1, 2 * stufen])
    # Das Licht liegt weich auf dem ganzen Büschel, nicht auf jedem Blatt für sich
    nrm = np.tile(np.array([0, 1.0, 0]) + d * 0.5, (len(pos), 1))
    s = np.append(np.repeat(t[:-1], 2), 1.0)
    f.netz(mat, pos, nrm / np.linalg.norm(nrm[0]), tri, var=var, ao=0.45 + 0.55 * s, maske=wind * s**2)
    return mitte[-1], d


def spindel(f, mat, a, b, dick, var, wind):
    """Ähre oder Blüte: drei Seiten, in der Mitte dick"""
    a, b = np.asarray(a, float), np.asarray(b, float)
    z = (b - a) / np.linalg.norm(b - a)
    x = np.cross(z, [0.3, 0.1, 1.0])
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    w = np.arange(3) * 2 * np.pi / 3
    aus = np.outer(np.cos(w), x) + np.outer(np.sin(w), y)
    pos = np.concatenate([[a], a + (b - a) * 0.4 + aus * dick, [b]])
    nrm = np.concatenate([[-z], aus, [z]]) + [0, 0.5, 0]
    nrm /= np.linalg.norm(nrm, axis=1, keepdims=True).clip(1e-6)
    tri = [q for i in range(3) for q in ([0, 1 + (i + 1) % 3, 1 + i], [4, 1 + i, 1 + (i + 1) % 3])]
    f.netz(mat, pos, nrm, tri, var=var, maske=wind)


def fuesse(rng, n, weit):
    """Gleichmäßig im Kreis, leicht verwackelt"""
    r, w = weit * np.sqrt((np.arange(n) + 0.5) / n), np.arange(n) * 2.39996 + rng.uniform(0, 6)
    p = np.stack([r * np.cos(w), np.full(n, -0.03), r * np.sin(w)], 1)
    return p + rng.normal(0, weit * 0.08, (n, 3)) * [1, 0, 1], w


def korn(seed, n=13, hoch=0.92):
    """Reifes Korn: Halm, Ähre, ein paar trockene Blätter"""
    f, rng = Form(seed), np.random.default_rng(seed)
    p, w = fuesse(rng, n, 0.26)
    for q, a in zip(p, w):
        h, var = hoch * rng.uniform(0.8, 1.1), rng.uniform(0.2, 0.9)
        neig = a + rng.normal(0, 0.8)
        s, d = blatt(f, "halm", q, neig, h, rng.uniform(0.06, 0.22), 0.016, 3, var)
        s = s - [0, 0.03, 0]
        spindel(f, "aehre", s, s + d * rng.uniform(0.03, 0.07) + [0, rng.uniform(0.05, 0.1), 0], 0.013, var, 0.14)
        if rng.random() < 0.5:
            blatt(f, "halm", q + [0, h * 0.3, 0], neig + 2, h * 0.4, 0.9, 0.02, 2, var, 0.08)
    return f


def saat(seed, n=16):
    """Junges Korn: kurze, breite Blätter, die auseinanderfallen"""
    f, rng = Form(seed), np.random.default_rng(seed)
    for q, a in zip(*fuesse(rng, n, 0.2)):
        hoch, faellt, var = rng.uniform(0.28, 0.48), rng.uniform(0.2, 0.7), rng.uniform(0.2, 0.9)
        blatt(f, "gruenhalm", q, a, hoch, faellt, 0.022, 3, var, 0.07)
    return f


def stoppeln(seed, n=22):
    """Abgemähtes Korn, dazwischen liegt Stroh"""
    f, rng = Form(seed), np.random.default_rng(seed)
    for q, a in zip(*fuesse(rng, n, 0.36)):
        blatt(f, "halm", q, a, rng.uniform(0.12, 0.2), 0.12, 0.02, 2, rng.uniform(0.3, 1.0), 0)
    for _ in range(5):
        q = np.append(rng.uniform(-0.3, 0.3, 2), 0.05)[[0, 2, 1]]
        blatt(f, "halm", q, rng.uniform(0, 6.3), 0.06, 5.0, 0.02, 2, rng.uniform(0.4, 1.0), 0)
    return f


def kohl(seed):
    """Ein Kopf in einer Schale aus weiten Blättern"""
    f, rng = Form(seed), np.random.default_rng(seed)
    f.dreher("kohl", [(0.05, 0.03), (0.115, 0.09), (0.125, 0.16), (0.08, 0.225), (0.015, 0.245)], 8, var=0.75)
    for i in range(9):
        a = i * 2.39996 + rng.normal(0, 0.15)
        d, q = np.array([np.cos(a), 0, np.sin(a)]), np.array([-np.sin(a), 0, np.cos(a)])
        weit, hoch = (0.3, 0.13) if i % 2 else (0.22, 0.22)
        weit, hoch, breit = weit * rng.uniform(0.85, 1.15), hoch * rng.uniform(0.8, 1.2), rng.uniform(0.11, 0.15)
        t = np.array([0.15, 0.6, 1.0])
        mitte = np.outer(t * weit, d) + np.outer(np.array([0.02, 0.75, 1.0]) * hoch, [0, 1, 0])
        halb = np.array([0.35, 1.0, 0.55]) * breit
        # Die Ränder stehen höher als die Rippe, darin liegt Schatten
        pos = np.stack([mitte - np.outer(halb, q) + [0, 0.03, 0], mitte, mitte + np.outer(halb, q) + [0, 0.03, 0]], 1)
        tri = []
        for k in range(2):
            for j in range(2):
                e = k * 3 + j
                tri += [[e, e + 1, e + 4], [e, e + 4, e + 3]]
        nrm = np.array([[-d * 0.5 + [0, 1, 0] - q * v * 0.4 for v in (-1, 0, 1)] for _ in t]).reshape(-1, 3)
        nrm /= np.linalg.norm(nrm, axis=1, keepdims=True)
        ao = np.repeat([0.45, 0.85, 1.0], 3)
        f.netz("kohlblatt", pos.reshape(-1, 3), nrm, tri, var=rng.uniform(0.2, 0.8), ao=ao, maske=0.02)
    return f


def lavendel(seed, n=34):
    """Rundes Kissen, aus dem die Rispen strahlen"""
    f, rng = Form(seed), np.random.default_rng(seed)
    f.dreher("gruenhalm", [(0.2, -0.02), (0.27, 0.1), (0.2, 0.24), (0.03, 0.3)], 8, var=0.3, ao=0.6)
    for i in range(n):
        h = 1 - 0.85 * (i + 0.5) / n
        a = i * 2.39996 + rng.normal(0, 0.2)
        d = np.array([np.sqrt(1 - h * h) * np.cos(a), h, np.sqrt(1 - h * h) * np.sin(a)])
        lang, var = rng.uniform(0.42, 0.54), rng.uniform(0.1, 0.9)
        wurzel, spitze = d * [0.2, 0.2, 0.2], d * [lang * 0.95, lang, lang * 0.95] + [0, 0.05, 0]
        m = wurzel + (spitze - wurzel) * 0.55
        spindel(f, "gruenhalm", wurzel, m, 0.007, var, 0.03)
        spindel(f, "lavendelbluete", m, spitze, 0.02, var, 0.09)
    return f


def garbe(seed):
    """Gebundene Garbe: in der Mitte eng, oben fallen die Ähren auseinander"""
    f, rng = Form(seed), np.random.default_rng(seed)
    ring = [(0.3, 0), (0.24, 0.22), (0.15, 0.55), (0.17, 0.75), (0.27, 1.0), (0.12, 1.12)]
    f.dreher("halm", ring, 10, var=0.55, ao=0.8)
    f.dreher("stroh", [(0.165, 0.51), (0.172, 0.55), (0.165, 0.6)], 10, deckel=False, var=0.2)
    for i in range(30):
        a, r = i * 2.39996, rng.uniform(0.05, 0.25)
        q = np.array([np.cos(a) * r, 0.88, np.sin(a) * r])
        s, d = blatt(f, "halm", q, a, rng.uniform(0.25, 0.4), rng.uniform(0.3, 0.8), 0.02, 2, rng.random(), 0.04)
        spindel(f, "aehre", s - [0, 0.02, 0], s + d * 0.06 + [0, 0.03, 0], 0.015, rng.random(), 0.05)
    for i in range(16):
        a = i * 0.3927 + rng.normal(0, 0.1)
        d = np.array([np.cos(a), 0, np.sin(a)])
        blatt(f, "halm", d * 0.2 + [0, 0.35, 0], a, -0.36, -0.4, 0.03, 2, rng.random(), 0)
    return f


if __name__ == "__main__":
    for k in range(3):
        korn(20 + k).schreibe(f"halme_{k}")
        saat(30 + k).schreibe(f"saat_{k}")
    for k in range(2):
        stoppeln(40 + k).schreibe(f"stoppeln_{k}")
        kohl(50 + k).schreibe(f"kohlkopf_{k}")
        lavendel(60 + k).schreibe(f"lavendel_{k}")
        garbe(70 + k).schreibe(f"garbe_{k}")
