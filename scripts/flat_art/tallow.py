"""Kacheln für ein Dorf am Teich (`tallow`) und einen Keller voller Akten (`vault`), beide von schräg oben. Der Boden
hat am Ufer selbst seine Kante: Darunter liegen Wasser und Spiegelung in Schichten für sich."""

import numpy as np

from core import cells, fbm, grid, image, noise, normals, pick, ramp, smooth
from meadow import DIRT, GRASS, S, blob, deep, dirt, path, pebbles, turf, wobble

COBBLE = ramp("2c2c44 4a4c60 6c6e7c 8e8e90 b4b0a4")
ROCK = ramp("20203a 38385a 58587a 80809a aeacb4 d8d4c8")
MARBLE = ramp("121a30 1c2944 27385a 34496c 486284")
BRICK = ramp("14122a 241f42 38305c 544878 7a6c98 a89cb8")
RUG = ramp("3a0c24 681c30 98303c c05048")
GILT = ramp("7a4a20 c88830 f8cc58")
FLAT = [0.5, 0.5, 1, 1]


def shore(seed=3):
    """Wiese mit Ufer als Bogen 2 × 3: Nach Süden sieht man die Wand der Böschung"""
    w, h = 2 * S, 3 * S
    col, nor = np.zeros((h, w, 4)), np.zeros((h, w, 4)) + FLAT
    for px, py, n, inner in ((0, 0, S, False), (S, 0, S, True), (0, S, 2 * S, False)):
        x, y = grid(n, n)
        if inner:
            ex, ey = np.minimum(x, n - x), np.minimum(y, (n - y) / 2.6)
            d = np.hypot(ex, ey) - 2.4 + (noise(x / 1.5, y / 1.5, 0, seed) - 0.5)
            low = np.where(y > n / 2, d * 2.6, 99.0)
        else:
            a = [wobble(v % S, seed + i, 1.8) for i, v in enumerate((y, y, x, x))]
            left, right, top, low = x - 1.2 - a[0], n - 1.2 - a[1] - x, y - 1.2 - a[2], n - 1.2 - a[3] - y
            dx, dy = np.minimum(left, right), np.minimum(top, low / 1.4)
            d = np.where((dx < 5) & (dy < 5), 5 - np.hypot(5 - dx, 5 - dy), np.minimum(dx, dy))
            low = np.where(d < 0, d, low)
        v = 0.47 + (fbm(x / 8, y / 8, 3, 4, seed) - 0.5) * 0.4
        v += (noise(x / 1.1, y / 2.2, 0, seed + 4) > 0.8) * 0.16
        v = np.where(d < 2.2, v + 0.16, v)
        c = pick(GRASS, np.clip(v, 0, 0.999))
        wall = low < 5.2
        b = 0.62 - (5.2 - low) * 0.09 + (noise(x / 1.6, y / 3, 0, seed + 1) - 0.5) * 0.35
        c = np.where(wall[..., None], pick(DIRT, np.clip(b, 0, 0.9)), c)
        c = np.where(((low > 4.2) & (low < 5.6))[..., None], GRASS[1], c)
        c = np.where(((d < 0.9) & ~wall)[..., None], DIRT[3], c)
        e = np.where(wall, low * 0.4, 2 + (d < 2.2) * 0.5)
        s = np.s_[py : py + n, px : px + n]
        col[s], nor[s] = image(c, d > 0), image(normals(e, 0.5), 1.0)
    return col, nor


def stones(x, y, period, seed):
    """Runde Steine mit Licht von links oben"""
    near, gap, ident = cells(x / 5.33, y / 5.33, period, seed)
    v = 0.44 + ident * 0.20 + (0.30 - near) * 0.35 - (gap < 0.10) * 0.45
    return np.clip(v + (noise(x / 8, y / 8, 0, seed) - 0.5) * 0.12, 0, 0.999), smooth(0, 0.3, gap) * 2, gap, ident


def cobble(seed=7):
    """Pflaster: runde Steine, am Rand locker"""

    def paint(x, y, d, top):
        v, e, gap, ident = stones(x, y, 6, seed)
        return pick(COBBLE, v), e, (d > 3) | ((d > -0.4) & (gap > 0.10) & (ident > 0.35))

    return blob(paint, seed, amount=2.6, round_=6.0)


def paving(size=4, seed=7):
    n = size * S
    x, y = grid(n, n)
    v, e, _, _ = stones(x, y, 12, seed)
    return image(pick(COBBLE, v), 1.0), image(normals(e, 0.6), 1.0)


