"""Kutte: Rock, Umhang, Schulterkragen und zusammengefallene Kapuze fallen als Stoff auf den Körper aus leib.py.
Eigene Stoffrechnung (XPBD, viele kleine Schritte): Bahnen, die im Netz nichts als Ringe sind, rechnet sie in Sekunden.
python platz.py cpu -- python art/labor/gesichter/kutte.py  →  cache/gesichter/kutte.npz"""

import os, sys, time
import numpy as np
from numba import njit
from scipy.spatial import cKDTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from leib import koerper

ZIEL = "cache/gesichter/kutte.npz"
ECKE, WEITE = np.array([-0.6, -0.02, -0.6]), 0.01


def gitter():
    ax = [np.arange(a, b, WEITE) for a, b in ((-0.6, 0.6), (-0.02, 1.7), (-0.6, 0.6))]
    return np.stack(np.meshgrid(*ax, indexing="ij"), -1)


def darueber(D, g, p):
    """Die nächste Lage liegt auch auf dieser: Abstand zu beiden"""
    d, _ = cKDTree(p.reshape(-1, 3)).query(g.reshape(-1, 3), distance_upper_bound=0.08, workers=4)
    return np.minimum(D, np.minimum(d, 0.08).reshape(D.shape))


@njit(cache=True)
def tiefe(D, x, y, z):
    a, b, c = (x + 0.6) / WEITE, (y + 0.02) / WEITE, (z + 0.6) / WEITE
    i = min(max(int(a), 0), D.shape[0] - 2)
    j = min(max(int(b), 0), D.shape[1] - 2)
    k = min(max(int(c), 0), D.shape[2] - 2)
    a, b, c = a - i, b - j, c - k
    e = (D[i, j, k] * (1 - a) + D[i + 1, j, k] * a) * (1 - b) + (D[i, j + 1, k] * (1 - a) + D[i + 1, j + 1, k] * a) * b
    l = k + 1
    f = (D[i, j, l] * (1 - a) + D[i + 1, j, l] * a) * (1 - b) + (D[i, j + 1, l] * (1 - a) + D[i + 1, j + 1, l] * a) * b
    return e * (1 - c) + f * c


@njit(cache=True)
def zug(p, w, r, a, s, b, t, ruhe, weich):
    """Abstand zweier Ecken auf `ruhe` ziehen"""
    d0, d1, d2 = p[a, s, 0] - p[b, t, 0], p[a, s, 1] - p[b, t, 1], p[a, s, 2] - p[b, t, 2]
    l = (d0 * d0 + d1 * d1 + d2 * d2) ** 0.5 + 1e-12
    g = w[a] + w[b]
    if g == 0:
        return
    k = (l - ruhe) / (l * (g + weich))
    for i, d in enumerate((d0, d1, d2)):
        p[a, s, i] -= w[a] * k * d
        p[b, t, i] += w[b] * k * d


@njit(cache=True)
def rechnen(p, w, paare, ruhe, D, dick, schritte, dt, reib):
    R, n = p.shape[:2]
    v = np.zeros_like(p)
    h = 0.004
    for schritt in range(schritte):
        alt = p.copy()
        for i in range(R):
            if w[i] > 0:
                for j in range(n):
                    v[i, j, 1] -= 9.8 * dt
                    p[i, j] += v[i, j] * dt
        for q in range(len(paare)):
            di, dj, weich = int(paare[q, 0]), int(paare[q, 1]), paare[q, 2] / (dt * dt)
            # Jeden zweiten Schritt von hinten, sonst wandert der Stoff in eine Richtung
            for m in range((R - di) * n):
                if schritt % 2:
                    m = (R - di) * n - 1 - m
                i, j = m // n, m % n
                zug(p, w, R, i, j, i + di, (j + dj) % n, ruhe[q, i, j], weich)
        for i in range(R):
            if w[i] == 0:
                continue
            for j in range(n):
                x, y, z = p[i, j]
                t = dick - tiefe(D, x, y, z)
                an = t > 0
                if an:
                    g0 = tiefe(D, x + h, y, z) - tiefe(D, x - h, y, z)
                    g1 = tiefe(D, x, y + h, z) - tiefe(D, x, y - h, z)
                    g2 = tiefe(D, x, y, z + h) - tiefe(D, x, y, z - h)
                    l = (g0 * g0 + g1 * g1 + g2 * g2) ** 0.5 + 1e-9
                    p[i, j, 0] += g0 / l * t
                    p[i, j, 1] += g1 / l * t
                    p[i, j, 2] += g2 / l * t
                for k in range(3):
                    if an:
                        p[i, j, k] += (alt[i, j, k] - p[i, j, k]) * reib
                    v[i, j, k] = (p[i, j, k] - alt[i, j, k]) / dt * 0.9985
    return p


