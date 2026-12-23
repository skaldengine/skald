"""Pixelkacheln von oben für `auto = "blob"`: Wiese, Weg, Wasser, Mauer aus alten Steinen."""

import numpy as np

from core import cells, fbm, grid, image, noise, normals, pick, ramp, smooth

S = 16
GRASS = ramp("1a4240 235746 2f6b49 3d7b4a 548f4c 86b052 c2d46c")
DIRT = ramp("46303f 6a4548 916350 b98a5e d9b57c")
WATER = ramp("16305c 1f4f82 2f7da5 5fb6c4 c6f0e2")
STONE = ramp("23233f 3a4162 59688a 8798ab bccac6 e6ead6")


def turf(size=4, seed=0):
    """Zusammenhängende Wiese, size × size Kacheln"""
    n = size * S
    x, y = grid(n, n)
    v = 0.47 + (fbm(x / 16, y / 16, 3, n // 16, seed) - 0.5) * 0.45
    h = np.zeros((n, n))
    rng = np.random.default_rng(seed + 1)
    # Halme: kurze helle Striche mit dunklem Fuß, in Nestern
    for _ in range(n * n // 26):
        px, py = rng.integers(0, n, 2)
        if fbm(np.array([[px / 12]]), np.array([[py / 12]]), 2, 0, seed + 3)[0, 0] < rng.uniform(0.3, 0.65):
            continue
        for k in range(rng.integers(2, 4)):
            v[(py - k) % n, px] += 0.10 + 0.05 * k
            h[(py - k) % n, px] += 0.8 + k * 0.5
        v[(py + 1) % n, px] -= 0.12
    for _ in range(size * 2):
        px, py = rng.integers(0, n, 2)
        for dx, dy in ((0, 0), (1, 1), (-1, 1)):
            v[(py + dy) % n, (px + dx) % n] = 0.95 if dy == 0 else 0.75
    return image(pick(GRASS, np.clip(v, 0, 0.999)), 1.0), image(normals(h, 0.35), 1.0)


def wobble(t, seed, amount):
    a = noise(t / 4, np.zeros_like(t) + seed * 3.1, S // 4, seed) - 0.5
    b = noise(t / 2, np.zeros_like(t) + seed * 1.7, S // 2, seed + 3) - 0.5
    return (a * 1.4 + b) * amount


def inward(x, y, w, h, seed, amount=2.4, round_=5.0, gap=1.4):
    """Tiefe unter dem Rand eines w × h großen Blocks"""
    left, right = x - gap - wobble(y % S, seed + 1, amount), w - gap - wobble(y % S, seed + 2, amount) - x
    top, low = y - gap - wobble(x % S, seed + 3, amount), h - gap - wobble(x % S, seed + 4, amount) - y
    dx, dy = np.minimum(left, right), np.minimum(top, low)
    d = np.where((dx < round_) & (dy < round_), round_ - np.hypot(round_ - dx, round_ - dy), np.minimum(dx, dy))
    return d, top


def blob(paint, seed=0, **o):
    """Bogen 2 × 3 Kacheln. `paint(x, y, d, top)` gibt Farbe, Höhe und Deckkraft"""
    w, h = 2 * S, 3 * S
    col, nor = np.zeros((h, w, 4)), np.zeros((h, w, 4))
    for px, py, pw, ph, inner in [(0, 0, S, S, False), (S, 0, S, S, True), (0, S, 2 * S, 2 * S, False)]:
        gx, gy = grid(pw, ph)
        if inner:
            ex, ey = np.minimum(gx, S - gx), np.minimum(gy, S - gy)
            d = np.hypot(ex, ey) - o.get("gap", 1.4) - 1.2 + (noise(gx / 1.5, gy / 1.5, 0, seed) - 0.5) * 1.6
            top = np.where(gy < S / 2, d, 99.0)
        else:
            d, top = inward(gx, gy, pw, ph, seed, **o)
        c, e, a = paint(gx, gy, d, top)
        s = np.s_[py : py + ph, px : px + pw]
        col[s], nor[s] = image(c, a), image(normals(e, 0.8), 1.0)
    return col, nor


def path(seed=5):
    """Trampelpfad mit Steinchen, das Gras fällt über seinen Rand"""

    def paint(x, y, d, top):
        near, gap, ident = cells(x / 4, y / 4, 4, seed)
        # Nur am Rand Steinchen: Innen sähe man, dass sich der Bogen wiederholt
        pebble = (ident > 0.72) & (near < 0.34) & (d < 6)
        rough = 0.5 - 0.38 * smooth(3, 7, d)
        v = 0.60 + (fbm(x / 8, y / 8, 3, 2, seed) - 0.5) * rough + pebble * (0.32 - near * 0.8)
        # Schatten der Graskante oben, Licht unten
        v = np.where(top < 3.0, v - 0.22, v)
        v = np.where(d < 1.0, v - 0.30, v)
        return pick(DIRT, np.clip(v, 0, 0.999)), pebble * (1.5 - near * 3), d > 0

    return blob(paint, seed)


def dirt(size=4, seed=5):
    n = size * S
    x, y = grid(n, n)
    near, gap, ident = cells(x / 4, y / 4, n // 4, seed + 1)
    pebble = (ident > 0.90) & (near < 0.34)
    v = 0.60 + (fbm(x / 8, y / 8, 3, n // 8, seed) - 0.5) * 0.25 + pebble * (0.32 - near * 0.8)
    return image(pick(DIRT, np.clip(v, 0, 0.999)), 1.0), image(normals(pebble * (1.5 - near * 3), 0.8), 1.0)


def pebbles(seed=8):
    """Vier Kacheln mit wenig darauf, auf den Weg gestreut"""
    out, nor = [], []
    for i in range(4):
        x, y = grid(S, S)
        rng = np.random.default_rng(seed + i)
        c, a, e = np.zeros((S, S, 3)), np.zeros((S, S), bool), np.zeros((S, S))
        for _ in range(2 + i):
            px, py, r = rng.uniform(3, 13), rng.uniform(3, 13), rng.uniform(0.8, 2.1)
            d = np.hypot((x - px) / 1.3, y - py)
            low = (d < r + 0.9) & (y > py)
            c[low & ~a], a = pick(DIRT, np.full((S, S), 0.28))[low & ~a], a | low
            on = d < r
            c[on] = pick(DIRT, np.clip(0.80 - (y - py) * 0.12, 0, 0.99))[on]
            a, e = a | on, np.where(on, r - d, e)
        out.append(image(c, a))
        nor.append(image(normals(e, 0.8), 1.0))
    return np.concatenate(out, 1), np.concatenate(nor, 1)


def _water(x, y, period, t):
    """Helle Netze, die mit t von 0 bis 1 im Kreis wandern"""
    a = t * 2 * np.pi
    w = noise(x / 5.33 + 0.0, y / 4 + 0.0, period, 3) * 0.6 + noise(x / 8, y / 5.33, period, 9) * 0.4
    # Kurze waagrechte Lichter, die ihre Reihe entlangwandern
    row = np.floor(y / 2)
    dash = noise(x / 3 + np.sin(a + row * 1.9) * 0.7, row * 5.3 + 0.5, 0, 5)
    return 0.30 + w * 0.16 + (dash > 0.80) * (y % 2 < 1) * 0.30


def water(t, seed=11):
    """Teich mit Uferkante: Erde, Schatten, Schaum"""

    def paint(x, y, d, top):
        v = _water(x, y, 0, t)
        # Zur Mitte hin wie das offene Wasser, sonst sieht man, wo eine Kachel endet
        v = np.where(d > 6.5, np.where(v > 0.55, v, 0.36), v)
        v = np.where(top < 6.0, v - 0.20, v)
        ring = 5.0 + np.sin(t * 2 * np.pi + x * 0.4) * 0.6
        v = np.where((np.abs(d - ring * 0.62) < 0.6), 0.75, v)
        c = pick(WATER, np.clip(v, 0, 0.999))
        # Das Ufer: oben sieht man seine Wand, sonst nur eine Kante
        bank = np.where(top < 3.4, top > -9, d < 1.2)
        b = pick(DIRT, np.clip(0.55 - top * 0.13 + (noise(x / 2, y / 2, 0, seed) - 0.5) * 0.3, 0, 0.9))
        b = np.where((top < 3.4)[..., None], b, pick(DIRT, np.full(d.shape, 0.7)))
        return np.where(bank[..., None], b, c), np.where(bank, 1.5, (v - 0.4) * 2), d > 0

    return blob(paint, seed, amount=1.8)


def deep(t, size=4):
    """Offenes Wasser. Damit es sich wiederholt, laufen beide Muster über die ganze Fläche"""
    n = size * S
    x, y = grid(n, n)
    a = t * 2 * np.pi
    q = lambda k, m, s: np.sin((x * k + y * m) / n * 2 * np.pi + s)
    w = q(1, 2, a) * 0.5 + q(-2, 1, 1.3 - a) * 0.4 + q(3, 1, 0.7) * 0.3 + q(1, -3, 2.1 + a) * 0.3
    row = np.floor(y / 2)
    dash = noise((x / 3 + np.sin(a + row * 1.9) * 0.7) % (n / 3), row * 5.3 + 0.5, 0, 5)
    # Glitzern in Nestern statt überall
    nest = q(1, 1, 0.4) + q(2, -1, 2.0) * 0.7 > 0.35
    v = 0.36 - (w > 0.75) * 0.08 + (dash > 0.78) * nest * (y % 2 < 1) * 0.30
    return image(pick(WATER, np.clip(v, 0, 0.999)), 1.0), image(normals(w * 0.6, 0.6), 1.0)


def wall(seed=21):
    """Mauerkrone als Bogen 2 × 3"""

    def paint(x, y, d, top):
        near, gap, ident = cells(x / 5.33, y / 5.33, 3, seed)
        v = 0.66 + ident * 0.16 - (gap < 0.12) * 0.24 + (0.3 - near) * 0.2
        c = pick(STONE, np.clip(v, 0, 0.999))
        c = np.where((d < 1.3)[..., None], STONE[1], c)
        c = np.where(((d >= 1.3) & (d < 2.3))[..., None], STONE[5] * 0.96, c)
        return c, np.minimum(d, 3) + smooth(0, 0.3, gap), d > 0

    return blob(paint, seed, amount=0.5, round_=3.0, gap=0.3)


def face(seed=31):
    """Vorderseite der Mauer: links, zwei Mitten, rechts, ganz allein"""
    out, nor = [], []
    for i in range(5):
        x, y = grid(S, S)
        row = np.floor((y - 2) / 7)
        shift = np.where(row % 2 == 0, 0, 4) + i * 3 * (i in (1, 2))
        fx = (x + shift) % 8
        fy = (y - 2) % 7
        edge = np.minimum(fx, fy)
        ident = noise(np.floor((x + shift) / 8) * 3.1 + i, row * 2.7 + 0.5, 0, seed + i)
        v = 0.40 + ident * 0.24 + ((fy < 2) | (fx < 2)) * 0.13 - y * 0.008
        v = np.where(edge < 1.0, 0.18, v)
        v = np.where(y < 2, 0.85 - (y > 1) * 0.35, v)
        v = np.where(y > S - 2, v - 0.18, v)
        lit = noise(x / 2.5, y / 5 + 0.3, 0, seed + 9 + i)
        green = (lit > 0.60) & (y > 2) & (y < 5 + lit * 8)
        c = pick(STONE, np.clip(v, 0, 0.999))
        c = np.where(green[..., None], pick(GRASS, np.clip(0.72 - y * 0.035, 0, 0.99)), c)
        a = np.ones((S, S), bool)
        if i in (0, 4):
            a &= x > 1
            c[(x < 2) & (x > 1)] = STONE[1]
        if i in (3, 4):
            a &= x < S - 1
            c[(x > S - 2) & (x < S - 1)] = STONE[1]
        out.append(image(c, a))
        nor.append(image(normals(np.minimum(edge, 1.5) + green * 1.0, 0.7), 1.0))
    return np.concatenate(out, 1), np.concatenate(nor, 1)


def build():
    """Alles auf ein Bild: 24 × 12 Kacheln"""
    col, nor = np.zeros((12 * S, 24 * S, 4)), np.zeros((12 * S, 24 * S, 4)) + [0.5, 0.5, 1, 1]

    def put(pair, cx, cy):
        h, w = pair[0].shape[:2]
        s = np.s_[cy * S : cy * S + h, cx * S : cx * S + w]
        col[s], nor[s] = pair

    put(turf(), 0, 0)
    put(path(), 4, 0)
    put(dirt(), 16, 0)
    put(pebbles(), 20, 0)
    put(wall(), 8, 0)
    put(face(), 10, 0)
    for i in range(4):
        put(water(i / 4), i * 4, 4)
        put(deep(i / 4), i * 4, 7)
    return col, nor


TOML = """# Meadow, path, pond and old walls, seen from above. Painted by scripts/flat_art of the repository of Skald
normal = "vale_n"
size = 16

[tile.grass]
key = ","
fill = { at = [0, 0], size = [4, 4] }
at = [0, 0]

[tile.path]
key = ":"
at = [4, 0]
auto = "blob"
fill = { at = [16, 0], size = [4, 4] }
[[tile.path.deco]]
near = "?#?/###/?#?"
at = [[20, 0], [21, 0], [22, 0], [23, 0]]
chance = 0.3

[tile.water]
key = "~"
at = [0, 4]
auto = "blob"
fill = { at = [0, 7], size = [4, 4] }
frames = 4
speed = 3
step = [4, 0]
solid = true
shadow = false

[tile.wall]
key = "#"
at = [8, 0]
auto = "blob"
solid = true
# Where nothing stands in front of it, the wall shows its stones
[[tile.wall.rule]]
near = "???/.#./?.?"
at = [[14, 0]]
[[tile.wall.rule]]
near = "???/.##/?.?"
at = [[10, 0]]
[[tile.wall.rule]]
near = "???/##./?.?"
at = [[13, 0]]
[[tile.wall.rule]]
near = "???/###/?.?"
at = [[11, 0], [12, 0]]
"""
