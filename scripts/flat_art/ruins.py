"""Versunkene Stadt im Pixelstil: Türme, Brücken und Stufen als Umrisse, in manchen Fenstern brennt noch Licht."""

import numpy as np

from core import blend, fbm, grid, image, normals, rgb


def city(w, h, colors, seed, base=0.62, light=0.5, lamps=0.3, scale=1.0):
    """Wiederholt sich nach `w` Punkten. base: Höhe der Dächer, von oben gemessen"""
    rng = np.random.default_rng(seed)
    x, y = grid(w, h)
    on, v = np.zeros((h, w), bool), np.zeros((h, w))
    glow = np.zeros((h, w))
    grain = (fbm(x / w * 60, y / 8, 4, 60, seed) - 0.5) * 0.3

    def put(mask, tone):
        nonlocal v, on
        v = np.where(mask, tone + grain, v)
        on = on | mask

    def tower(mid, half, top, kind):
        k = (x - mid + w / 2) % w - w / 2  # Abstand zur Mitte, auch über den Rand hinweg
        side = np.where(k < -half * 0.35, 0.16, np.where(k > half * 0.45, -0.16, 0.0))
        put((np.abs(k) <= half) & (y > top), light + side)
        put((np.abs(k) <= half + 1) & (y > top) & (y < top + 3), light + 0.28 + side)
        for band in range(int(top) + 14, h, 26):
            put((np.abs(k) <= half) & (y > band) & (y < band + 1.5), light + 0.14 + side)
        if kind == 0:  # spitzes Dach
            tall = half * 2.6
            put((np.abs(k) <= (half + 2) * (1 - (top - y) / tall)) & (y <= top) & (y > top - tall), light - 0.12 + side)
        elif kind == 1:  # Zinnen
            put((np.abs(k) <= half) & (y <= top) & (y > top - 3) & ((k + 40) % 5 < 3), light + side)
        else:  # abgebrochen
            jag = np.floor(np.abs(np.sin(k * 1.9 + mid)) * half * 0.8)
            put((np.abs(k) <= half) & (y <= top) & (y > top - jag), light + side)
        for wy in range(int(top) + 7, h - 4, 9):
            for wx in range(-int(half) + 3, int(half) - 2, 5):
                if rng.random() < 0.55:
                    win = (np.abs(k - wx) < 1) & (y > wy) & (y < wy + 3)
                    lit = rng.random() < lamps
                    v[win & on] = 0.02
                    glow[win] = rng.uniform(0.5, 1.0) if lit else 0

    at = 0.0
    while at < w - 8 * scale:
        half = rng.uniform(5, 13) * scale
        top = h * base + rng.normal(0, 0.13) * h
        tower(at + half, half, np.clip(top, h * 0.2, h * 0.9), int(rng.integers(0, 3)))
        at += half * 2 + rng.uniform(-3, 9) * scale
    # Bogenbrücke davor
    deck = h * (base + 0.16)
    span = w / max(1, round(w / (56 * scale)))
    arch = np.hypot((x % span) - span / 2, (y - deck - span * 0.42) * 1.1) < span * 0.37
    bridge = (y > deck) & ~(arch | ((y > deck + span * 0.42) & (np.abs((x % span) - span / 2) < span * 0.37)))
    put(bridge, light - 0.2)
    put((y > deck) & (y < deck + 2), light + 0.12)
    glow = np.where(bridge, 0, glow)
    color = blend(colors, np.clip(v, 0, 0.99))
    color = np.where((glow > 0)[..., None], rgb("ffb45e"), color)
    shine = image(np.zeros((h, w, 3)) + rgb("ffb45e") * glow[..., None], glow > 0)
    return image(color, on), None, shine


def gate(colors, seed=0, w=48, h=60):
    """Steinernes Tor aus Keilsteinen, dahinter ist es leer"""
    x, y = grid(w, h)
    m, spring = w / 2, 24.0
    k = np.where(y < spring, np.hypot(x - m, y - spring), np.abs(x - m))
    inner, outer = 14.0, 21.5
    on = (k > inner) & (k < outer) & (y < h)
    # Fugen: im Bogen nach Winkel, an den Pfeilern nach Höhe
    ang = np.arctan2(spring - y, x - m)
    along = np.where(y < spring, ang / np.pi * 9, (y - spring) / 7.2)
    joint = np.minimum(along % 1, 1 - along % 1) * 7
    edge = np.minimum(np.minimum(k - inner, outer - k), joint)
    ident = np.floor(along) * 7.3 + (x > m) * 3.1
    light = 0.45 + (np.sin(ident * 5.7) * 0.5) * 0.16 + (fbm(x / 3, y / 3, 3, 0, seed) - 0.5) * 0.4
    light = np.where(edge < 0.8, 0.12, light) + (y < spring) * 0.08
    foot = (np.abs(np.abs(x - m) - 17.8) < 5.6) & (y > h - 6)
    light, on = np.where(foot, 0.5 - (y > h - 1.5) * 0.3, light), on | foot
    height = np.minimum(edge, 2.5) + fbm(x / 3, y / 3, 2, 0, seed + 3)
    return image(blend(colors, light), on), image(normals(height, 0.9), 1.0), None


def pane(w=28, h=50):
    """Fläche in der Öffnung von `gate`, die ein eigener Shader füllt"""
    x, y = grid(w, h)
    on = np.where(y < 14, np.hypot(x - w / 2, y - 14) < 14, True)
    return image(np.ones((h, w, 3)), on), None, None
