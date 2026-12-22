"""Musik zum Flug"""

import numpy as np

import klang as K
from klang import MIDI, add, choir, drum, hall, horn, hp, lp, n, pan, pluck, strings
from .ablauf import LEN


def bordun(b, bar, y, ch, folge, kraft):
    """Streicher, Chor und Leier über den Akkorden"""
    for i, c in enumerate(folge):
        a, C, k = i * bar, ch[c], kraft[i]
        if a > LEN - 4:
            break
        for j, m in enumerate(C[:3]):
            add(y, pan(strings(MIDI(m), bar + 0.9, 0.9, 1.4, 0.45 + 0.5 * k), (0, -0.4, 0.4)[j]), a, 0.22 * k + 0.05)
        if k > 0.6:
            for j, m in enumerate(C[2:]):
                add(y, pan(strings(MIDI(m + 12), bar + 0.6, 0.7, 1.0, 0.5 * k), (-0.6, 0.1, 0.6)[j]), a, 0.09 * k)
        if i >= 12:
            for j, m in enumerate(C[2:]):
                add(
                    y,
                    pan(
                        choir(MIDI(m + (12 if k > 0.9 else 0)), bar + 1.1, 1.0, 0 if k > 0.9 else 1), (-0.6, 0, 0.6)[j]
                    ),
                    a,
                    0.14 * k,
                )
        # Leier: Achtel über den Akkord, im Finale nur noch Grundschlag
        if i < 16 or i >= 28:
            for q in range(8):
                if i < 2 and q % 2:
                    continue
                m = (C[2], C[4], C[3], C[4] + 12, C[2] + 12, C[4], C[3], C[4])[q]
                add(
                    y,
                    pan(pluck(MIDI(m), 2.0, 0.35), -0.35),
                    a + q * b / 2 + K.R.uniform(0, 0.014),
                    0.13 * K.R.uniform(0.7, 1.1),
                )


def melodie(b, bar, y):
    """Melodie: erst die Leier, dann die Hörner"""
    lied = [
        (0, 62, 2),
        (2, 65, 1),
        (3, 67, 1),
        (4, 69, 3),
        (7, 67, 1),
        (8, 65, 2),
        (10, 60, 2),
        (12, 64, 4),
        (16, 62, 2),
        (18, 65, 1),
        (19, 69, 1),
        (20, 70, 3),
        (23, 69, 1),
        (24, 67, 2),
        (26, 65, 2),
        (28, 64, 2),
        (30, 61, 2),
    ]
    for q, m, d in lied:
        add(y, pan(pluck(MIDI(m), 3.0, 0.6), 0.2), 4 * bar + q * b, 0.36) if q < 16 else None
        add(y, pan(pluck(MIDI(m), 3.0, 0.6), 0.2), 8 * bar + q * b, 0.38)
        add(y, pan(horn(MIDI(m - 12), d * b + 0.7, 0.3), -0.2), 8 * bar + q * b, 0.13)
    for q, m, d in lied:
        for o, g in ((-12, 0.40), (0, 0.20)):
            add(
                y,
                pan(horn(MIDI(m + o), d * b + 0.6, 0.12), (0.15, -0.15)[o == 0]),
                22 * bar + q * b * 0.75 if False else 22.5 * bar + q * b * 0.72,
                g,
            )


def trommeln(b, bar, dr, kraft):
    """Trommeln: einzelne Schläge am Tor und im Tempel, ab dem Drachen an der Burg treibend"""
    tief = [drum(2.6, 41, 0.55, 0.4) for _ in range(3)]
    mitte = [drum(0.8, 78, 0.15, 0.6) for _ in range(4)]
    for i in range(6, 30):
        a, k = i * bar, kraft[i]
        if i in (6, 7) or 14 <= i < 22:
            for q in (0,) if i < 18 else (0, 2.5):
                add(dr, pan(tief[i % 3], 0), a + q * b, 0.55 * k + 0.15)
        if 22 <= i < 29:
            for q in (0, 1.5, 2, 3.5):
                add(dr, pan(tief[int(q * 2) % 3], 0), a + q * b, 1.0 if q == 0 else 0.7)
            for q in (0.5, 1, 1.25, 2.5, 3, 3.25, 3.75):
                add(dr, pan(mitte[int(q * 4) % 4], (-0.5, 0.5)[int(q * 4) % 2]), a + q * b, 0.5 * K.R.uniform(0.7, 1))
        if i == 21:
            for q in range(12):
                add(dr, pan(mitte[q % 4], -0.6 + q * 0.1), a + (1 + q * 0.25) * b, 0.12 + 0.05 * q)
    add(dr, pan(drum(4.0, 36, 0.9, 0.5), 0), 29 * bar, 1.3)


def abmischen(y, dr):
    """Hall und langsamer Pegelausgleich, darüber die Trommeln"""
    m = hall(y, 4.4, 0.36, 5200) * 0.9
    d = hall(dr, 2.8, 0.22, 4200)
    m, d = m[: n(LEN + 4)], d[: n(LEN + 4)]
    # Langsamer Pegelausgleich: Die Leier im Tal soll nicht zehnmal leiser sein als das Finale
    from scipy.ndimage import uniform_filter1d

    r = np.sqrt(uniform_filter1d((m**2).mean(1), n(3.5), mode="nearest"))
    m = m * ((r + r.max() * 0.03) ** -0.52)[:, None]
    m = m - 0.45 * lp(m, 120)
    d = hp(d, 32)
    return m / np.percentile(np.abs(m), 99.95) * 0.60 + d / np.abs(d).max() * 0.85


def musik():
    """d-Moll, 72 Schläge: Bordun und Leier im Tal, Streicher im Dorf, Hörner am Tor, Trommeln und Chor an der Burg"""
    b = 60 / 72
    bar = 4 * b
    y = np.zeros((n(LEN + 6), 2))
    dr = np.zeros_like(y)
    ch = {
        "Dm": (38, 45, 50, 53, 57),
        "Bb": (34, 41, 50, 53, 58),
        "F": (41, 48, 53, 57, 60),
        "C": (36, 43, 52, 55, 60),
        "Gm": (31, 43, 50, 55, 58),
        "A": (33, 45, 52, 57, 61),
        "D": (38, 45, 50, 54, 57),
    }
    folge = "Dm Dm Bb Bb F C Dm Dm | Dm Bb F C Dm Bb Gm A | Dm Dm Bb C Dm Bb Gm A | Dm Bb F C Dm Gm A D".replace(
        "|", ""
    ).split()
    kraft = np.interp(
        np.arange(32),
        (0, 4, 7, 8, 15, 16, 20, 22, 23, 28, 29, 31),
        (0.35, 0.5, 0.7, 0.5, 0.75, 0.55, 0.5, 0.8, 1.0, 1.0, 0.7, 0.35),
    )
    bordun(b, bar, y, ch, folge, kraft)
    melodie(b, bar, y)
    trommeln(b, bar, dr, kraft)
    return abmischen(y, dr)
