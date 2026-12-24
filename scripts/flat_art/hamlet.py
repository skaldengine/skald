"""Häuser und Dinge eines Dorfes von schräg oben. Was leuchten kann, hat zwei Bilder: dunkel und an."""

import numpy as np

from core import cells, noise, ramp
from folk import DARK
from grove import AMBER, GREEN, STONE, Paper, merge, oval

ROOFS = {
    "red": ramp("2c1024 5a1c30 8c3038 bc5440 e48c58"),
    "blue": ramp("141834 242e58 384c80 5a78a4 90b0c8"),
    "straw": ramp("3a2420 6c4428 a07034 cc9c4c f0cc7c"),
}
WALL = ramp("4c3c4c 84686c b89c8c dcc8ac f4e8cc")
BEAM = ramp("1e1424 3c2430 603c38 8c5c44")
PANE = ramp("141c38 24345c 3c5480 7090b0")
IRON = ramp("16162a 30304a 545a78 8c98ac d0dce0")
PLANK = ramp("2c1c2c 543440 865440 b47e50 dcb078")


def window(p, x, y, cx, cy, lit, w=4.5, h=5.0):
    p.put((np.abs(x - cx) < w + 1.5) & (np.abs(y - cy) < h + 1.5), BEAM, 0.55 - (y - cy) * 0.02, 5)
    on = (np.abs(x - cx) < w) & (np.abs(y - cy) < h)
    p.put(on, AMBER if lit else PANE, (0.9 if lit else 0.55) - np.hypot(x - cx, (y - cy) * 0.8) * 0.05, 3)
    p.put(on & ((np.abs(x - cx) < 0.6) | (np.abs(y - cy + 1) < 0.6)), BEAM, 0.4, 4)
    if lit:
        p.glow(on & (np.abs(x - cx) > 0.6) & (np.abs(y - cy + 1) > 0.6), "ffb050", 0.85)


