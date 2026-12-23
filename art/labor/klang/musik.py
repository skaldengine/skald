"""Musik der Klangszene, ganz gerechnet: fünf Spuren (draußen, im Berg), ein Motiv, eine Weise für die Schänke
python art/labor/klang/musik.py"""

import numpy as np
from ton import R, band, floete, flaeche, halle, hz, legen, saite, schreiben, trommel

BPM, TAKTE = 72, 8
S = 60 / BPM
N = int(round(TAKTE * 4 * S * R))


def leer(n=N):
    return np.zeros((n, 2))


# d-Moll dorisch: Dm9 – C – G/H – Dm – Bb – F/A – Gm7 – Asus4
AKKORDE = [
    (50, 57, 64, 65),
    (48, 55, 60, 64),
    (47, 55, 59, 62),
    (50, 57, 62, 65),
    (46, 53, 58, 62),
    (45, 53, 57, 60),
    (43, 50, 58, 65),
    (45, 52, 57, 62),
]


def weite():
    """Streicher"""
    y, r = leer(), np.random.RandomState(1)
    for i, a in enumerate(AKKORDE):
        for m in a:
            legen(y, flaeche(hz(m), 4 * S + 1.6, r, 1.1, 1.9, 3.0), i * 4 * S, 0.5)
        legen(y, flaeche(hz(a[0] - 12), 4 * S + 1.0, r, 0.8, 1.2, 1.6, 3), i * 4 * S, 0.45)
    schreiben("klang_music_strings", halle(y, 2.6, laut=0.35, dunkel=3500), rms=-27)


def harfe():
    y, r = leer(), np.random.RandomState(2)
    for i, a in enumerate(AKKORDE):
        t = [a[0], a[1], a[2], a[3], a[2] + 12, a[3], a[2], a[1]]
        for k, m in enumerate(t):
            if (i * 8 + k) % 11 == 7:
                continue
            v = 0.55 + 0.25 * (k % 4 == 0) + r.uniform(-0.08, 0.08)
            legen(
                y,
                saite(hz(m), 3.0, v, 2.4, 0.55, 0.23, r),
                (i * 4 + k * 0.5) * S + r.uniform(0, 0.012),
                v,
                0.3 + 0.05 * k,
            )
    schreiben("klang_music_harp", halle(y, 2.0, laut=0.3), rms=-28)


def lied():
    """Flöte, erscheint erst bei höherer Spannung"""
    y, r = leer(), np.random.RandomState(3)
    noten = [(0, 3, 74), (3, 1, 76), (4, 3, 77), (7, 1, 76), (8, 2, 74), (10, 2, 71), (12, 3.6, 69)]
    noten += [
        (16, 2, 70),
        (18, 1, 72),
        (19, 1, 74),
        (20, 3, 72),
        (23, 1, 69),
        (24, 2, 70),
        (26, 1, 67),
        (27, 1, 65),
        (28, 3.7, 64),
    ]
    for t, d, m in noten:
        legen(y, floete(hz(m), d * S + 0.08, r), t * S, 0.6, 0.56)
    schreiben("klang_music_flute", halle(y, 2.4, laut=0.4), rms=-28)


def puls():
    """Trommeln für die hohe Spannung"""
    y, r = leer(), np.random.RandomState(4)
    for i in range(TAKTE):
        for t, f, v in (
            (0, 62, 1),
            (0.75, 92, 0.35),
            (1.5, 62, 0.7),
            (2, 92, 0.6),
            (2.75, 92, 0.3),
            (3, 62, 0.55),
            (3.5, 118, 0.4),
        ):
            legen(
                y,
                trommel(f, 1.4, r, 0.35 if f < 70 else 0.7),
                (i * 4 + t) * S + r.uniform(0, 0.006),
                v,
                0.5 + (f - 80) / 200,
            )
        for k in range(8):
            z = band(r.randn(int(0.09 * R)), 5000, 13000, 1) * np.exp(-np.arange(int(0.09 * R)) / R / 0.018)
            legen(y, z, (i * 4 + k * 0.5 + 0.25) * S, 0.10 + 0.05 * (k % 2), 0.7)
    schreiben("klang_music_drums", halle(y, 1.4, laut=0.2, dunkel=3000), rms=-24)


def tiefe():
    """Im Berg: tiefer Bordun mit wandernden Obertönen und Glastönen"""
    y, r = leer(), np.random.RandomState(5)
    t = np.arange(N) / R
    for f, a in ((36.75, 1), (73.5, 0.8), (110.25, 0.45), (147, 0.3), (220.5, 0.16), (294, 0.1), (330.75, 0.07)):
        for p in (0.25, 0.75):
            # Ganze Schwingungen in der Schleife
            g = round(f * (1 + r.uniform(-0.002, 0.002)) * N / R) * R / N
            z = 0.6 + 0.4 * np.sin(2 * np.pi * r.randint(1, 5) * t * R / N + r.uniform(0, 6))
            y += (a * z * np.sin(2 * np.pi * g * t + r.uniform(0, 6)))[:, None] * [
                np.cos(p * 1.57),
                np.sin(p * 1.57),
            ]
    for i, m in enumerate((86, 81, 88, 77, 84, 89, 81, 76)):
        n = int(5 * R)
        s = np.arange(n) / R
        f = hz(m)
        k = sum(
            l * np.sin(2 * np.pi * f * q * s) * np.exp(-s / d)
            for q, l, d in ((1, 1, 1.8), (2.76, 0.3, 0.7), (5.4, 0.12, 0.25))
        )
        legen(y, k * np.minimum(s / 0.004, 1), (i * 4 + 1.5 * (i % 2)) * S, 0.16, r.uniform(0.2, 0.8))
    schreiben("klang_music_deep", halle(y, 3.5, laut=0.5, dunkel=4000), rms=-28)