def fallen(D, p, weiter, dick, sek, biege, schraeg=2e-7, fest=1):
    """p: Startform (Reihen, n, 3). weiter: Der Zuschnitt ist um so viel weiter als die Startform"""
    ruhe, paare = [], []
    for di, dj, weich in (
        (0, 1, 0),
        (1, 0, 0),
        (1, 1, schraeg),
        (1, -1, schraeg),
        (0, 2, biege),
        (2, 0, biege),
        (0, 4, biege * 3),
    ):
        q = p[: len(p) - di] - np.roll(p[di:], -dj, 1)
        breite = weiter[: len(p) - di, None] if dj else 1.0
        l = np.linalg.norm(q, axis=2) * np.where(di and dj, (1 + breite) / 2, breite)
        ruhe.append(np.concatenate([l, np.zeros((di, p.shape[1]))]))
        paare.append((di, dj, weich))
    w = np.ones(len(p))
    w[:fest] = 0
    dt = 1 / 900
    return rechnen(p.copy(), w, np.array(paare, float), np.stack(ruhe), D, dick, int(sek / dt), dt, 0.10)


def wogen(a, seed, arten):
    r = np.random.default_rng(seed)
    return sum(
        np.sin(a * k + r.uniform(0, 6.3) + 0.8 * np.sin(a + r.uniform(0, 6.3))) * r.uniform(0.5, 1) for k in arten
    ) / len(arten)


def glocke(a, t, innen, aussen, fall, weit, hoch, amp, seed):
    """Erst flach über die Schultern, dann glockig nach unten"""
    lang = aussen - innen + fall
    flach = np.clip(t * lang / (aussen - innen), 0, 1)
    tief = np.clip((t * lang - (aussen - innen)) / fall, 0, 1)
    r = innen + (aussen - innen) * flach + weit * tief + amp * wogen(a, seed, (7, 9, 11, 14)) * (0.15 * flach + tief)
    y = np.full_like(a, hoch + 0.02 * (1 - flach) - fall * tief)
    return np.stack([np.cos(a) * r * 1.05, y, np.sin(a) * r * (1 - 0.26 * flach) + 0.015], 1)


def rock(a, t):
    r = 0.155 + 0.05 * t + 0.028 * wogen(a, 2, (11, 14, 17)) * (0.3 + t)
    return np.stack([np.cos(a) * r * 1.12, np.full_like(a, 1.04 - 1.02 * t), np.sin(a) * r * 0.95], 1)


def kapuze(a, t):
    """Rolle um den Hals: innen hoch, oben umgeschlagen, außen wieder herunter. Hinten hängt sie als Beutel tiefer"""
    h = (0.5 + 0.5 * np.sin(a)) ** 1.5
    x = np.interp(t, [0, 0.22, 0.36, 0.5, 0.8, 1], [0, 0.006, 0.03, 0.06, 0.085, 0.080])
    y = np.interp(t, [0, 0.22, 0.36, 0.5, 0.8, 1], [0, 0.055, 0.072, 0.055, -0.005, -0.03])
    r = 0.082 + x * (1 + 0.9 * h) + 0.006 * wogen(a, 6, (3, 5, 8)) * np.sin(np.pi * t)
    hoch = 1.485 + 0.045 * h + y * (1 + 0.5 * h) - 0.10 * h * np.clip(t - 0.5, 0, 1)
    return np.stack([np.cos(a) * r, hoch, np.sin(a) * r + 0.018], 1)


def main():
    g, out = gitter(), {}
    D = koerper(g.reshape(-1, 3)).reshape(g.shape[:3])
    schultern = lambda a, t: glocke(a, t, 0.080, 0.275, 0.52, 0.055, 1.490, 0.022, 3)
    darauf = lambda a, t: glocke(a, t, 0.086, 0.300, 0.11, 0.020, 1.530, 0.010, 4)
    teile = (
        ("rock", 240, 60, rock, 1.0, 0.006, 1.2, 4e-8),
        ("umhang", 320, 72, schultern, 1.10, 0.009, 2.2, 6e-8),
        ("kragen", 320, 36, darauf, 1.04, 0.008, 1.8, 2e-7),
        ("kapuze", 260, 44, kapuze, 1.20, 0.008, 1.0, 5e-8),
    )
    for name, n, reihen, form, weit, dick, sek, biege in teile:
        t0 = time.time()
        a, t = np.linspace(0, 2 * np.pi, n, endpoint=False), np.linspace(0, 1, reihen)
        p = np.stack([form(a, k) for k in t])
        weiter = 1 + (weit - 1) * np.clip(t * 4, 0, 1)
        p = fallen(D, p, weiter, dick, sek, biege)
        D = darueber(D, g, p)
        out[name + "_p"] = p.reshape(-1, 3)
        out[name + "_n"] = np.array([n, reihen])
        out[name + "_uv"] = np.stack([np.tile(a / (2 * np.pi), reihen), np.repeat(t, n)], 1)
        print("%s: %d Ecken, %.0f s" % (name, n * reihen, time.time() - t0), flush=True)
    np.savez(ZIEL, **out)


if __name__ == "__main__":
    main()
