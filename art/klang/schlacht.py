"""Musik im Kampf"""

import numpy as np

from .instrumente import MIDI, choir, drum, horn, level, pan, stick, strings
from .werkzeug import R, addw, hall, n, save


def takte(phase, b, bars, dr, st, root, low, mid, tick, cells):
    """Trommeln und treibende Streicher, Takt für Takt"""
    for i in range(bars):
        a = i * 4 * b
        sec = i // 8
        r = root[(i // 2) % 4]
        pat = (0, 1.5, 2, 3.5) if phase == 1 else (0, 0.75, 1.5, 2, 2.75, 3.5)
        for k in pat:
            addw(dr, pan(low[R.integers(3)], 0), a + k * b, 1.0 if k == 0 else 0.72)
        for k in (1, 2.5, 3) if phase == 1 else (0.5, 1, 1.25, 2.5, 3, 3.25, 3.75):
            addw(dr, pan(mid[R.integers(4)], (-0.4, 0.4)[int(k * 4) % 2]), a + k * b, 0.5 * R.uniform(0.7, 1))
        for k in range(8 if phase == 1 else 16):
            addw(
                dr,
                pan(tick[R.integers(4)], 0.5),
                a + k * 4 * b / (8 if phase == 1 else 16),
                0.10 * (1.5 if k % 4 == 0 else 0.8),
            )
        if i % 8 == 7:
            for k in range(8):
                addw(dr, pan(mid[k % 4], -0.6 + k * 0.17), a + (2 + k * 0.25) * b, 0.3 + 0.09 * k)
        ost = (0, 0, 12, 0, 7, 0, 8, 7) if phase == 1 else (0, 12, 0, 13, 0, 12, 7, 8)
        div = 8 if phase == 1 else 16
        if sec > 0 or phase == 2 or i >= 4:
            for k in range(div):
                m = r + ost[k % 8]
                addw(st, pan(cells[m], -0.35), a + k * 4 * b / div, 0.55 * (1.25 if k % 4 == 0 else 0.8))
                addw(st, pan(cells[min(m + 12, 69)], 0.35), a + k * 4 * b / div, 0.30 * (1.2 if k % 4 == 0 else 0.8))
        if i % 2 == 0:
            for j, m in enumerate((r, r + 7, r + 12)):
                addw(
                    st, pan(strings(MIDI(m - (12 if j == 0 else 0)), 8 * b, 0.3, 0.5, 0.7), (0, -0.3, 0.3)[j]), a, 0.28
                )


def thema(phase, b, bars, br, root):
    """Hornthema und darüber der Chor"""
    th = (
        [
            (0, 62, 2),
            (2, 65, 1),
            (3, 64, 1),
            (4, 62, 3),
            (7, 57, 1),
            (8, 58, 2),
            (10, 62, 1),
            (11, 65, 1),
            (12, 64, 2),
            (14, 60, 2),
        ]
        if phase == 1
        else [
            (0, 62, 1.5),
            (1.5, 63, 0.5),
            (2, 65, 2),
            (4, 63, 2),
            (6, 62, 1),
            (7, 58, 1),
            (8, 57, 3),
            (11, 58, 1),
            (12, 57, 1),
            (13, 55, 1),
            (14, 49, 2),
        ]
    )
    for s0 in (8, 16, 24) if phase == 1 else (0, 8, 16, 24):
        for w in (0, 16):
            for q, m, d in th:
                for o, g in ((-12, 0.42), (0, 0.20 if s0 >= 16 or phase == 2 else 0)):
                    if g:
                        addw(br, pan(horn(MIDI(m + o), d * b + 0.5, 0.09), -0.15), (s0 * 4 + w + q) * b, g)
    for i in range(0, bars, 2):
        if phase == 2 or i >= 16:
            r = root[(i // 2) % 4]
            for j, m in enumerate((r + 24, r + 27 if phase == 2 else r + 31, r + 36)):
                addw(br, pan(choir(MIDI(m), 8 * b, 0.25, 0), (-0.6, 0, 0.6)[j]), i * 4 * b, 0.20)


def kampf(name, phase):
    """Kampf: Trommeln, treibende Streicher, Hörner. Phase 2 schneller Puls, Chor, mehr Reibung"""
    bpm = 112 if phase == 1 else 126
    b = 60 / bpm
    bars = 32
    L = bars * 4 * b
    dr = np.zeros((n(L), 2))
    st = np.zeros((n(L), 2))
    br = np.zeros((n(L), 2))
    root = [38, 38, 34, 36] if phase == 1 else [38, 39, 34, 33]
    low = [drum(1.4, 46, 0.34, 0.5) for _ in range(3)]
    mid = [drum(0.7, 82, 0.13, 0.7) for _ in range(4)]
    tick = [stick() for _ in range(4)]
    cells = {k: strings(MIDI(k), 0.13, 0.012, 0.09, 1.5) for k in range(26, 70)}
    takte(phase, b, bars, dr, st, root, low, mid, tick, cells)
    thema(phase, b, bars, br, root)
    y = (
        hall(dr, 2.4, 0.20, 4200, wrap=True) * 0.95
        + hall(st, 2.2, 0.20, 5200, wrap=True) * 0.62
        + hall(br, 3.2, 0.34, 5200, wrap=True) * 0.85
    )
    save(name, level(y, 2.0), 0.8, False)


def musik_kampf1():
    kampf("musik_kampf1", 1)


def musik_kampf2():
    kampf("musik_kampf2", 2)