def motiv():
    """Aufschwung für den Blick auf den Wasserfall, auf dem Schlag einzusetzen"""
    r = np.random.RandomState(6)
    y = leer(int(6 * R))
    for k, m in enumerate((50, 57, 62, 65, 69, 74, 77, 81)):
        legen(y, saite(hz(m), 3.5, 0.8, 2.8, 0.7, 0.2, r), k * S / 4, 0.6, 0.2 + 0.08 * k)
    for m in (50, 57, 62, 66, 69, 74):
        legen(y, flaeche(hz(m), 4.2, r, 0.5, 2.6, 4.5), 1.6 * S, 0.35)
    schreiben(
        "klang_music_vista", halle(y, 2.8, laut=0.4, rund=False)[: int(7.5 * R)] * _ende(int(7.5 * R)), rms=-24
    )


def _ende(n):
    return np.clip((n - np.arange(n)) / (1.5 * R), 0, 1)[:, None]


def schaenke():
    """Tanzweise im 6/8: Laute, Fiedel, Trommel, Bass. Mono, denn sie kommt von einem Ort"""
    s = 60 / 116 / 2
    takte = 16
    y = leer(int(round(takte * 6 * s * R)))
    r = np.random.RandomState(9)
    a = [
        (69, 1),
        (74, 2),
        (76, 1),
        (77, 2),
        (76, 1),
        (74, 2),
        (72, 1),
        (69, 2),
        (67, 1),
        (69, 3),
        (74, 2),
        (77, 1),
        (81, 2),
        (79, 1),
        (77, 2),
        (76, 1),
    ]
    b = [
        (81, 2),
        (81, 1),
        (79, 2),
        (77, 1),
        (76, 2),
        (77, 1),
        (79, 3),
        (77, 2),
        (76, 1),
        (74, 2),
        (72, 1),
        (69, 2),
        (73, 1),
        (74, 3),
    ]
    t = 0
    for teil in (a[:-2] + [(76, 3)], a[:9] + [(74, 3), (73, 2), (76, 1), (74, 6)], b, b):
        for m, d in teil:
            if t >= takte * 6:
                break
            v = 0.9 if t % 3 == 0 else 0.65
            legen(y, _fiedel(hz(m), d * s, r) * v, t * s, 0.5)
            legen(y, saite(hz(m - 12), 1.2, v, 1.0, 0.7, 0.12, r), t * s, 0.7)
            t += d
    grund = [50, 50, 48, 50, 50, 48, 45, 50, 53, 48, 50, 45, 53, 48, 45, 50]
    for i, g in enumerate(grund):
        terz = 4 if g in (48, 53, 45) else 3
        for k in range(6):
            z = (g, g + 12, g + 12 + terz)[(k % 3 > 0) + (k % 3 > 1)]
            legen(
                y,
                saite(hz(z), 0.9, 0.7 if k % 3 == 0 else 0.4, 0.8, 0.6, 0.15, r),
                (i * 6 + k) * s + r.uniform(0, 0.01),
                0.8,
            )
        for k, f, v in ((0, 78, 1), (2, 120, 0.3), (3, 95, 0.7), (5, 120, 0.4)):
            legen(y, trommel(f, 0.7, r, 0.8), (i * 6 + k) * s, 0.8 * v)
    schreiben("klang_tavern", y.mean(1), rms=-20)


def _fiedel(f, sek, r):
    """Gestrichene Saite: Sägezahn durch die Resonanzen eines Korpus"""
    n = int((sek + 0.05) * R)
    t = np.arange(n) / R
    vib = 0.005 * np.sin(2 * np.pi * 5.6 * t + r.uniform(0, 6)) * np.clip(t / 0.2, 0, 1)
    ph = np.cumsum(f * (1 + vib + 0.002 * band(r.randn(n), hi=20, n=1))) / R
    y = sum(np.sin(2 * np.pi * k * ph) / k for k in range(1, int(min(24, 15000 / f))))
    y = y + 0.12 * band(r.randn(n), 2000, 8000, 1)
    k = 0.4 * y
    for m, b, l in ((290, 60, 1.0), (460, 90, 1.0), (1100, 300, 0.8), (2600, 900, 0.9)):
        k = k + l * band(y, m - b, m + b, 1)
    return k * np.minimum(t / 0.03, 1) * np.clip((n / R - t) / 0.05, 0, 1)


if __name__ == "__main__":
    for f in (weite, harfe, lied, puls, tiefe, motiv, schaenke):
        f()
