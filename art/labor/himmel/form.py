"""Form des Bergtals im Wetterlabor: Berge aus Abtrag durch Bäche, in der Mitte See, Weg und Wiese."""

import os
import sys

import numpy as np
from numba import njit
from scipy.ndimage import gaussian_filter, map_coordinates

ART = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ROOT = os.path.dirname(ART)
sys.path.insert(0, ART)
from terrain import fbm, ss

N, STEP = 1536, 8.0
HALB = N * STEP / 2
SEE = (-14.0, -92.0, 62.0, 40.0)
SEE_Y = -1.35
HUETTE = (17.0, 14.0, 9.5)
WEG = np.array([(31, 60), (22, 44), (12, 32), (7.5, 20), (6, 8), (3, -6), (-2, -22), (-6, -38), (-9, -50)], float)


def weg_punkte():
    t = np.linspace(0, len(WEG) - 1.001, 900)
    i = t.astype(int)
    f = (t - i)[:, None]
    p = np.pad(WEG, ((1, 2), (0, 0)), mode="edge")
    a, b, c, d = p[i], p[i + 1], p[i + 2], p[i + 3]
    return 0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f**2 + (3 * b - a - 3 * c + d) * f**3)


PFAD = weg_punkte()


def weg(x, z):
    """Abstand zum Weg und Seite"""
    from scipy.spatial import cKDTree

    q = np.stack([np.ravel(x), np.ravel(z)], 1)
    d, i = cKDTree(PFAD).query(q)
    t = np.gradient(PFAD, axis=0)
    t /= np.linalg.norm(t, axis=1)[:, None]
    s = (q[:, 0] - PFAD[i, 0]) * -t[i, 1] + (q[:, 1] - PFAD[i, 1]) * t[i, 0]
    return d.reshape(np.shape(x)), s.reshape(np.shape(x))


def see(x, z):
    """Unter 1: im See"""
    r = np.hypot((x - SEE[0]) / SEE[2], (z - SEE[1]) / SEE[3])
    return r * (1 + 0.24 * fbm(x * 0.018 + 4, z * 0.018, 4)) + 0.02 * fbm(x * 0.16, z * 0.16, 3)


def mitte(x, z):
    """Talboden ohne Kleinkram"""
    y = 2.6 * fbm(x * 0.010 + 3, z * 0.010, 4) + 0.7 * fbm(x * 0.035, z * 0.035 + 8, 4)
    y = y + 3.2 * np.exp(-(((x - 6) / 34) ** 2) - ((z - 30) / 30) ** 2)
    y = y + 0.055 * np.clip(np.abs(x) - 60, 0, 400) + 0.012 * np.clip(-z - 120, 0, 400)
    s = see(x, z)
    y = y + (SEE_Y + 0.35 - y) * ss(1.45, 1.02, s)
    return y - 5.0 * ss(1.06, 0.45, s) - 0.5 * ss(1.02, 0.94, s)


@njit(cache=True)
def abtrag(h, schutz, dx, runden, k, dt, hebung):
    """Bäche graben sich ein: Gefälle mal Einzugsgebiet (implizit nach Braun und Willett)"""
    n = h.shape[0]
    nn = n * n
    hf = h.ravel().copy()
    pf, uf = schutz.ravel(), hebung.ravel()
    ziel = np.empty(nn, np.int64)
    weit = np.empty(nn)
    for _ in range(runden):
        for c in range(nn):
            i, j = c // n, c % n
            ziel[c], weit[c] = c, dx
            if i == 0 or j == 0 or i == n - 1 or j == n - 1:
                continue
            best = 0.0
            for a in range(-1, 2):
                for b in range(-1, 2):
                    if a or b:
                        q = (i + a) * n + j + b
                        w = dx * (1.41421 if a and b else 1.0)
                        g = (hf[c] - hf[q]) / w
                        if g > best:
                            best = g
                            ziel[c], weit[c] = q, w
        folge = np.argsort(hf)
        flaeche = np.full(nn, dx * dx)
        for m in range(nn - 1, -1, -1):
            c = folge[m]
            if ziel[c] != c:
                flaeche[ziel[c]] += flaeche[c]
        for m in range(nn):
            c = folge[m]
            if ziel[c] == c:
                continue
            f = k * dt * flaeche[c] ** 0.45 / weit[c] * (1 - pf[c])
            hf[c] = (hf[c] + uf[c] * dt + f * hf[ziel[c]]) / (1 + f)
    return hf.reshape(n, n)


@njit(cache=True)
def rutschen(h, dx, runden, steil):
    """Zu steile Hänge geben nach"""
    n = h.shape[0]
    for _ in range(runden):
        d = np.zeros_like(h)
        for i in range(1, n - 1):
            for j in range(1, n - 1):
                for a, b in ((1, 0), (0, 1), (1, 1), (1, -1)):
                    w = dx * (1.41421 if a and b else 1.0)
                    u = h[i, j] - h[i + a, j + b]
                    v = abs(u) - steil * w
                    if v > 0:
                        s = 0.12 * v * (1 if u > 0 else -1)
                        d[i, j] -= s
                        d[i + a, j + b] += s
        h = h + d
    return h


