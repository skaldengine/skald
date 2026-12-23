"""Schänke, Tür, Fass und Fackel der Klangszene. Aufruf über welt.py"""

import os, sys

HIER = os.path.dirname(os.path.abspath(__file__))
WURZEL = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))
sys.path.insert(0, os.path.join(WURZEL, "art"))
import numpy as np
from maserung import oct
from sdf import F
from skraw import Part, write

ZIEL = os.path.join(WURZEL, "games/labor/models")


class Bau:
    """Bretter und Balken mit gebrochenen Kanten"""

    def __init__(s):
        s.teile, s.r = {}, np.random.RandomState(9)

    def brett(s, mat, lo, hi, wackeln=0.006, fase=0.012):
        lo, hi = np.array(lo, F), np.array(hi, F)
        lo, hi = lo + s.r.uniform(-1, 1, 3) * wackeln, hi + s.r.uniform(-1, 1, 3) * wackeln
        c, h = (lo + hi) / 2, (hi - lo) / 2
        fase = min(fase, h.min() * 0.6)
        P, N, T = [], [], []
        for ax in range(3):
            u, v = [(1, 2), (2, 0), (0, 1)][ax]
            for sg in (-1, 1):
                k = len(P) * 4
                q = []
                for a, b in [(-1, -1), (1, -1), (1, 1), (-1, 1)]:
                    e = np.zeros(3)
                    e[ax], e[u], e[v] = sg * h[ax], a * (h[u] - fase), b * (h[v] - fase)
                    q.append(c + e)
                n = np.zeros(3)
                n[ax] = sg
                P.append(q)
                N.append([n] * 4)
                T += [[k, k + 1, k + 2], [k, k + 2, k + 3]] if sg > 0 else [[k, k + 2, k + 1], [k, k + 3, k + 2]]
        # Fasen an den zwölf Kanten
        for ax in range(3):
            u, v = [(1, 2), (2, 0), (0, 1)][ax]
            for a in (-1, 1):
                for b in (-1, 1):
                    k = len(P) * 4
                    e = np.zeros((4, 3))
                    e[:, ax] = np.array([-1, 1, 1, -1]) * (h[ax] - fase)
                    e[:2, u], e[:2, v] = a * h[u], b * (h[v] - fase)
                    e[2:, u], e[2:, v] = a * (h[u] - fase), b * h[v]
                    n = np.zeros(3)
                    n[u], n[v] = a * 0.707, b * 0.707
                    P.append(list(c + e))
                    N.append([n] * 4)
                    d = [[k, k + 1, k + 2], [k, k + 2, k + 3]]
                    T += d if a * b > 0 else [t[::-1] for t in d]
        t = s.teile.setdefault(mat, ([], [], [], [], []))
        o = sum(len(x) for x in t[0])
        P = np.array(P, F).reshape(-1, 3)
        t[0].append(P)
        t[1].append(np.array(N, F).reshape(-1, 3))
        t[2].append(np.array(T) + o)
        faser = np.eye(3)[[2 if mat == "klang_schindel" else h.argmax()]]
        t[4].append(np.tile((oct(faser) + 3).astype(F), (len(P), 1)))
        t[3].append(np.tile(np.array([[1, 0, s.r.rand(), s.r.uniform(0, 0.4)]], F), (len(P), 1)))

    def rund(s, mat, a, r, l, n=20, bauch=0.12):
        """Stehendes Fass oder Pfosten"""
        a = np.array(a, F)
        h = np.linspace(0, 1, 9)
        w = np.linspace(0, 2 * np.pi, n + 1)
        rr = r * (1 + bauch * np.sin(h * np.pi)) - 0.006 * (np.arange(9) % 3 == 1)
        P = np.array([[a + [np.cos(x) * q, y * l, np.sin(x) * q] for x in w] for y, q in zip(h, rr)], F).reshape(
            -1, 3
        )
        N = np.array([[[np.cos(x), 0, np.sin(x)] for x in w] for _ in h], F).reshape(-1, 3)
        i = np.arange(8)[:, None] * (n + 1) + np.arange(n)
        T = np.stack([i, i + n + 1, i + n + 2, i, i + n + 2, i + 1], -1).reshape(-1, 3)
        k = len(P)
        deckel = [a + [np.cos(x) * rr[-1], l * 0.96, np.sin(x) * rr[-1]] for x in w]
        P = np.concatenate([P, [a + [0, l * 0.96, 0]], deckel])
        N = np.concatenate([N, np.tile([[0, 1, 0]], (n + 2, 1))])
        T = np.concatenate([T, [[k, k + j + 2, k + j + 1] for j in range(n)]])
        t = s.teile.setdefault(mat, ([], [], [], [], []))
        o = sum(len(x) for x in t[0])
        t[0].append(P.astype(F))
        t[1].append(N.astype(F))
        t[2].append(T + o)
        t[4].append(np.tile((oct(np.eye(3)[[1]]) + 3).astype(F), (len(P), 1)))
        t[3].append(np.tile(np.array([[1, 0, s.r.rand(), 0.2]], F), (len(P), 1)))

    def fertig(s, name):
        parts = [Part(m, *(np.concatenate(k) for k in (p, n, t, u, c))) for m, (p, n, t, c, u) in s.teile.items()]
        write(os.path.join(ZIEL, "klang_%s.skraw" % name), parts)