def house(roof="red", lit=False, wide=88, seed=0, shop=False):
    """Fachwerk unter Schindeln. Unten stehen Wand und Tür, das Dach verdeckt, wer dahinter geht"""
    w, h = 112, 112
    p = Paper(w, h)
    x, y, mx, low = p.x, p.y, w / 2, h - 4
    half, eave = wide / 2, low - 27
    wall = (np.abs(x - mx) < half - 6) & (y > eave - 4) & (y < low)
    v = 0.74 - (y - eave < 5) * 0.34 - (x - mx) * 0.003 + (noise(x / 5, y / 5, 0, seed) - 0.5) * 0.22
    p.put(wall, WALL, v, 3)
    p.put(
        wall & (y > low - 5),
        STONE,
        0.5 + (noise(np.floor(x / 5), y * 0 + 1, 0, seed) - 0.5) * 0.4 - (x % 5 < 1) * 0.3,
        4,
    )
    for bx in (-half + 8, -half * 0.36, half * 0.36, half - 8):
        p.put(wall & (np.abs(x - mx - bx) < 1.7), BEAM, 0.62 - (x - mx - bx) * 0.14, 5)
    p.put(wall & (np.abs(y - low + 12) < 1.3) & (np.abs(x - mx) > half * 0.36), BEAM, 0.55, 5)
    for s in (-1, 1):
        a = s * (x - mx) - half * 0.36
        p.put(wall & (np.abs(a * 0.55 - (low - 5 - y)) < 1.2) & (a > 0) & (y > low - 11), BEAM, 0.5, 5)
    # Tür
    door = (np.abs(x - mx) < 7) & (y > low - 19) & (y < low)
    p.put(door | ((np.abs(x - mx) < 8.6) & (y > low - 21) & (y < low)), BEAM, 0.4, 5)
    p.put(door, PLANK, 0.52 - (np.floor(x - mx + 20) % 4 < 1) * 0.25 - (x - mx) * 0.012, 4)
    p.put(oval(x, y, mx + 4.4, low - 9, 1.1, 1.1) < 1, AMBER, 0.8, 6)
    p.put(oval(x, y, mx, low + 0.5, 9, 2.4) < 1, STONE, 0.66, 3)
    for s in (-1, 1):
        window(p, x, y, mx + s * half * 0.63, low - 18.5, lit)
    # Dach: unten breiter, Schindel für Schindel
    ridge = eave - 48
    t = (y - ridge) / (eave - ridge)
    span = half - 5 + t * 7
    sag = np.sin((x - mx) / half * 1.5) ** 2 * 1.6
    on = (np.abs(x - mx) < span) & (y > ridge + sag) & (y < eave + 2 + (x % 7 < 1) * -1)
    row = np.floor((y - ridge) / 5.5)
    bit = np.floor((x + (row % 2) * 3.5) / 7)
    fy = (y - ridge) % 5.5
    ident = noise(bit * 3.1 + 40, row * 2.3 + 0.5, 0, seed + 3)
    v = 0.46 + ident * 0.22 + (0.5 - t) * 0.12 - (x - mx) / half * 0.12
    v += (fy < 1.2) * 0.14 - (fy > 4.4) * 0.26 - (((x + (row % 2) * 3.5) % 7) < 1) * 0.14
    p.put(on, ROOFS[roof], v, 16 - t * 8 - fy * 0.25)
    p.put(on & (y < ridge + sag + 4), ROOFS[roof], 0.92 - (y - ridge - sag) * 0.12, 18)
    p.put((np.abs(x - mx) > span - 2.2) & on, ROOFS[roof], 0.16, 9)
    moss = on & (noise(x / 5, y / 3, 0, seed + 8) > 0.80) & (t > 0.55)
    p.put(moss, GREEN, 0.62 - (fy > 4.4) * 0.3 - (x - mx) / half * 0.1, 14)
    # Gaube mit Fenster
    gx, gy = mx, ridge + 27
    p.put((np.abs(x - gx) < 9.5) & (y > gy - 4) & (y < gy + 13), WALL, 0.60 - (x - gx) * 0.015, 14)
    window(p, x, y, gx, gy + 5.5, lit, 3.6, 4)
    top = gy - 12 + np.abs(x - gx) * 0.72
    p.put(
        (np.abs(x - gx) < 14) & (y > top) & (y < top + 6.5), ROOFS[roof], 0.80 - (y - top) * 0.07 - (x > gx) * 0.2, 19
    )
    # Schornstein
    cx = mx + half * 0.56
    on = (np.abs(x - cx) < 5) & (y > ridge - 9) & (y < ridge + 13)
    p.put(on, STONE, 0.56 - (x - cx) * 0.05 - ((y - ridge) % 5 < 1) * 0.2, 20)
    p.put((np.abs(x - cx) < 6.4) & (np.abs(y - ridge + 9) < 1.8), STONE, 0.8 - (x - cx) * 0.03, 22)
    if shop:
        # Vordach und Schild mit Hammer
        p.put((np.abs(x - mx + half * 0.63) < 0.8) & (y > eave + 1) & (y < eave + 5), IRON, 0.5, 22)
        c = oval(x, y, mx - half * 0.63, eave + 9, 6, 5)
        p.put(c < 1, PLANK, 0.8 - c * 0.3, 22)
        p.put((np.abs(x - mx + half * 0.63) < 3.2) & (np.abs(y - eave - 7.6) < 1.4), IRON, 0.7, 23)
        p.put((np.abs(x - mx + half * 0.63) < 0.8) & (y > eave + 7) & (y < eave + 12.5), IRON, 0.3, 23)
    return p.done(0.5, DARK)