def talboden(Y, X, Z, achse):
    """Der Abtrag zieht im flachen Tal gerade Rillen. Dort liegt in Wirklichkeit Geröll: glatt, mit sanften Buckeln"""
    k = ss(330, 90, np.abs(X - achse) + 110 * fbm(X * 0.0023 + 7, Z * 0.0023, 4))
    glatt = gaussian_filter(Y, 9) + 5 * fbm(X * 0.0045, Z * 0.0045 + 3, 5) * ss(350, 700, np.hypot(X, Z))
    return Y + (glatt - Y) * k


def berge():
    """Höhenfeld 12 km × 12 km, einmal gerechnet und gemerkt"""
    datei = os.path.join(ROOT, "cache", "himmel_berge.npy")
    if os.path.exists(datei):
        return np.load(datei)
    a = (np.arange(N) + 0.5) * STEP - HALB
    X, Z = np.meshgrid(a, a, indexing="ij")
    achse = 260 * np.sin(Z / 1500 + 0.6) * ss(150, 1500, np.abs(Z))
    u = np.abs(X - achse) + 190 * fbm(X * 0.0011, Z * 0.0011 + 5, 4)
    weit = 1 + 1.7 * ss(300, 4500, Z)  # nach Westen öffnet sich das Tal
    hang = ss(130, 2300 * weit, u)
    kette = np.clip(0.55 + 0.75 * fbm(X * 0.00042 + 2, Z * 0.00042, 5, 0.5, True), 0.05, 1.4)
    Y = 1500 * hang**0.85 * kette * (1 - 0.62 * ss(700, 4500, Z)) + ss(400, 5500, -Z) * 560
    Y = Y + 160 * fbm(X * 0.0016, Z * 0.0016, 6, 0.55) * ss(100, 700, u)
    Y = Y + 0.02 * u
    innen = ss(520, 300, np.hypot(X, Z * 0.95))
    Y = Y + (mitte(X, Z) - Y) * innen
    heb = 0.9 * hang * kette
    Y = abtrag(Y, innen, STEP, 46, 0.055, 1.0, heb)
    Y = talboden(rutschen(Y, STEP, 24, 1.05), X, Z, achse)
    Y = np.maximum(Y, -20)
    np.save(datei, Y.astype(np.float32))
    return Y


FELD = None


def grob(x, z):
    global FELD
    if FELD is None:
        FELD = berge().astype(np.float64)
    return map_coordinates(FELD, [(x + HALB) / STEP - 0.5, (z + HALB) / STEP - 0.5], order=3, mode="nearest")


def hoehe(x, z):
    """Höhe und Masken: Erde, Kies am Ufer"""
    r = np.hypot(x, z * 0.95)
    nah = ss(470, 270, r)
    y = grob(x, z) * (1 - nah) + mitte(x, z) * nah
    fels = ss(300, 900, r)
    y = y + fels * (9 * fbm(x * 0.021, z * 0.021, 6, 0.55, True) + 3 * fbm(x * 0.09, z * 0.09, 4))
    y = y + (1 - fels) * (0.16 * fbm(x * 0.16, z * 0.16, 5) + 0.045 * fbm(x * 0.8, z * 0.8, 4))
    s = see(x, z)
    d, seite = weg(x, z)
    wob = 0.5 * fbm(x * 0.5, z * 0.5, 4)
    platz = np.hypot(x - HUETTE[0], z - HUETTE[1])
    y = y + (mitte(np.array([HUETTE[0]]), np.array([HUETTE[1]]))[0] - 0.05 - y) * ss(HUETTE[2], HUETTE[2] - 4, platz)
    tritt = np.maximum(ss(1.9, 0.7, d + wob), 0.8 * ss(7.6, 5.2, platz + 2 * wob))
    spur = np.exp(-(((np.abs(seite + 0.2 * fbm(x * 0.15, z * 0.15, 3)) - 0.66) / 0.20) ** 2)) * ss(2.2, 1.2, d)
    y = y - 0.10 * tritt - 0.085 * spur * (0.65 + 0.7 * fbm(x * 0.35, z * 0.35, 4))
    # Löcher im Weg: Hier steht nach dem Regen das Wasser
    y = y - 0.11 * tritt * ss(0.14, 0.42, fbm(x * 0.42 + 9, z * 0.42, 3))
    y = y + 0.014 * tritt * fbm(x * 3, z * 3, 4)
    ufer = ss(1.16, 1.02, s)
    erde = np.maximum(tritt, ufer)
    erde = np.maximum(erde, 0.7 * ss(0.42, 0.66, fbm(x * 0.12 + 30, z * 0.12, 5, 0.55)) * (r < 420))
    return y, erde, spur
