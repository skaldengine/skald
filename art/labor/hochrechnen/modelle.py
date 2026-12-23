"""Dünnes und Drehendes für die Laborszene `hochrechnen`: Eisenzaun, Windrad, Mast mit Seilen und Wimpeln.
python art/labor/hochrechnen/modelle.py   (nur numpy, schreibt games/labor/models/hochrechnen_*.skraw)"""

import os, sys
import numpy as np

W = os.path.dirname(os.path.abspath(__file__)).replace("\\", "/")
ROOT = W.rsplit("/art/", 1)[0]
sys.path.insert(0, ROOT + "/art")
from skraw import Part, write

OUT = ROOT + "/games/labor/models/hochrechnen_"
rng = np.random.default_rng(7)


def farbe(n, ao=1.0, wind=0.0):
    c = np.tile(np.array([ao, 0, 0.5, 0], np.float32), (n, 1))
    c[:, 2] = rng.uniform(0.3, 0.7)
    c[:, 3] = wind
    return c


def rohr(punkte, r, seiten=8, zu=True):
    """Schlauch entlang von Punkten. r: Halbmesser, einer oder je Punkt"""
    p = np.asarray(punkte, float)
    n = len(p)
    r = np.broadcast_to(np.asarray(r, float), (n,))
    t = np.gradient(p, axis=0)
    t /= np.linalg.norm(t, axis=1)[:, None].clip(1e-9)
    a = np.array([0, 0, 1.0]) if abs(t[0][2]) < 0.8 else np.array([1.0, 0, 0])
    pos, nrm = [], []
    for i in range(n):
        u = np.cross(t[i], a)
        u /= np.linalg.norm(u)
        a = np.cross(u, t[i])
        w = np.arange(seiten) / seiten * 2 * np.pi
        k = np.cos(w)[:, None] * u + np.sin(w)[:, None] * a
        pos.append(p[i] + k * r[i])
        nrm.append(k)
    tri = []
    for i in range(n - 1):
        for j in range(seiten):
            q, s = i * seiten + j, i * seiten + (j + 1) % seiten
            tri += [(q, s, q + seiten), (s, s + seiten, q + seiten)]
    pos, nrm = np.concatenate(pos), np.concatenate(nrm)
    if zu:
        for i, v in ((0, -t[0]), (n - 1, t[-1])):
            m = len(pos)
            ring = pos[i * seiten : (i + 1) * seiten]
            pos = np.concatenate([pos, ring, p[i : i + 1]])
            nrm = np.concatenate([nrm, np.tile(v, (seiten + 1, 1))])
            for j in range(seiten):
                e = (m + j, m + (j + 1) % seiten, m + seiten)
                tri.append(e if i else e[::-1])
    return richtig(pos, nrm, np.array(tri))


def richtig(pos, nrm, tri):
    """Dreiecke so drehen, dass sie zur Normale passen"""
    f = np.cross(pos[tri[:, 1]] - pos[tri[:, 0]], pos[tri[:, 2]] - pos[tri[:, 0]])
    um = (f * nrm[tri].mean(1)).sum(1) < 0
    tri[um] = tri[um][:, ::-1]
    return pos, nrm, tri


def kasten(mitte, halb):
    """Quader mit eigenen Ecken je Seite"""
    pos, nrm, tri = [], [], []
    for a in range(3):
        for s in (-1, 1):
            u, v = [k for k in range(3) if k != a]
            for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                q = np.zeros(3)
                q[a], q[u], q[v] = s, x, y
                pos.append(np.array(mitte) + q * halb)
                nrm.append(np.eye(3)[a] * s)
            k = len(pos) - 4
            tri += [(k, k + 1, k + 2), (k, k + 2, k + 3)]
    return richtig(np.array(pos), np.array(nrm), np.array(tri))


def teil(stoff, form, **k):
    pos, nrm, tri = form
    return Part(stoff, pos, nrm, tri, col=farbe(len(pos), **k))


def bogen(m, r, von, bis, n=24, achse=(0, 1)):
    w = np.linspace(von, bis, n)
    p = np.tile(np.array(m, float), (n, 1))
    p[:, achse[0]] += np.cos(w) * r
    p[:, achse[1]] += np.sin(w) * r
    return p