# Schänke: innen 6 × 5,2 m, Boden bei y = 0, die Tür liegt in der Wand bei x = -3, Öffnung z -0,55 … 0,55
def schaenke():
    b = Bau()
    X, Z, H, D = 3.0, 2.6, 2.7, 0.16
    # Steinsockel und Dielen
    b.brett("klang_stein", (-X - 0.3, -0.5, -Z - 0.3), (X + 0.3, 0.02, Z + 0.3), 0, 0.03)
    for i in range(20):
        z = -Z + i * 2 * Z / 20
        b.brett("klang_dielen", (-X, 0.0, z + 0.004), (X, 0.05, z + 2 * Z / 20 - 0.004), 0.003, 0.004)
    # Blockwände, Lage für Lage, mit Tür und zwei Fenstern
    n = 13
    for i in range(n):
        y0, y1 = 0.05 + i * H / n, 0.05 + (i + 1) * H / n - 0.004
        tuer = y0 < 2.1
        fenster = 1.0 < y1 and y0 < 1.75
        rest = [(-Z - D, -0.55), (0.55, Z + D)] if tuer else [(-Z - D, Z + D)]
        for a, e in rest:
            b.brett("klang_balken", (-X - D, y0, a), (-X, y1, e), 0.008, 0.03)
        hinten = [(-Z - D, -0.6), (0.6, Z + D)] if fenster else [(-Z - D, Z + D)]
        for a, e in hinten:
            b.brett("klang_balken", (X, y0, a), (X + D, y1, e), 0.008, 0.03)
        for sg in (-1, 1):
            lage = [(-X - D - 0.18, -1.5), (-0.5, X + D + 0.18)] if fenster else [(-X - D - 0.18, X + D + 0.18)]
            for a, e in lage:
                z0, z1 = sorted((sg * Z, sg * (Z + D)))
                b.brett("klang_balken", (a, y0, z0), (e, y1, z1), 0.008, 0.03)
    # Rahmen
    for z in (-0.68, 0.55):
        b.brett("klang_dielen", (-X - D - 0.05, 0.02, z), (-X + 0.04, 2.2, z + 0.13), 0.004)
    b.brett("klang_dielen", (-X - D - 0.07, 2.12, -0.8), (-X + 0.05, 2.28, 0.8), 0.004)
    for sg in (-1, 1):
        z0, z1 = sorted((sg * (Z + 0.06), sg * (Z + 0.10)))
        b.brett("klang_scheibe", (-1.5, 1.05, z0), (-0.5, 1.7, z1), 0, 0.002)
        z0, z1 = sorted((sg * (Z - 0.02), sg * (Z + D + 0.03)))
        for a in (-1.56, -1.03, -0.53):
            b.brett("klang_dielen", (a, 1.0, z0), (a + 0.06, 1.76, z1), 0.002)
        for y in (0.97, 1.34, 1.72):
            b.brett("klang_dielen", (-1.58, y, z0), (-0.46, y + 0.05, z1), 0.002)
    b.brett("klang_scheibe", (X + 0.06, 1.05, -0.6), (X + 0.10, 1.7, 0.6), 0, 0.002)
    # Decke und Giebeldach mit Schindeln
    for i in range(14):
        x = -X - D + i * (2 * X + 2 * D) / 14
        b.brett("klang_dielen", (x, H + 0.05, -Z - D), (x + 0.45, H + 0.12, Z + D), 0.004, 0.004)
    steig = 0.72
    for sg in (-1, 1):
        for r in range(13):
            z = sg * (Z + 0.75 - r * 0.262)
            y = H + 0.12 + (Z + 0.75 - abs(z)) * steig - 0.42
            for k in range(25):
                x = -X - 0.75 + k * 0.302 + (r % 2) * 0.14
                z0, z1 = sorted((z, z - sg * 0.38))
                hub = b.r.uniform(-0.012, 0.018)
                b.brett("klang_schindel", (x, y + hub, z0), (x + 0.29, y + hub + 0.05, z1), 0.01, 0.006)
    for x in (-X - D, X):
        for i in range(14):
            y = H + 0.1 + i * 0.16
            w = Z + 0.05 - (y - H - 0.1) / steig * 0.98
            if w > 0.1:
                b.brett("klang_balken", (x, y, -w), (x + D, y + 0.155, w), 0.006, 0.02)
    b.brett("klang_balken", (-X - 0.85, H + 2.0, -0.09), (X + 0.85, H + 2.16, 0.09), 0.004)
    # Innen: Tisch, Bänke, Schanktisch, Fässer
    b.brett("klang_dielen", (-1.0, 0.72, -1.7), (1.3, 0.78, -0.8), 0.004)
    for x in (-0.8, 1.0):
        b.brett("klang_balken", (x, 0.05, -1.5), (x + 0.1, 0.72, -1.0), 0.004)
    for z in (-2.2, -0.55):
        b.brett("klang_dielen", (-1.0, 0.42, z), (1.3, 0.47, z + 0.28), 0.004)
        for x in (-0.8, 1.0):
            b.brett("klang_balken", (x, 0.05, z + 0.05), (x + 0.08, 0.42, z + 0.23), 0.004)
    b.brett("klang_dielen", (1.5, 1.0, 0.3), (2.1, 1.06, 2.4), 0.004)
    b.brett("klang_balken", (1.6, 0.05, 0.4), (2.0, 1.0, 2.3), 0.004)
    for z in (0.7, 1.4, 2.1):
        b.rund("klang_balken", (2.6, 0.05, z), 0.28, 0.8)
    # Außen: Fässer, Bank, Schild
    for x, z, r in ((-3.75, 1.6, 0.3), (-3.6, 2.35, 0.27), (-4.1, 2.2, 0.25)):
        b.rund("klang_balken", (x, -0.25, z), r, 0.95)
    b.brett("klang_dielen", (-3.8, 0.38, -2.3), (-3.4, 0.44, -1.0), 0.004)
    for z in (-2.2, -1.2):
        b.brett("klang_balken", (-3.72, -0.25, z), (-3.5, 0.38, z + 0.1), 0.004)
    b.brett("klang_balken", (-4.5, 2.45, 0.85), (-3.1, 2.53, 0.93), 0.004)
    b.brett("klang_dielen", (-4.4, 1.85, 0.87), (-3.55, 2.35, 0.91), 0.003)
    b.fertig("schaenke")
    # Türblatt, die Angel liegt im Ursprung, es reicht bis z = 1,08
    t = Bau()
    for i in range(6):
        t.brett(
            "klang_dielen", (-0.025, 0.06, i * 0.18 + 0.002), (0.025, 2.1, (i + 1) * 0.18 - 0.002), 0.002, 0.004
        )
    for y in (0.35, 1.7):
        t.brett("klang_eisen", (-0.034, y, 0.0), (-0.024, y + 0.07, 0.85), 0, 0.003)
    t.brett("klang_eisen", (-0.075, 1.02, 0.94), (-0.02, 1.12, 0.97), 0, 0.004)
    t.fertig("tuer")


def rolle():
    """Fass zum Rollen, liegt längs z"""
    b = Bau()
    b.rund("klang_balken", (0, -0.45, 0), 0.3, 0.9)
    for p, n, t, c, u in b.teile.values():
        u[:] = [np.tile((oct(np.eye(3)[[2]]) + 3).astype(F), (len(k), 1)) for k in u]
        for k in range(len(p)):
            p[k] = p[k][:, [0, 2, 1]] * np.array([1, -1, 1], F)
            n[k] = n[k][:, [0, 2, 1]] * np.array([1, -1, 1], F)
    b.fertig("fass")


def fackel():
    b = Bau()
    b.rund("klang_balken", (0, -0.55, 0), 0.028, 0.6, 10, 0.05)
    b.rund("klang_eisen", (0, -0.02, 0), 0.07, 0.12, 12, -0.25)
    b.brett("klang_eisen", (-0.02, -0.35, -0.22), (0.02, -0.31, 0.0), 0, 0.004)
    b.fertig("fackel")
