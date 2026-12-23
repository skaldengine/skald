"""Pixelkacheln: Fels mit Bewuchs für `auto = "blob"`, dazu Innenes, Rückwand, Schrägen, Bretter."""

import numpy as np

from core import cells, fbm, grid, image, noise, normals, pick, ramp, smooth

S = 16


def wobble(t, seed, amount=1.6):
    """Unruhige Kante, die sich nach einer Kachel wiederholt"""
    a = noise(t / 4, np.zeros_like(t) + seed * 3.1, S // 4, seed) - 0.5
    b = noise(t / 2, np.zeros_like(t) + seed * 1.7, S // 2, seed + 3) - 0.5
    return (a * 1.3 + b * 0.7) * amount


def depth(x, y, w, h, seed):
    """Tiefe unter der Oberfläche eines w × h großen Blocks, und wohin die Oberfläche zeigt"""
    left, right = x - 0.6 - wobble(y % S, seed + 1), w - 0.6 - wobble(y % S, seed + 2) - x
    top, low = y - 0.4 - wobble(x % S, seed + 3, 1.2), h - 0.6 - wobble(x % S, seed + 4) - y
    dx, dy = np.minimum(left, right), np.minimum(top, low)
    # Runde Ecken
    r = 4.0
    d = np.where((dx < r) & (dy < r), r - np.hypot(r - dx, r - dy), np.minimum(dx, dy))
    return d, top - np.minimum(np.minimum(left, right), low) < 0, top


def stone(x, y, d, colors, seed, dark):
    """Farbe und Höhe des Gesteins: Brocken am Rand, nach innen ruhig und dunkel"""
    near, gap, ident = cells(x / 5.33, y / 5.33, 3, seed)
    h = smooth(0.0, 0.42, gap) * 2.2 - near * 0.8 + fbm(x / 4, y / 4, 2, 4, seed + 1) * 0.8
    fade = smooth(9.5, 4.5, d)
    light = 0.33 + ident * 0.2 + (0.35 - near) * 0.35 + (fbm(x / 2, y / 2, 2, 8, seed + 2) - 0.5) * 0.25
    light -= (gap < 0.13) * 0.26
    # Obere Kante jedes Brockens heller
    light += smooth(0.35, 0.0, ((y / 5.33) % 1)) * 0.10
    light = light * fade + dark * (1 - fade)
    light += smooth(2.2, 0.8, d) * 0.12
    light = np.where(d < 1.1, light * 0.55, light)
    return pick(colors, light), h * fade + np.clip(d, 0, 5) * 0.55


def moss(color, height, x, d, top, upward, colors, seed):
    """Bewuchs auf allem, was nach oben zeigt, mit Zotteln nach unten"""
    long = 2.2 + 2.6 * noise((x % S) / 2, np.zeros_like(x) + 9.5, S // 2, seed + 8)
    long += (noise((x % S) / 1.0, np.zeros_like(x) + 3.5, S, seed + 9) > 0.62) * 2.0
    on = upward & (top < long) & (d > -0.5)
    tone = 0.95 - top / 6.5 + (noise(x % S, top, S, seed + 10) - 0.5) * 0.35
    return np.where(on[..., None], pick(colors, tone), color), np.where(on, height + 1.2 - top * 0.1, height), on


def block(rock, green, seed=0, dark=0.12, bare=False):
    """Bogen 2 × 3 Kacheln für auto = "blob": Farbe und Normale"""
    w, h = S * 2, S * 3
    x, y = grid(w, h)
    col = np.zeros((h, w, 3))
    hei, a = np.zeros((h, w)), np.zeros((h, w))
    # Oben links: allein
    parts = [(0, 0, S, S, "alone"), (S, 0, S, S, "inner"), (0, S, 2 * S, 2 * S, "block")]
    for px, py, pw, ph, kind in parts:
        gx, gy = grid(pw, ph)
        if kind == "inner":
            # In jeder Ecke fehlt der Nachbar: Tiefe ab dem Eckpunkt
            ex, ey = np.minimum(gx, S - gx), np.minimum(gy, S - gy)
            d = np.hypot(ex, ey) - 1.6 + (noise(gx, gy, S, seed) - 0.5)
            up = gy < S / 2
            top = np.where(up, d, 99.0)
        else:
            d, up, top = depth(gx, gy, pw, ph, seed)
        c, e = stone(gx, gy, d, rock, seed, dark)
        if not bare:
            c, e, _ = moss(c, e, gx, d, top + (2.0 if kind == "inner" else 0), up, green, seed)
        s = np.s_[py : py + ph, px : px + pw]
        col[s], hei[s], a[s] = c, e, d > 0
    n = np.zeros((h, w, 3))
    for px, py, pw, ph, _ in parts:
        s = np.s_[py : py + ph, px : px + pw]
        n[s] = normals(hei[s], 0.9)
    return image(col, a), image(n, np.ones_like(a))


def inside(rock, size=4, seed=0, dark=0.12):
    """Zusammenhängendes Inneres, size × size Kacheln"""
    n = size * S
    x, y = grid(n, n)
    near, gap, ident = cells(x / 8, y / 8, n // 8, seed + 20)
    light = dark + (ident > 0.72) * 0.10 * (gap > 0.16) + (gap < 0.10) * (ident > 0.4) * -0.10
    light += (fbm(x / 8, y / 8, 3, n // 8, seed + 21) - 0.5) * 0.16
    return image(pick(rock, light), 1.0), image(normals(gap * 2, 0.6), 1.0)


def wall(colors, size=4, seed=0):
    """Rückwand aus groben Quadern, size × size Kacheln"""
    n = size * S
    x, y = grid(n, n)
    row = np.floor(y / 8)
    shift = (row % 2) * 8
    bx, by = (x + shift) % n, y
    fx, fy = bx % 16, by % 8
    ident = noise(np.floor(bx / 16) * 3.7 + 0.5, row * 2.3 + 0.5, 0, seed + 1)
    edge = np.minimum(np.minimum(fx, 16 - fx), np.minimum(fy, 8 - fy))
    light = 0.38 + ident * 0.28 + (fbm(x / 4, y / 4, 3, n // 4, seed + 2) - 0.5) * 0.35
    light = np.where(edge < 1, 0.1, light)
    light += (fy < 2) * (edge >= 1) * 0.10
    h = np.minimum(edge, 2.0) * 1.0 + fbm(x / 3, y / 3, 2, 0, seed + 3)
    return image(pick(colors, light), 1.0), image(normals(h, 0.8), 1.0)


def broken(colors, seed=0):
    """Rand der Rückwand für auto = "blob": Am Ende fehlen halbe Quader, darunter liegt die Bruchkante"""
    whole, normal = wall(colors, 4, seed)
    w, h = S * 2, S * 3
    out, nor = whole[:h, :w].copy(), normal[:h, :w].copy()
    rng = np.random.default_rng(seed)
    parts = [(0, 0, S, S, "alone"), (S, 0, S, S, "inner"), (0, S, 2 * S, 2 * S, "block")]
    for px, py, pw, ph, kind in parts:
        gx, gy = grid(pw, ph)
        if kind == "inner":
            d = np.maximum(np.minimum(gx, S - gx), np.minimum(gy, S - gy))
            gone = d < 3
        else:
            # Je halbem Quader: fehlt er am Rand?
            miss = rng.random((ph // 8, pw // 8)) < 0.5
            miss[1:-1, 1:-1] = False
            gone = np.kron(miss, np.ones((8, 8), bool))
            deep = np.minimum(np.minimum(gx, pw - gx), np.minimum(gy, ph - gy))
            gone |= deep < noise(gx / 2, gy / 2, 0, seed + 4) * 2.4
        gap = np.pad(gone, 1, mode="edge")
        near = gap[:-2, 1:-1] | gap[2:, 1:-1] | gap[1:-1, :-2] | gap[1:-1, 2:]
        s = np.s_[py : py + ph, px : px + pw]
        lit = gap[:-2, 1:-1] & ~gone
        out[s][..., :3] = np.where(near[..., None], pick(colors, np.zeros_like(gx) + 0.05), out[s][..., :3])
        out[s][..., :3] = np.where(lit[..., None], pick(colors, np.zeros_like(gx) + 0.95), out[s][..., :3])
        out[s][..., 3] = ~gone
    return out, nor


def ramps(rock, green, seed=0, dark=0.12):
    """Schräge hinauf nach rechts und hinunter, zwei Kacheln nebeneinander"""
    out, nor = np.zeros((S, 2 * S, 4)), np.zeros((S, 2 * S, 4))
    for i in range(2):
        x, y = grid(S, S)
        line = S - x if i == 0 else x
        top = y - line + 0.6
        d = top * 0.75
        c, e = stone(x, y, np.maximum(d, 0), rock, seed, dark)
        c, e, _ = moss(c, e, x, d, np.maximum(top, 0), np.ones_like(x, bool), green, seed)
        s = np.s_[:, i * S : (i + 1) * S]
        out[s] = image(c, top > -0.2)
        nor[s] = image(normals(e, 0.9), 1.0)
    return out, nor


def planks(colors, seed=0):
    """Durchlässiger Boden: links, Mitte, rechts"""
    x, y = grid(3 * S, S)
    grain = fbm(x / 5, y * 1.1, 3, 0, seed)
    light = 0.62 - y * 0.055 + (grain - 0.5) * 0.7
    light = np.where((x % 8 < 1), 0.12, light)
    light = np.where(y < 1, light + 0.22, light)
    a = (y < 5) & (x > 1 + (y > 3)) & (x < 3 * S - 1 - (y > 3))
    light = np.where(y > 4, 0.1, light)
    # Stützen an den Enden
    foot = (np.abs(x - 4.5) < 1.2) | (np.abs(x - (3 * S - 4.5)) < 1.2)
    a = a | (foot & (y < 9))
    light = np.where(foot & (y >= 5), 0.22, light)
    h = 2 - np.abs(x % 8 - 4) * 0.35 + grain
    return image(pick(colors, light), a), image(normals(h, 0.8), 1.0)


def tufts(colors, seed=0, count=4):
    """Grasbüschel zum Aufsetzen, count Kacheln nebeneinander"""
    out = np.zeros((S, count * S, 4))
    rng = np.random.default_rng(seed)
    for i in range(count):
        for _ in range(rng.integers(4, 8)):
            px, tall = rng.integers(2, S - 2), rng.integers(3, 8)
            lean = rng.uniform(-0.35, 0.35)
            for k in range(tall):
                gx = int(round(px + lean * k * (0.5 + k / tall)))
                if 0 <= gx < S:
                    out[S - 1 - k, i * S + gx] = [*pick(colors, 0.25 + 0.7 * k / tall + rng.uniform(-0.1, 0.1)), 1]
    return out


ROCK = ramp("120e1f 1b1730 282446 3a3560 514c7c 6e6a99 9490b8")
MOSS = ramp("0d2b33 114a48 1c6e5b 35956a 6cc07a b6e58d")
WALL = ramp("121226 1e1f3e 2b2e56 3a4070 4e5789")
WOOD = ramp("1e1220 3a2030 5b3338 7f4c43 a86f52 cf9a6b")