def cliff(rows=3, seed=4):
    """Felswand, `rows` hoch und nach vier Kacheln von vorn"""
    w, h = 4 * S, rows * S
    x, y = grid(w, h)
    lump = np.zeros((h, w))
    shade = np.zeros((h, w))
    near, gap, ident = cells(x / 10.67, y / 8 + np.floor(x / 10.67) * 0.0, 6, seed)
    lump = smooth(0, 0.3, gap) * 3 + ident * 2
    shade = 0.46 + ident * 0.26 - (gap < 0.09) * 0.26 + (0.45 - near) * 0.25 - y / h * 0.18
    shade += (fbm(x / 8, y / 4, 3, 8, seed) - 0.5) * 0.3
    c = pick(ROCK, np.clip(shade, 0, 0.999))
    edge = 3.5 + noise(x / 4, x * 0, 16, seed) * 5 + (noise(x / 2, x * 0 + 3, 32, seed) > 0.6) * 3
    grass = y < edge
    c = np.where(grass[..., None], pick(GRASS, np.clip(0.75 - y * 0.05, 0, 0.99)), c)
    c = np.where(((y >= edge) & (y < edge + 1.6))[..., None], ROCK[0], c)
    c = np.where((y > h - 3)[..., None], pick(ROCK, np.full(y.shape, 0.12)), c)
    return image(c, 1.0), image(normals(lump + grass * 2, 0.7), 1.0)


def marble(size=4, seed=9):
    """Polierte Platten, jede einen Meter groß, mit Adern. Die Deckkraft der Normalen sagt, wo es glänzt"""
    n = size * S
    x, y = grid(n, n)
    fx, fy = x % S, y % S
    ident = noise(np.floor(x / S) * 3.7 + 0.5, np.floor(y / S) * 2.9 + 0.5, 0, seed)
    vein = np.abs(fbm(x / 10.67, y / 10.67, 4, 6, seed) - 0.5) < 0.012
    seam = (fx < 1) | (fy < 1)
    v = 0.44 + (ident - 0.5) * 0.34 + vein * 0.22 + ((fx < 2) | (fy < 2)) * 0.10 - seam * 0.34
    crack = noise(x / 3, y / 3, 0, seed + 1) > 0.965
    n_ = image(normals(np.where(seam, 0, 1.5), 0.5), 1.0)
    n_[..., 3] = np.where(seam | crack, 0.1, 0.9)
    return image(pick(MARBLE, np.clip(v - crack * 0.2, 0, 0.999)), 1.0), n_


def rug(seed=2):
    def paint(x, y, d, top):
        weave = ((np.floor(x) + np.floor(y)) % 2) * 0.07
        v = 0.55 + weave + (noise(x / 4, y / 4, 8, seed) - 0.5) * 0.25
        c = pick(RUG, np.clip(v, 0, 0.999))
        c = np.where((d < 3.4)[..., None], pick(GILT, 0.55 + weave), c)
        c = np.where(((d < 1.4) | ((d > 3.4) & (d < 4.4)))[..., None], RUG[0], c)
        return c, np.where(d > 0, 1.0, 0), d > 0

    col, nor = blob(paint, seed, amount=0.0, round_=1.0, gap=0.0)
    nor[..., 3] = 0
    return col, nor


def crown(seed=21):
    """Oberseite der Mauern: fast schwarz, damit die Räume leuchten, mit heller Kante"""

    def paint(x, y, d, top):
        near, gap, ident = cells(x / 5.33, y / 5.33, 3, seed)
        v = 0.20 + ident * 0.08 - (gap < 0.12) * 0.12
        c = pick(BRICK, np.clip(v, 0, 0.999))
        c = np.where((d < 3.2)[..., None], pick(BRICK, 0.55 + ident * 0.2), c)
        c = np.where((d < 1.0)[..., None], BRICK[5], c)
        return c, np.minimum(d, 3), d > -9

    col, nor = blob(paint, seed, amount=0.0, round_=2.0, gap=0.0)
    nor[..., 3] = 0.15
    return col, nor