def beacon(lit=False):
    """Die große Lampe des Dorfs: Sockel, Eisenarm, Glashaus mit Dach"""
    p = Paper(48, 88)
    x, y, mx, low = p.x, p.y, 24, 83
    for r, top, v in ((15, 0, 0.42), (12, 4, 0.56), (8.5, 8, 0.66)):
        p.put(
            (oval(x, y, mx, low - top - 3, r, r * 0.4) < 1)
            | ((np.abs(x - mx) < r) & (np.abs(y - low + top + 1.5) < 1.6)),
            STONE,
            v - (x - mx) * 0.012 - (y > low - top - 1) * 0.14,
            2 + top * 0.5,
        )
    for i in range(12):
        ya = low - 14 - i * 2.7
        p.put((np.abs(x - mx) < 2.6 + (i % 4 == 0) * 1.4) & (np.abs(y - ya) < 1.5), IRON, 0.62 - (x - mx) * 0.12, 6)
    base = low - 47
    p.put((np.abs(x - mx) < 9.5) & (np.abs(y - base) < 1.9), IRON, 0.62 - (x - mx) * 0.03, 8)
    glass = (np.abs(x - mx) < 7.6 + (base - y) * 0.10) & (y > base - 19) & (y < base - 1)
    d = np.hypot(x - mx, (y - base + 8) * 0.8)
    p.put(glass, AMBER if lit else PANE, (1.02 - d * 0.045) if lit else 0.42 - (x - mx) * 0.03, 6)
    if lit:
        p.glow(glass, "ffa848", 0.95)
        p.glow(glass & (d < 5), "fff0c0", 1.0)
    else:
        p.put(glass & (np.abs(x - mx + 3.5 + (y - base) * 0.2) < 0.9), PANE, 0.95, 6)
    bars = glass & ((np.abs(np.abs(x - mx) - 7.3 - (base - y) * 0.10) < 1) | (np.abs(np.abs(x - mx) - 2.7) < 0.6))
    p.put(bars, IRON, 0.42, 8)
    roof = base - 18
    p.put(
        (np.abs(x - mx) < 12.5 - (roof - y) * 1.05) & (y > roof - 11) & (y < roof + 1.4),
        IRON,
        0.68 - (x - mx) * 0.035,
        10,
    )
    p.put(oval(x, y, mx, roof - 11.5, 2.3, 2.6) < 1, AMBER, 0.75 - (x - mx) * 0.1, 11)
    return p.done(0.6, DARK)


def lamp(lit=False):
    """Laterne am Pfosten"""
    p = Paper(20, 44)
    x, y, mx, low = p.x, p.y, 10, 41
    p.put((np.abs(x - mx) < 1.6) & (y > low - 24) & (y < low), PLANK, 0.52 - (x - mx) * 0.14, 3)
    p.put(oval(x, y, mx, low - 0.5, 3.6, 1.6) < 1, STONE, 0.55, 2)
    box = (np.abs(x - mx) < 4.2) & (y > low - 33) & (y < low - 24)
    p.put(box, IRON, 0.4, 5)
    pane = (np.abs(x - mx) < 3) & (y > low - 32) & (y < low - 25)
    p.put(
        pane, AMBER if lit else PANE, 0.95 - np.hypot(x - mx, y - low + 28) * 0.1 if lit else 0.45 - (x - mx) * 0.08, 4
    )
    if lit:
        p.glow(pane, "ffb050", 0.95)
    top = low - 33
    p.put((np.abs(x - mx) < 6 - (top - y) * 1.2) & (y > top - 4.4) & (y < top + 1), IRON, 0.72 - (x - mx) * 0.05, 6)
    return p.done(0.6, DARK)


def pair(f):
    """Dunkel und an nebeneinander"""
    return merge([f(False), f(True)])


