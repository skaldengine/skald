"""Der Boden um den Fels: Wiese, Wasserbecken, Schlucht, Hügel. Höhen für Physik und Netz"""

import struct

import numpy as np

from form import F, WASSER
from rauschen import noise
from sdf import st

HALB, RASTER = 96.0, 0.25


def _rinne(x, z, pts):
    """Abstand zu einem Linienzug und seine Breite dort"""
    best = np.full(x.shape, 1e9, F)
    breit = np.zeros(x.shape, F)
    for (ax, az, aw), (bx, bz, bw) in zip(pts[:-1], pts[1:]):
        dx, dz = bx - ax, bz - az
        t = np.clip(((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz), 0, 1)
        d = np.hypot(x - ax - t * dx, z - az - t * dz)
        w = aw + (bw - aw) * t
        n = d - w < best - breit
        best, breit = np.where(n, d, best), np.where(n, w, breit)
    return best - breit


SCHLUCHT = [(9, 5.6, 1.9), (2, 5.4, 1.5), (-9, 5.4, 1.5), (-20, 6.5, 2.2), (-40, 4, 3.0), (-96, 10, 4.0)]
BUCHT = [(16, 22, 3.5), (9.5, 24.5, 2.2), (7.4, 28.5, 1.9), (7.6, 31, 1.2)]


def becken(x, z):
    """Abstand zum Ufer, im Wasser negativ"""
    a = np.hypot(np.maximum(np.abs(x - 19.5) - 5.5, 0), np.maximum(np.abs(z - 14.5) - 5.5, 0)) - 4.8
    return np.minimum(np.minimum(a, _rinne(x, z, BUCHT)), _rinne(x, z, SCHLUCHT))


def hoehe(x, z):
    x, z = np.asarray(x, F), np.asarray(z, F)
    p = np.stack([x.ravel(), np.zeros(x.size, F), z.ravel()], 1)
    n = lambda f, o, s: noise(p, f, o, 0.5, s).reshape(x.shape)
    r = np.hypot(x - 2, z - 12)
    y = 0.16 * n(0.16, 3, 1) + 0.04 * n(0.9, 3, 2)
    # Hügel ringsum, nach Westen offen für den Fluss
    y = y + st(26, 90, r) * (13 + 11 * n(0.025, 4, 3)) + 1.2 * st(12, 30, r) * np.clip(n(0.07, 3, 4) + 0.2, 0, 1)
    y = y * st(-0.5, 6, _rinne(x, z, SCHLUCHT))
    # Trampelpfad vom Start zur ersten Mauer
    pfad = st(1.5, 0.4, np.abs(x - 0.5 * np.sin(z * 0.4))) * st(11, 12.5, z) * st(31, 28, z)
    y = y - 0.05 * pfad
    u = becken(x, z) + 0.5 * n(0.35, 3, 5)
    tief = st(1.4, -3.2, u) * 4.2
    schlucht = _rinne(x, z, SCHLUCHT)
    tief = np.where((schlucht < 1.5) & (x < 8), np.maximum(st(1.0, -1.0, schlucht) * 2.6, 0), tief)
    y = np.where(u < 1.4, np.minimum(y, y * st(-1, 1.4, u) - tief), y)
    y = y + 0.10 * n(1.2, 3, 6) * st(0.5, -1, u)
    # Unter dem Fels liegt der Boden tiefer, damit er nirgends hindurchschaut
    return y.astype(F), u, pfad


def felder():
    a = np.arange(-HALB, HALB + 1e-3, RASTER, F)
    x, z = np.meshgrid(a, a)
    y, u, pfad = hoehe(x, z)
    return a, x, z, y, u, pfad


def schreibe_hoehen(pfad, a, y):
    open(pfad, "wb").write(struct.pack("<4sIff", b"SKHF", len(a), -HALB, RASTER) + y.astype("<f4").tobytes())


def netz(a, x, z, y, u, pfad):
    """Dicht in der Mitte, grob am Rand: vier Ringe mit gemeinsamen Ecken"""
    from skraw import Part

    n = len(a)
    N = np.stack([-np.gradient(y, RASTER, axis=1), np.ones_like(y), -np.gradient(y, RASTER, axis=0)], -1)
    N /= np.linalg.norm(N, axis=-1)[..., None]
    ufer = st(1.6, 0.0, u)
    fleck = noise(np.stack([x.ravel(), z.ravel() * 0, z.ravel()], 1), 0.45, 4, 0.5, 8).reshape(x.shape)
    boden = np.clip(np.maximum(np.maximum(pfad * 0.9, ufer), st(0.18, 0.42, fleck) * 0.7), 0, 1)
    hohl = np.clip(1 - 1.6 * np.clip(_glatt(y, 6) - y, 0, 0.35), 0.35, 1)
    P = np.stack([x, y, z], -1)
    C = np.stack([hohl, boden, 0.5 + 0.5 * fleck, np.zeros_like(y)], -1)
    teile = []
    k = 48  # Kacheln zu 12 m
    for i in range(0, n - 1, k):
        for j in range(0, n - 1, k):
            weit = np.hypot(x[i + k // 2, j + k // 2] - 3, z[i + k // 2, j + k // 2] - 10)
            q = 1 if weit < 34 else 2 if weit < 58 else 6
            iu, ju = np.arange(i, i + k + 1, q), np.arange(j, j + k + 1, q)
            idx = (iu[:, None] * n + ju[None]).ravel()
            w = len(ju)
            nr = np.arange(len(idx)).reshape(-1, w)
            g = nr[:-1, :-1].ravel()
            T = [np.stack([g, g + w, g + 1], 1), np.stack([g + 1, g + w, g + w + 1], 1)]
            p, m, c = (f.reshape(-1, f.shape[-1])[idx] for f in (P, N, C))
            # Schürze nach unten, sie verdeckt die Fugen zwischen feinen und groben Kacheln
            rand = np.concatenate([nr[0, :-1], nr[:-1, -1], nr[-1, :0:-1], nr[:0:-1, 0]])
            e = np.arange(len(rand))
            f = (e + 1) % len(rand)
            tief = p[rand] - np.array([0, 0.6, 0], F)
            o = len(p)
            T += [np.stack([rand, rand[f], o + e], 1), np.stack([rand[f], o + f, o + e], 1)]
            p, m, c = np.concatenate([p, tief]), np.concatenate([m, m[rand]]), np.concatenate([c, c[rand]])
            teile.append(((i, j), Part("klettern_boden", p, m, np.concatenate(T), None, c)))
    return teile


def _glatt(y, r):
    from scipy.ndimage import uniform_filter

    return uniform_filter(y, 2 * r + 1)
