"""Gemalte Kacheln: dunkle Erde mit weichem Moos obenauf, für `auto = "blob"`. Nach innen wird alles ruhig und fast
schwarz: Dort endet das Licht, und keine Fuge fällt auf."""

import numpy as np

from brush import circle, stroke
from core import blend, cells, fbm, noise, normals, ramp, smooth

S = 96
MOSS = ramp("0b2a35 125056 1f7f6b 4db483 a6e59a")
EARTH = ramp("0d0b1a 17142c 2a2548 453c68 6f6290 a596b8")
DARK = 0.10


def edge(t, seed, amount):
    """Unruhige Kante, nach einer Kachel dieselbe"""
    z = np.zeros_like(t) + 0.37
    a = noise(t / 24, z + seed, S // 24, seed) - 0.5
    b = noise(t / 8, z + seed * 2, S // 8, seed + 3) - 0.5
    return (a * 1.5 + b * 0.5) * amount


def solid(x, y, w, h):
    """Tiefe unter der Oberfläche und Tiefe unter der oberen Kante"""
    left, right = x - 3 - edge(y, 1, 7), w - 3 - edge(y, 2, 7) - x
    top, low = y - 3 - edge(x, 3, 5), h - 4 - edge(x, 4, 9) - y
    dx, dy = np.minimum(left, right), np.minimum(top, low)
    r = 20.0
    d = np.where((dx < r) & (dy < r), r - np.hypot(r - np.minimum(dx, r), r - np.minimum(dy, r)), np.minimum(dx, dy))
    return d, top


def earth(x, y, d, up, seed=0):
    """Farbe und Höhe: am Rand Steine im Lehm, innen Ruhe"""
    near, gap, ident = cells(x / 24, y / 24, 4, seed)
    clay = fbm(x / 12, y / 12, 4, 8, seed + 1)
    fade = smooth(47, 16, d)
    stone = (ident > 0.45) * smooth(0.05, 0.22, gap)
    light = 0.30 + (clay - 0.5) * 0.5 + stone * (0.16 + 0.25 * (0.4 - near))
    light += smooth(9, 1, d) * 0.12
    light = light * fade + DARK * (1 - fade)
    h = np.minimum(d, 22) * 0.55 + (stone * smooth(0.05, 0.35, gap) * 6 + clay * 5) * fade
    return blend(EARTH, light), h


def moss(x, y, top, d, c, h, seed=0):
    """Polster auf der oberen Kante, das in Zotteln herunterhängt"""
    z = np.zeros_like(x) + 0.5
    long = 10 + 10 * noise(x / 16, z, S // 16, seed + 8) + 7 * noise(x / 6, z, S // 6, seed + 9)
    # Zotteln: spitze Bögen
    lock = np.abs(((x + 6 * noise(x / 24, z + 4, S // 24, seed)) % 12) / 6 - 1)
    long = long + 9 * (1 - lock) ** 0.8 - 4
    k = smooth(1.5, -1.5, top - long)
    tone = 0.92 - top / long * 0.62 + (fbm(x / 5, top / 9, 3, 0, seed + 10) - 0.5) * 0.45 - lock * 0.12
    m = blend(MOSS, tone)
    shade = smooth(long + 14, long, top) * (1 - k) * 0.55
    c = c * (1 - shade[..., None])
    return c * (1 - k[..., None]) + m * k[..., None], h * (1 - k) + (h + 7 - top * 0.12 + (1 - lock) * 3) * k


def cell(w, h, kind, seed=0):
    ss = 2
    y, x = np.mgrid[0 : h * ss, 0 : w * ss]
    x, y = (x + 0.5) / ss, (y + 0.5) / ss
    if kind == "inner":
        ex, ey = np.minimum(x, S - x), np.minimum(y, S - y)
        d = np.hypot(ex, ey) - 5 - edge(x, 5, 3)
        top = np.where(y < S / 2, d, 99.0)
    elif kind in "/\\":
        line = S - x if kind == "/" else x
        top = (y - line - edge(x, 3, 5)) * 0.8
        d = top * 0.9
    else:
        d, top = solid(x, y, w, h)
    c, e = earth(x, y, d, top)
    if kind == "inner":
        k = smooth(7, 0, d)[..., None] * (y < S / 2)[..., None]
        c = c * (1 - k) + blend(MOSS, np.full(x.shape, 0.5)) * k
    else:
        c, e = moss(x, y, top, d, c, e)
    a = smooth(-0.6, 0.6, d)

    def small(v):
        return v.reshape(h, ss, w, ss, *v.shape[2:]).mean((1, 3))

    a, c, e = small(a), small(c), small(e)
    return np.dstack([c, a]), np.dstack([normals(e, 0.55), np.ones(a.shape)])


def inside(n=4, seed=0):
    """Tiefes Inneres: kaum sichtbare Brocken, am Rand wie die Kanten"""
    size = n * S
    y, x = np.mgrid[0:size, 0:size] + 0.5
    near, gap, ident = cells(x / 48, y / 48, size // 48, seed + 20)
    border = np.minimum(np.minimum(x, size - x), np.minimum(y, size - y))
    k = smooth(4, 40, border)
    v = DARK + k * (
        (ident > 0.5) * smooth(0.02, 0.2, gap) * (0.10 + 0.22 * (0.45 - near) + 0.12 * ident)
        + (fbm(x / 24, y / 24, 4, size // 24, seed) - 0.5) * 0.24
    )
    e = smooth(0.0, 0.4, gap) * (ident > 0.5) * 9 * k
    return np.dstack([blend(EARTH, v), np.ones(x.shape)]), np.dstack([normals(e, 0.5), np.ones(x.shape)])


def grass(seed, blades=11, tall=(26, 66)):
    """Büschel zum Aufsetzen, eine Kachel groß"""
    from brush import Sheet

    rng = np.random.default_rng(seed)
    s = Sheet(S, S, 2)
    for i in range(blades):
        px, long = rng.uniform(16, S - 16), rng.uniform(*tall)
        lean = rng.uniform(-0.45, 0.45)
        tip = (px + lean * long, S - long)
        mid = (px + lean * long * 0.25, S - long * 0.55)
        k = i / blades
        colors = ("0f4650 1a6a62", "14565a 2f8f74", "1b6a62 56b886", "237a68 93dc97")[min(int(k * 4), 3)]
        both = colors.split()
        s.lay(
            stroke(s.x, s.y, [(px, S + 4), mid, tip], [2.6, 2.2, 0.5], 8), f"{both[1]} {both[0]}", 2, i * 0.2, dry=0.05
        )
    return s.out(1.0)[:2]


def planks():
    """Durchlässiger Steg aus drei Kacheln: ein Ast mit Moos"""
    from brush import Sheet, limb

    s = Sheet(3 * S, S, 2)
    x, y = s.x, s.y
    d = limb(x, y, (16, 16), (3 * S - 16, 16), 12, 12) + (fbm(x / 20, y / 8, 3, 0, 3) - 0.5) * 5
    s.lay(d, "8a6a72 4a3a58 2a2142", 10, dry=0.28, rim="b7949a")
    for px in (30, 3 * S - 34):
        s.lay(stroke(x, y, [(px, 18), (px + 5, 40), (px - 4, 62)], [6, 4, 0.6]), "5a475e 2a2142", 4, -1)
    top = y - 3 - edge(x, 3, 4)
    long = 7 + 7 * noise(x / 14, x * 0, 0, 5) + 4 * np.abs((x % 14) / 7 - 1)
    m = np.maximum(np.maximum(top - long, -top), np.maximum(14 - x, x - 3 * S + 14))
    s.lay(m, "93dc97 2f8f74 14565a", 5, 3, dry=0.2)
    return s.out(0.8)[:2]


def sheets():
    """Alle Kacheln: 6 breit für Block und Inneres, darunter Schrägen, Steg und Gras"""
    c = np.zeros((6 * S, 6 * S, 4))
    n = np.zeros((6 * S, 6 * S, 4)) + [0.5, 0.5, 1, 1]

    def put(cx, cy, pair):
        for img, part in zip((c, n), pair):
            img[cy * S : cy * S + part.shape[0], cx * S : cx * S + part.shape[1]] = part

    put(0, 0, cell(S, S, "alone"))
    put(1, 0, cell(S, S, "inner"))
    put(0, 1, cell(2 * S, 2 * S, "block"))
    put(2, 0, inside())
    put(0, 3, cell(S, S, "/"))
    put(1, 3, cell(S, S, "\\"))
    put(0, 4, planks())
    for i in range(6):
        put(i, 5, grass(i + 3, 7 + i % 3 * 3, (22, 40 + i * 6)))
    return c, n


TILES = """# Forest floor. The picture was made with code, see scripts/flat_art in the repository of Skald.
normal = "glade_n"
size = 96

[tile.earth]
key = "#"
at = [0, 0]
auto = "blob" # corners and edges from 2 x 3 tiles
fill = { at = [2, 0], size = [4, 4] }
joins = ["up", "down"]
solid = true
[[tile.earth.deco]]
near = "?.?/?#?/???"
at = [[0, 5], [1, 5], [2, 5], [3, 5], [4, 5], [5, 5]]
offset = [0, 1]
chance = 0.85
sway = 0.07

[tile.up]
key = "/"
at = [0, 3]
joins = ["earth"]
solid = "/"

[tile.down]
key = "\\\\"
at = [1, 3]
joins = ["earth"]
solid = "\\\\"

[tile.branch]
key = "="
at = [1, 4]
solid = true
one_way = true
[[tile.branch.rule]]
near = "???/.##/???"
at = [[0, 4]]
[[tile.branch.rule]]
near = "???/##./???"
at = [[2, 4]]
"""