def well():
    p = Paper(40, 48)
    x, y, mx, low = p.x, p.y, 20, 44
    for s in (-1, 1):
        p.put((np.abs(x - mx - s * 14) < 1.7) & (y > low - 34) & (y < low - 8), BEAM, 0.7 - (x - mx - s * 14) * 0.12, 4)
    body = (np.abs(x - mx) < 15.5) & (y > low - 11) & (y < low - 4)
    ring, foot = oval(x, y, mx, low - 11, 15.5, 5), oval(x, y, mx, low - 4.5, 15.5, 4.6)
    row = np.floor((y - low) / 4)
    v = 0.60 - (x - mx) * 0.014 - ((x + row * 3) % 6 < 1) * 0.22 - ((y - low) % 4 < 1) * 0.18
    p.put(body | (foot < 1), STONE, v, 5)
    p.put(ring < 1, STONE, 0.86 - (x - mx) * 0.01, 7)
    p.put(oval(x, y, mx, low - 11, 12, 3.4) < 1, PANE, 0.18, 1)
    p.put((np.abs(y - low + 31) < 1.4) & (np.abs(x - mx) < 14), BEAM, 0.75, 8)
    p.put((np.abs(x - mx) < 0.6) & (y > low - 31) & (y < low - 14), PLANK, 0.8, 8)
    p.put((np.abs(x - mx) < 3 + (low - 15 - y) * -0.1) & (np.abs(y - low + 15) < 2.6), PLANK, 0.6 - (x - mx) * 0.08, 9)
    top = low - 42 + np.abs(x - mx) * 0.5
    p.put(
        (np.abs(x - mx) < 19) & (y > top) & (y < top + 6), ROOFS["straw"], 0.84 - (y - top) * 0.08 - (x > mx) * 0.16, 12
    )
    return p.done(0.6, DARK)


def anvil():
    p = Paper(28, 28)
    x, y, mx, low = p.x, p.y, 14, 25
    c = oval(x, y, mx, low - 3, 8, 3.4)
    p.put((c < 1) | ((np.abs(x - mx) < 8) & (np.abs(y - low + 6) < 3)), PLANK, 0.46 - (x - mx) * 0.02, 3)
    p.put(oval(x, y, mx, low - 9, 8, 3) < 1, PLANK, 0.8 - oval(x, y, mx, low - 9, 8, 3) * 0.2, 4)
    p.put((np.abs(x - mx) < 3) & (y > low - 15) & (y < low - 9), IRON, 0.4, 5)
    p.put((x > mx - 7) & (x < mx + 6) & (y > low - 19) & (y < low - 14), IRON, 0.78 - (y - low + 19) * 0.09, 8)
    p.put(oval(x, y, mx + 7, low - 17.4, 5, 1.8) < 1, IRON, 0.75 - (y - low + 17) * 0.1, 8)
    return p.done(0.7, DARK)


def crate(seed=0):
    p = Paper(20, 24)
    x, y, mx, low = p.x, p.y, 10, 21
    p.put(
        (np.abs(x - mx) < 8) & (y > low - 11) & (y < low),
        PLANK,
        0.52 - ((x - mx + 20) % 4 < 1) * 0.2 - (x - mx) * 0.01,
        4,
    )
    p.put((np.abs(x - mx) < 8) & (y > low - 16) & (y <= low - 11), PLANK, 0.84 - ((y - low) % 2.5 < 0.8) * 0.12, 6)
    edge = (np.abs(x - mx) > 6) | (y > low - 2) | (np.abs(y - low + 10) < 1)
    p.put((np.abs(x - mx) < 8) & (y > low - 11) & (y < low) & edge, PLANK, 0.36, 5)
    p.put((np.abs((x - mx) * 0.72 - (y - low + 5.5)) < 1) & (np.abs(x - mx) < 6) & (y > low - 10), PLANK, 0.4, 5)
    return p.done(0.6, DARK)


def barrel():
    p = Paper(18, 26)
    x, y, mx, low = p.x, p.y, 9, 23
    half = 6 + np.sin(np.clip((low - y) / 15, 0, 1) * np.pi) * 1.4
    on = (np.abs(x - mx) < half) & (y > low - 15) & (y < low)
    p.put(
        on | (oval(x, y, mx, low - 1, 6, 2) < 1),
        PLANK,
        0.6 - (x - mx) * 0.06 - ((x - mx + 21) % 3 < 0.9) * 0.14,
        6 - np.abs(x - mx) * 0.4,
    )
    for k in (3.5, 11.5):
        p.put(on & (np.abs(y - low + k) < 1), IRON, 0.6 - (x - mx) * 0.06, 7)
    p.put(oval(x, y, mx, low - 15, 6, 2.4) < 1, PLANK, 0.86, 6)
    return p.done(0.6, DARK)