def zaun():
    """Drei Meter Eisenzaun: Stäbe von zwölf Millimetern mit Spitzen, zwei Holme, Ringe dazwischen"""
    e = "hochrechnen_eisen"
    o = [teil(e, kasten((0, y, 0), (1.5, 0.016, 0.012))) for y in (0.22, 1.02, 1.22)]
    for x in np.arange(-1.44, 1.45, 0.12):
        o.append(teil(e, rohr([(x, 0, 0), (x, 1.36, 0)], 0.006, 6)))
        o.append(teil(e, rohr([(x, 1.35, 0), (x, 1.39, 0), (x, 1.50, 0)], [0.008, 0.022, 0.001], 6)))
    for x in np.arange(-1.38, 1.4, 0.12):
        o.append(teil(e, rohr(bogen((x, 1.12, 0), 0.052, 0, 2 * np.pi, 21), 0.005, 5, False)))
    for x in (-1.5, 1.5):
        o.append(teil(e, kasten((x, 0.8, 0), (0.03, 0.8, 0.03))))
        o.append(teil(e, rohr([(x, 1.6 + 0.09 * k, 0) for k in np.linspace(0, 1, 9)],
                              0.045 * np.sin(np.linspace(0.35, np.pi, 9)) + 0.001, 10)))
    write(OUT + "fence.skraw", o)


def rad():
    """Windrad ohne Mast: sechzehn schmale Holzblätter auf dünnen Speichen, dreht sich um z"""
    e, h = "hochrechnen_eisen", "hochrechnen_holz"
    o = [teil(e, rohr([(0, 0, -0.16), (0, 0, 0.16)], 0.09, 16))]
    for r in (0.55, 1.45):
        o.append(teil(e, rohr(bogen((0, 0, 0), r, 0, 2 * np.pi, 73), 0.012, 6, False)))
    for k in range(16):
        w = k / 16 * 2 * np.pi
        d, q = np.array([np.cos(w), np.sin(w), 0]), np.array([-np.sin(w), np.cos(w), 0])
        o.append(teil(e, rohr([d * 0.08, d * 1.5], 0.009, 6)))
        pos, nrm, tri = kasten((0, 0, 0), (0.42, 0.075, 0.006))
        n = np.cos(0.6) * np.array([0, 0, 1.0]) - np.sin(0.6) * q
        s = np.cross(n, d)
        m = np.stack([d, s, n], 1)
        o.append(teil(h, richtig(pos @ m.T + d * 1.0, nrm @ m.T, tri)))
    write(OUT + "wheel.skraw", o)


def geruest():
    """Gitterturm für das Windrad: vier Beine, Streben über Kreuz, fünf Meter hoch"""
    e = "hochrechnen_eisen"
    o = []
    b = lambda y: 0.75 - 0.6 * y / 5.0
    ecken = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    for x, z in ecken:
        o.append(teil(e, rohr([(x * b(y), y, z * b(y)) for y in (0, 5.0)], 0.028, 8)))
    for i in range(6):
        y0, y1 = i * 5 / 6, (i + 1) * 5 / 6
        for k in range(4):
            a, c = np.array(ecken[k]), np.array(ecken[(k + 1) % 4])
            p = lambda q, y: (q[0] * b(y), y, q[1] * b(y))
            o.append(teil(e, rohr([p(a, y0), p(c, y1)], 0.008, 6)))
            o.append(teil(e, rohr([p(c, y0), p(a, y1)], 0.008, 6)))
            o.append(teil(e, rohr([p(a, y1), p(c, y1)], 0.012, 6)))
    write(OUT + "tower.skraw", o)


