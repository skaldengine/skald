"""Zwei Kilometer Gebirgstal mit Trockenbach, vom Regen ausgewaschen: 8,4 Millionen Dreiecke, einen Meter fein.
-> games/labor/models/geometrie_tal.skraw, games/labor/geometrie.hgt.  python art/labor/geometrie/tal.py"""

import os, struct, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)) + "/../..")
import numba
import numpy as np
from scipy.ndimage import gaussian_filter, zoom

from rauschen import noise
from skraw import Part, write

SPIEL, HALB, N = "games/labor/", 1024.0, 2049
F = np.float32


def ss(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def bach(z):
    """Mitte des Bachs"""
    return 46 * np.sin(z / 171.0) + 21 * np.sin(z / 67.0 + 1.3) + 5 * np.sin(z / 23.0)


def rau(X, Z, f, o, seed, g=0.5):
    p = np.stack([X, np.full_like(X, 3.7), Z], -1).reshape(-1, 3)
    return noise(p, f, o, g, seed).reshape(X.shape)


def grat(X, Z, f, o, seed):
    """Grate statt Kuppen"""
    s, a, t = 0, 1.0, 0
    for k in range(o):
        # Jede Stufe gedreht, sonst laufen alle Grate am Raster des Rauschens entlang
        c, d = np.cos(0.6 + 2.4 * k), np.sin(0.6 + 2.4 * k)
        s = s + a * (1 - np.abs(rau(X * c - Z * d, X * d + Z * c, f * 2.03**k, 1, seed + k)) * 2.2)
        t += a
        a *= 0.5
    return s / t


@numba.njit(fastmath=True)
def regen(h, tropfen, leben, saat):
    """Tropfen laufen bergab, reißen Erde mit und lassen sie liegen, wo sie langsamer werden. Tempo, Fracht und Abtrag
    haben Grenzen: Ohne sie gräbt ein schneller Tropfen ein Loch, das den nächsten noch schneller macht"""
    np.random.seed(saat)
    n = h.shape[0]
    for _ in range(tropfen):
        x, y = np.random.random() * (n - 4) + 1, np.random.random() * (n - 4) + 1
        dx, dy, v, w, last = 0.0, 0.0, 1.0, 1.0, 0.0
        for _ in range(leben):
            i, j = int(x), int(y)
            u, t = x - i, y - j
            a, b, c, d = h[i, j], h[i + 1, j], h[i, j + 1], h[i + 1, j + 1]
            gx, gy = (b - a) * (1 - t) + (d - c) * t, (c - a) * (1 - u) + (d - b) * u
            dx, dy = dx * 0.12 - gx * 0.88, dy * 0.12 - gy * 0.88
            l = np.sqrt(dx * dx + dy * dy)
            if l < 1e-6:
                break
            dx, dy = dx / l, dy / l
            hier = a * (1 - u) * (1 - t) + b * u * (1 - t) + c * (1 - u) * t + d * u * t
            x, y = x + dx, y + dy
            if x < 1 or y < 1 or x >= n - 3 or y >= n - 3:
                break
            k, m = int(x), int(y)
            p, q = x - k, y - m
            dort = h[k, m] * (1 - p) * (1 - q) + h[k + 1, m] * p * (1 - q) + h[k, m + 1] * (1 - p) * q
            fall = dort + h[k + 1, m + 1] * p * q - hier
            kann = min(max(-fall, 0.02) * v * w * 5.0, 4.0)
            if last > kann or fall > 0:
                lege = min(last, fall, 0.2) if fall > 0 else min((last - kann) * 0.25, 0.2)
                last -= lege
                h[i, j] += lege * (1 - u) * (1 - t)
                h[i + 1, j] += lege * u * (1 - t)
                h[i, j + 1] += lege * (1 - u) * t
                h[i + 1, j + 1] += lege * u * t
            else:
                nimm = min((kann - last) * 0.3, -fall, 0.2)
                last += nimm
                # Breit abtragen, sonst entstehen Kerben von einem Meter
                for r in range(-2, 3):
                    for s in range(-2, 3):
                        g = max(0.0, 2.6 - np.sqrt(r * r + s * s)) / 26.65
                        e, f = min(max(i + r, 0), n - 1), min(max(j + s, 0), n - 1)
                        h[e, f] -= nimm * g
            v = min(np.sqrt(max(v * v - fall * 4.0, 0.01)), 5.0)
            w *= 0.985
    return h


def hoehen():
    # Große Formen auf halbem Raster auswaschen, dann verfeinern
    n = N // 2 + 1
    a = np.linspace(-HALB, HALB, n)
    X, Z = np.meshgrid(a, a, indexing="ij")
    U, V = 0.8 * X - 0.6 * Z, 0.6 * X + 0.8 * Z
    wx, wz = X + 130 * rau(U, V, 1 / 300, 4, 5), Z + 130 * rau(U, V, 1 / 300, 4, 9)
    nah = ss(40, 200, np.abs(X - bach(Z)))
    d = np.abs(X + (wx - X) * nah - bach(Z))
    hang = ss(70, 620, d) * 300 + ss(500, 1000, d) * 150
    schluss = ss(560, 1000, -wz) * 330 + ss(700, 1020, wz) * 200
    h = np.maximum(hang, schluss) + 0.35 * np.minimum(hang, schluss)
    fels = ss(60, 330, np.maximum(d, (np.abs(wz) - 430) * 1.2))
    h += fels * (150 * grat(wx, wz, 1 / 330, 6, 21) - 40) + 5 * rau(X, Z, 1 / 90, 4, 40) * (0.3 + fels)
    h = regen(h.astype(np.float64), 2_500_000, 130, 4)
    h = gaussian_filter(h, 0.6)
    h = zoom(h, N / n, order=3, mode="nearest")[:N, :N]
    a = np.linspace(-HALB, HALB, N)
    X, Z = np.meshgrid(a, a, indexing="ij")
    steil = np.hypot(*np.gradient(h))
    h += rau(X, Z, 1 / 14, 4, 60) * (0.45 + 2.6 * ss(0.5, 1.2, steil)) + 0.12 * rau(X, Z, 1 / 3.2, 2, 61)
    d = np.abs(X - bach(Z)) + 1.6 * rau(X, Z, 1 / 9, 3, 70)
    h -= 1.7 * ss(8.5, 3.0, d) + 0.8 * ss(22, 6, d)
    return X, Z, h - h[N // 2 + int(bach(0.0)), N // 2], d


def boden(X, Z, h, d):
    gx, gz = np.gradient(h)
    nrm = np.stack([-gx, np.ones_like(h), -gz], -1).reshape(-1, 3)
    hell = np.clip(1 + (h - gaussian_filter(h, 5)) * 0.35, 0.45, 1)
    kies = ss(7.2, 4.6, d + 1.5 * rau(X, Z, 1 / 2.6, 3, 80))
    kies = np.maximum(kies, ss(0.30, 0.42, rau(X, Z, 1 / 38, 4, 83)) * 0.9)
    moos = np.clip(ss(-0.12, 0.25, rau(X, Z, 1 / 21, 4, 90)) * (1 - kies), 0, 1)
    farbe = np.stack([hell, kies, moos, np.zeros_like(h)], -1).reshape(-1, 4)
    i = np.arange(N * N, dtype=np.uint32).reshape(N, N)
    # Diagonale entlang der Falllinie, damit Grate scharf bleiben
    a, b, c, e = i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]
    q = np.abs(h[:-1, :-1] - h[1:, 1:]) < np.abs(h[:-1, 1:] - h[1:, :-1])
    eins = np.where(q[..., None], np.stack([a, b, c], -1), np.stack([a, b, e], -1))
    zwei = np.where(q[..., None], np.stack([a, c, e], -1), np.stack([b, c, e], -1))
    tris = np.concatenate([eins.reshape(-1, 3), zwei.reshape(-1, 3)])
    ort = np.stack([X, h, Z], -1).reshape(-1, 3)
    write(SPIEL + "models/geometrie_tal.skraw", [Part("geometrie_boden", ort, nrm, tris, None, farbe)])


if __name__ == "__main__":
    X, Z, h, d = hoehen()
    print("Höhen", h.min(), h.max(), flush=True)
    assert -200 < h.min() and h.max() < 1200, "Die Auswaschung ist aus dem Ruder gelaufen"
    boden(X, Z, h, d)
    kopf = struct.pack("<4sIff", b"SKHF", N, -HALB, 2 * HALB / (N - 1))
    # Daneben schreiben: Die Datei kann über Hardlinks mit anderen Ordnern geteilt sein
    with open(SPIEL + "geometrie.hgt.tmp", "wb") as f:
        f.write(kopf + h.astype("<f4").tobytes())
    os.replace(SPIEL + "geometrie.hgt.tmp", SPIEL + "geometrie.hgt")
    if len(sys.argv) > 1:
        from PIL import Image

        gx, gz = np.gradient(h)
        l = np.clip((0.5 - 0.6 * gx + 0.3 * gz) / np.sqrt(1 + gx * gx + gz * gz), 0, 1)
        Image.fromarray((l.T[::2, ::2] * 255).astype(np.uint8)).save(sys.argv[1])