def fence(kind="mid"):
    """Zaun, ein Meter je Bild: zwei Latten zwischen Pfosten"""
    p = Paper(16, 24)
    x, y, low = p.x, p.y, 21
    for k in (6, 11):
        p.put(np.abs(y - low + k) < 1.3, PLANK, 0.62 - (np.abs(y - low + k + 0.8) > 0.9) * 0.2, 3)
    p.put((np.abs(x - 8) < 2.0) & (y > low - 14) & (y < low), PLANK, 0.7 - (x - 8) * 0.12, 5)
    p.put((np.abs(x - 8) < 2.0) & (y > low - 15) & (y < low - 13), PLANK, 0.95, 5)
    c, n, g = p.done(0.6, DARK)
    # Links und rechts geht es weiter: dort kein Rand
    return c, n, g


def sign():
    p = Paper(24, 28)
    x, y, mx, low = p.x, p.y, 12, 25
    p.put((np.abs(x - mx) < 1.4) & (y > low - 12) & (y < low), PLANK, 0.45, 3)
    p.put(
        (np.abs(x - mx) < 9) & (y > low - 20) & (y < low - 9),
        PLANK,
        0.72 - (y - low + 20) * 0.02 - ((y - low) % 5.5 < 0.9) * 0.2,
        5,
    )
    for k, n in ((17, 6), (12.4, 4)):
        p.put((np.abs(x - mx + (6 - n) * 0.6) < n) & (np.abs(y - low + k) < 0.7) & (np.floor(x) % 5 != 2), BEAM, 0.3, 5)
    return p.done(0.6, DARK)


def reeds(seed=0):
    """Schilf mit Kolben für das Ufer"""
    p = Paper(24, 32)
    x, y, rng = p.x, p.y, np.random.default_rng(seed)
    for _ in range(13):
        px, up, lean = rng.uniform(4, 20), rng.uniform(12, 26), rng.uniform(-4, 4)
        for k in range(int(up)):
            t = k / up
            on = (np.floor(x) == int(px + lean * t * t)) & (np.floor(y) == 30 - k)
            p.put(on, GREEN, 0.25 + t * 0.55, k * 0.3)
        if up > 18:
            tip = oval(x, y, int(px + lean * 0.8) + 0.5, 31 - up * 0.9, 1.3, 3)
            p.put(tip < 1, PLANK, 0.5, 7)
    return p.done(0.4, None)


def gate():
    """Tor in den Berg: Rahmen aus Quadern, Wappen, dahinter die Treppe"""
    p = Paper(72, 72)
    x, y, mx, low = p.x, p.y, 36, 69
    near, gap, ident = cells(x / 7, y / 6, 0, 3)
    arch = (np.abs(x - mx) < 28) & (y > low - 46) & (y < low)
    arch |= (oval(x, y, mx, low - 44, 28, 20) < 1) & (y <= low - 44)
    p.put(arch, STONE, 0.50 + ident * 0.22 - (gap < 0.1) * 0.25 - (x - mx) * 0.004, 8)
    inner = (np.abs(x - mx) < 17) & (y > low - 36) & (y < low)
    inner |= (oval(x, y, mx, low - 36, 17, 15) < 1) & (y <= low - 36)
    rim = (np.abs(x - mx) < 20) & (y > low - 37) & (y < low) | (oval(x, y, mx, low - 36, 20, 18) < 1) & (y <= low - 36)
    p.put(rim, STONE, 0.86 - (x - mx) * 0.008, 11)
    p.put(inner, PANE, 0.10, 1)
    step = np.floor((low - y) / 5)
    p.put(inner & (y > low - 26), STONE, 0.52 - step * 0.09 + ((low - y) % 5 > 3.6) * 0.12, 2 - step * 0.2)
    c = oval(x, y, mx, low - 55, 7, 6.4)
    p.put(c < 1, AMBER, 0.72 - c * 0.3, 14)
    p.put((np.abs(x - mx) < 3.6) & (np.abs(y - low + 54) < 2.4) & ((x - mx + 20) % 3.6 < 2.6), STONE, 0.1, 13)
    return p.done(0.6, DARK)