def leine():
    """Zwei Holzmaste mit vier dünnen Seilen und Wimpeln, zehn Meter weit gespannt"""
    o = []
    for x in (-5, 5):
        o.append(teil("hochrechnen_holz", rohr([(x, -0.3, 0), (x, 4.4, 0)], [0.075, 0.05], 12)))
        o.append(teil("hochrechnen_holz", kasten((x, 4.05, 0), (0.04, 0.04, 0.5))))
    for k, z in enumerate((-0.45, -0.15, 0.15, 0.45)):
        x = np.linspace(-5, 5, 41)
        tief = 0.35 + 0.12 * k
        y = 4.1 - tief * (1 - (x / 5) ** 2)
        o.append(teil("hochrechnen_seil", rohr(np.stack([x, y, x * 0 + z], 1), 0.005, 5)))
        if k in (0, 3):
            for i in range(1, 40, 2):
                q = np.array([(x[i] - 0.10, y[i], z), (x[i] + 0.10, y[i], z), (x[i] + 0.02, y[i] - 0.30, z)])
                stoff = "hochrechnen_wimpel_" + "ab"[i // 2 % 2]
                c = farbe(3)
                c[:, 3] = (0, 0, 0.12)
                o.append(Part(stoff, q, np.tile((0, 0, 1.0), (3, 1)), [(0, 1, 2)], col=c))
    write(OUT + "line.skraw", o)


def fase(mitte, halb, f=0.03):
    """Quader mit gebrochenen Kanten: acht Ecken, jede in drei Punkte geteilt, als konvexe Hülle"""
    from itertools import product
    h = np.array(halb, float)
    p = []
    for v in product((-1, 1), repeat=3):
        for i in range(3):
            q = h - f
            q[i] = h[i]
            p.append(np.array(v) * q)
    p = np.array(p)
    pos, tri = [], []
    for n in [np.array(v, float) for v in product((-1, 0, 1), repeat=3) if any(v)]:
        n /= np.linalg.norm(n)
        d = p @ n
        e = p[d > d.max() - 1e-6]
        if len(e) < 3:
            continue
        u = np.cross(n, (0.3, 0.5, 0.81))
        u /= np.linalg.norm(u)
        m = e.mean(0)
        w = np.arctan2((e - m) @ np.cross(n, u), (e - m) @ u)
        e = e[np.argsort(w)]
        k = len(pos)
        pos += [(x, n) for x in e]
        tri += [(k, k + i, k + i + 1) for i in range(1, len(e) - 1)]
    return np.array([x[0] for x in pos]) + mitte, np.array([x[1] for x in pos]), np.array(tri)


def becken():
    """Gemauertes Wasserbecken, innen sechs mal drei Meter: behauene Quader, jeder etwas anders, oben Decksteine"""
    o = []
    s = "hochrechnen_quader"
    def reihe(a, b, y, hoch, breit, lang):
        a, b = np.array(a, float), np.array(b, float)
        l = np.linalg.norm(b - a)
        n = max(round(l / lang), 1)
        teile = np.cumsum(rng.uniform(0.75, 1.25, n))
        teile = np.concatenate([[0], teile / teile[-1]]) * l
        r = (b - a) / l
        for t0, t1 in zip(teile[:-1], teile[1:]):
            m = a + r * (t0 + t1) / 2
            halb = np.array([(t1 - t0) / 2 - 0.006, hoch / 2 - 0.004, breit / 2 + rng.uniform(-0.012, 0.012)])
            if abs(r[1]) > 0.5:
                halb = halb[[2, 1, 0]]
            q = (m[0], y + hoch / 2 + rng.uniform(-0.004, 0.004), m[1])
            o.append(teil(s, fase(q, halb, rng.uniform(0.012, 0.03)), ao=0.95))
    for k, (hoch, breit) in enumerate(((0.26, 0.34), (0.24, 0.32), (0.11, 0.46))):
        y = -0.05 + (0, 0.26, 0.50)[k]
        v = 0.17 * (k % 2)
        for z in (-1.67, 1.67):
            reihe((-3.34 + v, z), (3.34 - v, z), y, hoch, breit, 0.62)
        for x in (-3.17, 3.17):
            reihe((x, -1.5), (x, 1.5), y, hoch, breit, 0.62)
    write(OUT + "pool.skraw", o)


def feuerschale():
    """Eiserne Schale auf drei Beinen"""
    e = "hochrechnen_eisen"
    w = np.linspace(0, 2 * np.pi, 33)
    r = np.array([0.02, 0.16, 0.27, 0.34, 0.37, 0.355, 0.32, 0.25, 0.15, 0.02])
    y = np.array([0.72, 0.735, 0.79, 0.88, 0.97, 0.975, 0.89, 0.81, 0.765, 0.755])
    p = np.stack([np.outer(r, np.cos(w)), np.repeat(y[:, None], 33, 1), np.outer(r, np.sin(w))], -1)
    n = np.cross(np.gradient(p, axis=1), np.gradient(p, axis=0))
    n /= np.linalg.norm(n, axis=-1, keepdims=True).clip(1e-9)
    i = np.arange(9 * 32).reshape(9, 32) // 32 * 33 + np.arange(32)
    a, b, c, d = i, i + 1, i + 33, i + 34
    tri = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([b, d, c], -1).reshape(-1, 3)])
    p, n = p.reshape(-1, 3), n.reshape(-1, 3)
    if n[33 * 2 + 5] @ (p[33 * 2 + 5] - (0, 0.95, 0)) < 0:
        n = -n
    o = [teil(e, richtig(p, n, tri))]
    for k in range(3):
        q = k / 3 * 2 * np.pi + 0.4
        d = np.array([np.cos(q), 0, np.sin(q)])
        bein = [d * r + (0, y, 0) for r, y in ((0.40, 1.02), (0.36, 0.90), (0.26, 0.60), (0.30, 0.25), (0.46, 0.0))]
        o.append(teil(e, rohr(bein, 0.016, 8)))
    o.append(teil(e, rohr(bogen((0, 0.55, 0), 0.25, 0, 2 * np.pi, 33, (0, 2)), 0.010, 6, False)))
    write(OUT + "brazier.skraw", o)


becken()
feuerschale()
zaun()
rad()
geruest()
leine()
