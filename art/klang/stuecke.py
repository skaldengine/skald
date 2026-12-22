"""Musik am Lagerfeuer, am Ende und beim Erwachen"""

import numpy as np

from .instrumente import MIDI, choir, drum, horn, level, pan, pluck, strings
from .werkzeug import R, add, addw, hall, n, save, t


def musik_ruhe():
    """Lagerfeuer: Leier über weitem Bordun, d-Moll, 72 Schläge"""
    b = 60 / 72
    bars = 20
    L = bars * 4 * b
    y = np.zeros((n(L), 2))
    chords = [(38, 45, 53, 57), (34, 41, 53, 58), (41, 48, 53, 57), (36, 43, 52, 55)] * 5
    for i, c in enumerate(chords):
        a = i * 4 * b
        for j, m in enumerate(c):
            addw(
                y, pan(strings(MIDI(m), 4 * b + 0.8, 1.6, 1.4, 0.55), (-0.5, 0.4, -0.2, 0.5)[j]), a, 0.16 if j else 0.24
            )
        if i >= 8:
            for j, m in enumerate(c[2:]):
                addw(y, pan(choir(MIDI(m + 12), 4 * b + 1.2, 1.6, 1), (-0.6, 0.6)[j]), a, 0.12)
    mel = [
        (0, 62),
        (1, 65),
        (1.5, 64),
        (2, 62),
        (3, 57),
        (4, 58),
        (5, 62),
        (6, 65),
        (7, 64),
        (8, 60),
        (9, 65),
        (9.5, 67),
        (10, 69),
        (11.5, 67),
        (12, 64),
        (13, 60),
        (14, 62),
        (15, 57),
    ]
    arp = {0: (50, 57, 62, 65), 1: (46, 53, 58, 62), 2: (53, 57, 60, 65), 3: (48, 55, 60, 64)}
    for r in range(5):
        for q, m in mel:
            if r in (0, 1, 3) or q % 2 == 0:
                h = R.uniform(0, 0.018)
                addw(y, pan(pluck(MIDI(m), 2.6, 0.5), 0.15), (r * 16 + q) * b + h, 0.34 * R.uniform(0.8, 1.1))
        if r >= 1:
            for k in range(32):
                addw(
                    y,
                    pan(pluck(MIDI(arp[k // 8][(0, 2, 1, 3, 2, 3, 1, 2)[k % 8]]), 1.6, 0.25), -0.35),
                    (r * 16 + k * 0.5) * b + R.uniform(0, 0.012),
                    0.13 * R.uniform(0.7, 1.1),
                )
    save("musik_ruhe", level(hall(y, 4.5, 0.38, 5200, wrap=True), 1.1), 0.7, False)


def musik_ende():
    b = 60 / 60
    L = 16 * 4 * b
    y = np.zeros((n(L), 2))
    ch = [
        (38, 50, 57, 62, 65),
        (34, 50, 58, 62, 65),
        (41, 48, 57, 60, 65),
        (36, 48, 55, 60, 64),
        (38, 50, 57, 62, 66),
        (43, 50, 58, 62, 67),
        (34, 46, 58, 62, 65),
        (33, 45, 57, 61, 64),
    ] * 2
    for i, c in enumerate(ch):
        for j, m in enumerate(c):
            addw(y, pan(strings(MIDI(m), 4 * b + 0.6, 1.1, 1.2, 0.8), -0.6 + j * 0.3), i * 4 * b, 0.20)
            if j > 1:
                addw(y, pan(choir(MIDI(m), 4 * b + 0.8, 1.2, 0), 0.6 - j * 0.3), i * 4 * b, 0.16)
    mel = [
        (0, 69, 3),
        (3, 67, 1),
        (4, 65, 3),
        (7, 62, 1),
        (8, 60, 2),
        (10, 65, 2),
        (12, 64, 4),
        (16, 66, 3),
        (19, 69, 1),
        (20, 70, 3),
        (23, 67, 1),
        (24, 65, 2),
        (26, 62, 2),
        (28, 61, 2),
        (30, 64, 2),
    ]
    for r in (0, 1):
        for q, m, d in mel:
            addw(y, pan(horn(MIDI(m), d * b + 0.8, 0.25), 0.1), (r * 32 + q) * b, 0.30)
            addw(y, pan(pluck(MIDI(m + 12), 2.4, 0.5), -0.3), (r * 32 + q) * b, 0.16)
    save("musik_ende", level(hall(y, 4.6, 0.4, 5600, wrap=True), 1.2), 0.75, False)


def musik_erwachen():
    """Unter der Zwischenszene: tiefes Beben, anschwellender Chor"""
    L = 26.0
    y = np.zeros((n(L), 2))
    x = t(L)
    for m, a, g in (
        (26, 0, 0.5),
        (38, 0, 0.4),
        (39, 7, 0.3),
        (45, 11, 0.3),
        (50, 14, 0.3),
        (51, 16, 0.3),
        (57, 18, 0.25),
    ):
        add(y, pan(strings(MIDI(m), L - a - 2.2, 5, 2, 0.6), R.uniform(-0.5, 0.5)), a, g)
    for m, a in ((62, 9), (63, 12), (69, 16), (74, 18)):
        add(y, pan(choir(MIDI(m), L - a - 1, 4, 0), R.uniform(-0.7, 0.7)), a, 0.3)
    for k in range(9):
        add(y, pan(drum(2.4, 38, 0.7, 0.4), 0), 2 + k * 2.4, 0.35 + k * 0.06)
    save("musik_erwachen", level(hall(y, 4.6, 0.4), 1.5), 0.75)