def brick(seed=5):
    """Wand des Kellers, zwei Kacheln hoch: Gesims, Ziegel, Sockel"""
    w, h = 4 * S, 2 * S
    x, y = grid(w, h)
    row = np.floor((y - 5) / 5)
    shift = (row % 2) * 5
    fx, fy = (x + shift) % (w / 6.4 / 1.0), (y - 5) % 5
    ident = noise(np.floor(((x + shift) % w) / 10) * 3.1, row * 2.7 + 0.5, 0, seed)
    seam = (fx < 1) | (fy < 1)
    v = 0.40 + ident * 0.26 - y / h * 0.10 + ((fx < 2) | (fy < 2)) * 0.08
    v = np.where(seam, 0.16, v)
    e = np.where(seam, 0, 1.5)
    top, low = y < 5, y > h - 5
    v = np.where(top, 0.86 - y * 0.09, v)
    v = np.where((y >= 5) & (y < 7), 0.12, v)
    v = np.where(low, 0.62 - (y - h + 5) * 0.09, v)
    e = np.where(top | low, 3, e)
    moss = (noise(x / 4, y / 6, 16, seed + 9) > 0.72) & ~top
    c = pick(BRICK, np.clip(v, 0, 0.999))
    c = np.where(moss[..., None], pick(ramp("173a44 235a58 3a806c"), np.clip(v + 0.2, 0, 0.99)), c)
    n = image(normals(e, 0.7), 1.0)
    n[..., 3] = np.where(moss, 0.9, 0.3)
    return image(c, 1.0), n


def lay(parts, w, h):
    col, nor = np.zeros((h * S, w * S, 4)), np.zeros((h * S, w * S, 4)) + FLAT
    for (c, n), cx, cy in parts:
        s = np.s_[cy * S : cy * S + c.shape[0], cx * S : cx * S + c.shape[1]]
        col[s], nor[s] = c, n
    return col, nor


def village():
    parts = [(turf(), 0, 0), (shore(), 4, 0), (path(), 6, 0), (dirt(), 8, 0), (pebbles(), 12, 0)]
    parts += [(cobble(), 4, 3), (paving(), 12, 1), (cliff(), 0, 4)]
    return lay(parts + [(deep(i / 4), i * 4, 7) for i in range(4)], 16, 11)


def cellar():
    return lay([(marble(), 0, 0), (rug(), 4, 0), (crown(), 6, 0), (brick(), 4, 3)], 8, 5)


VILLAGE = """# Meadow with its shore, path, cobbles, rock and water. Painted by scripts/flat_art
normal = "tallow_n"
size = 16

[tile.grass]                # where it ends one sees its bank, and below it whatever layer is there
key = ","
at = [4, 0]
auto = "blob"
fill = { at = [0, 0], size = [4, 4] }

[tile.path]
key = ":"
at = [6, 0]
auto = "blob"
fill = { at = [8, 0], size = [4, 4] }
[[tile.path.deco]]
near = "?#?/###/?#?"
at = [[12, 0], [13, 0], [14, 0], [15, 0]]
chance = 0.3

[tile.cobble]
key = "o"
at = [4, 3]
auto = "blob"
fill = { at = [12, 1], size = [4, 4] }

# A face of rock, three tiles high. Each row is a tile of its own, so that they always fit
[tile.rock_top]
key = "T"
fill = { at = [0, 4], size = [4, 1] }
at = [0, 4]
solid = true
[tile.rock]
key = "M"
fill = { at = [0, 5], size = [4, 1] }
at = [0, 5]
solid = true
[tile.rock_foot]
key = "B"
fill = { at = [0, 6], size = [4, 1] }
at = [0, 6]
solid = true

[tile.water]
key = "~"
at = [0, 7]
fill = { at = [0, 7], size = [4, 4] }
frames = 4
speed = 3
step = [4, 0]
solid = true
shadow = false
[tile.shallow]              # the same below the edge of the meadow, where one may walk
key = "-"
at = [0, 7]
fill = { at = [0, 7], size = [4, 4] }
frames = 4
speed = 3
step = [4, 0]
"""
CELLAR = """# Marble, carpet and walls of the vault. Painted by scripts/flat_art of the repository of Skald
normal = "vault_n"
size = 16
gloss = 0.7                 # the opacity of the normal map says where: marble shines, carpet does not

[tile.floor]
key = "_"
at = [0, 0]
fill = { at = [0, 0], size = [4, 4] }

[tile.rug]
key = "r"
at = [4, 0]
auto = "blob"

[tile.wall]                 # seen from above
key = "#"
at = [6, 0]
auto = "blob"
solid = true
[tile.face]                 # its front, two tiles high
key = "H"
at = [4, 3]
fill = { at = [4, 3], size = [4, 1] }
solid = true
[tile.foot]
key = "h"
at = [4, 4]
fill = { at = [4, 4], size = [4, 1] }
solid = true
"""
