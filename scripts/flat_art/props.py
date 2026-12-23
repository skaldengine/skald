"""Kleines für die Höhle im Pixelstil. Jede Funktion liefert Farbe, Normale und Leuchtendes, fehlt eins, None."""
import numpy as np

from core import blend, fbm, grid, image, noise, normals, pick, ramp, rgb, sheet, smooth

CRYSTAL = ramp("0b1d3f 123a6b 1b69a0 2fa6cc 74e0ea d8fff6")
IRON = ramp("0e0d18 1c1b2b 32324a 53546e 8285a0")
FLAME = ramp("7a2412 d2551c f79a34 ffd873 fff6cf")
LEAF = ramp("0b2229 0f3b3d 17594f 2b7d5c 57a869 9fd486")
CAP = ramp("251338 4a1f5e 7d3488 c25aa6 f29ec0")


def empty(w, h):
    return np.zeros((h, w, 4))


def dot(img, x, y, c):
    if 0 <= x < img.shape[1] and 0 <= y < img.shape[0]:
        img[y, x] = [*c, 1]


def lantern():
    """Laterne an einem Haken, 12 × 18"""
    w, h = 12, 18
    c, g, hei = empty(w, h), empty(w, h), np.zeros((h, w))
    for y in range(4):
        dot(c, 5 + (y % 2), y, IRON[3])
    for y in range(4, 17):
        half = {4: 2, 5: 3, 6: 4, 15: 4, 16: 3}.get(y, 4)
        for x in range(6 - half, 6 + half):
            edge = x in (6 - half, 5 + half)
            if y < 7 or y > 14 or edge:
                dot(c, x, y, IRON[3 if y in (4, 6, 15) and not edge else 1 + (x < 6)])
                hei[y, x] = 2
            else:
                d = np.hypot((x - 5.5) / 3.2, (y - 11.2) / 4.4)
                f = pick(FLAME, 1.02 - d * 0.75)
                dot(c, x, y, f)
                dot(g, x, y, f * (1.1 - d * 0.55))
    return c, image(normals(hei, 0.8), 1.0), g


def crystals(seed, w=30, h=26, count=6):
    """Kristalle, die aus dem Boden wachsen"""
    rng = np.random.default_rng(seed)
    c, g, n = empty(w, h), empty(w, h), np.zeros((h, w, 3)) + [0.5, 0.5, 1]
    x, y = grid(w, h)
    lean = np.sort(rng.uniform(-0.62, 0.62, count))
    order = np.argsort(-np.abs(lean))
    for i in order:
        a = lean[i]
        long, wide = h * (1.0 - abs(a) * 0.75) * rng.uniform(0.72, 0.95), rng.uniform(2.0, 3.4)
        fx, fy = w / 2 + a * w * 0.42, h + 1
        ux, uy = np.sin(a), -np.cos(a)
        s = (x - fx) * ux + (y - fy) * uy
        t = (x - fx) * -uy + (y - fy) * ux
        half = wide * np.minimum(1, (long - s) / (wide * 1.5))
        on = (s > 0) & (s < long) & (np.abs(t) < half)
        k = t / np.maximum(half, 0.1)
        ridge = 0.15 + 0.3 * np.sin(i * 2.1)
        v = np.where(k < ridge, 0.72, 0.34) + s / long * 0.28 - (np.abs(k) > 0.78) * 0.16
        v = np.where(np.abs(k - ridge) < 0.22, 0.95, v)
        col = pick(CRYSTAL, v)
        c[on] = np.dstack([col, np.ones_like(v)])[on]
        lit = np.clip(0.25 + s / long * 0.75, 0, 1)[..., None] * col
        g[on] = np.dstack([lit, np.ones_like(v)])[on]
        side = np.where(k < ridge, -0.6, 0.55)
        vec = np.stack([side * uy * -1 + ux * 0.1, side * ux * -1 + 0.25, np.full_like(v, 0.7)], -1)
        vec /= np.linalg.norm(vec, axis=-1, keepdims=True)
        n[on] = (vec * 0.5 + 0.5)[on]
    return c, image(n, 1.0), g


def mushrooms(seed, w=22, h=16):
    rng = np.random.default_rng(seed)
    c, g, hei = empty(w, h), empty(w, h), np.zeros((h, w))
    for px, tall, r in ((6, 6, 4), (15, 11, 6), (10, 4, 3)):
        lean = rng.uniform(-0.12, 0.12)
        for k in range(tall):
            for dx in (0, 1):
                dot(c, int(px + dx + lean * k), h - 1 - k, LEAF[4 - dx] * 0.9 + 0.1)
        cy = h - 1 - tall
        for yy in range(-r, 2):
            for xx in range(-r, r + 1):
                d = np.hypot(xx / (r + 0.3), yy / (r * 0.72 + 0.3))
                if d <= 1:
                    v = 0.75 - yy * -0.02 - d * 0.45 + (xx < 0) * 0.12
                    spot = (xx * 3 + yy * 5 + seed) % 11 == 0 and d < 0.8
                    q = CAP[4] if spot else pick(CAP, v)
                    X, Y = int(px + 0.5 + xx + lean * tall), cy + yy
                    dot(c, X, Y, q)
                    if 0 <= X < w and 0 <= Y < h:
                        hei[Y, X] = 3 - d * 3
                    if yy >= 0 or spot:
                        dot(g, X, Y, np.array([1.0, 0.55, 0.85]) * (1.0 if spot else 0.7))
    return c, image(normals(hei, 0.9), 1.0), g


def vines(seed, w=24, h=48, count=5):
    """Ranken, die von oben hängen"""
    rng = np.random.default_rng(seed)
    c = empty(w, h)
    for i in range(count):
        x0, long = 2 + (w - 4) * (i + rng.uniform(0.2, 0.8)) / count, int(rng.uniform(0.35, 1) * h)
        ph = rng.uniform(0, 6)
        for y in range(long):
            x = int(round(x0 + np.sin(y * 0.16 + ph) * 1.4 * y / h))
            dot(c, x, y, pick(LEAF, 0.25 + 0.2 * (1 - y / long)))
            if y % 3 == i % 3 and y > 2:
                s = -1 if (y // 3) % 2 else 1
                for k in range(1, 4 if y < long * 0.7 else 3):
                    dot(c, x + s * k, y + (k > 1), pick(LEAF, 0.45 + 0.14 * k + 0.2 * y / h))
                    dot(c, x + s * k, y + 1 + (k > 1), pick(LEAF, 0.3 + 0.1 * k))
        dot(c, x, long, LEAF[5])
    return c, None, None


def ember(n=8, s=12):
    """Schwebendes Licht zum Einsammeln"""
    cs, gs = [], []
    x, y = grid(s, s)
    for i in range(n):
        p = i / n * 2 * np.pi
        r = 3.0 + 0.45 * np.sin(p)
        ax, ay = np.abs(x - s / 2), np.abs(y - s / 2)
        k = (ax ** 0.8 + ay ** 0.8) ** 1.25 / r
        ang = np.arctan2(y - s / 2, x - s / 2) + p / 2
        v = 1.12 - k * 0.75 + 0.1 * np.sin(ang * 2)
        on = k < 1.12
        col = pick(FLAME, v)
        cs.append(image(col, on))
        gs.append(image(col * 1.0, on))
    return sheet(cs), None, sheet(gs)


def crate(s=16):
    x, y = grid(s, s)
    wood = ramp("1e1220 3a2030 5b3338 7f4c43 a86f52 cf9a6b")
    edge = np.minimum(np.minimum(x, s - x), np.minimum(y, s - y))
    grain = fbm(x / 6, y * 0.9, 3, 0, 5)
    v = 0.48 + (grain - 0.5) * 0.6 - (y % 4 < 1) * 0.2
    diag = np.abs((x - y)) < 1.8
    v = np.where(diag, 0.62 + (grain - 0.5) * 0.4, v)
    v = np.where(edge < 3, 0.66 + (grain - 0.5) * 0.4, v)
    v = np.where((edge > 2.4) & (edge < 3.6) | (edge < 1) & ((x + y) > s * 0.7), 0.14, v)
    for a in (2.5, 13.5):
        for b in (2.5, 13.5):
            v = np.where(np.hypot(x - a, y - b) < 0.8, 0.95, v)
    h = np.where(edge < 3, 3.0, np.where(diag, 2.4, 1.2)) + grain
    return image(pick(wood, v), 1.0), image(normals(h, 0.9), 1.0), None


def link(s=6, h=8):
    """Ein Glied Kette, wiederholt sich nach unten"""
    c = empty(s, h)
    rows = ["..##..", ".#..#.", ".#..#.", "..##..", "..#...", "..#...", "..#...", "..#..."]
    for y, r in enumerate(rows):
        for x, v in enumerate(r):
            if v == "#":
                dot(c, x, y, IRON[3 if x < 3 else 2])
    return c, None, None


def statue(w=26, h=44):
    """Wächter aus Stein mit leuchtenden Augen"""
    x, y = grid(w, h)
    stone = ramp("120e1f 1f1b36 302d52 494a74 6d7299 9aa3bd")
    c = np.abs(x - w / 2)
    hood = (c / 7.5) ** 2 + ((y - 11) / 10) ** 2 < 1
    cloak = (y > 12) & (c < 6 + (y - 12) * 0.2) & (y < h - 5)
    base = (y >= h - 5) & (c < 12.5 - (y < h - 3) * 1.5)
    face = (c / 4.0) ** 2 + ((y - 12.5) / 5.2) ** 2 < 1
    on = hood | cloak | base
    fold = np.sin(x * 1.15 + np.sin(y * 0.12) * 1.5) * 0.5 + 0.5
    v = 0.62 - (x / w) * 0.38 + (fbm(x / 3, y / 3, 3, 0, 8) - 0.5) * 0.45
    v = np.where(cloak & ~hood, v - 0.12 + fold * 0.2, v)
    v = np.where(face, 0.04, v)
    v = np.where(base, v + 0.05 - (np.abs(y - h + 5) < 1) * -0.18, v)
    hands = (np.abs(y - 24) < 2.4) & (c < 3.6)
    v = np.where(hands, 0.7 - (x / w) * 0.3, v)
    sword = (c < 1.2) & (y > 22) & (y < h - 5)
    v = np.where(sword & ~hands, 0.8 - (x > w / 2) * 0.35, v)
    crack = np.abs(noise(x / 5, y / 5, 0, 31) - 0.5) < 0.025
    v = np.where(crack & ~face, 0.1, v)
    hei = np.where(hood, 6 - ((c / 7.5) ** 2 + ((y - 11) / 10) ** 2) * 5, 3 + fold * 1.4 - c * 0.18) - face * 4
    eyes = (np.abs(np.abs(x - w / 2) - 2) < 0.9) & (np.abs(y - 12.5) < 0.8)
    col = pick(stone, v)
    col[eyes] = CRYSTAL[5]
    # Moos auf allem, was nach oben zeigt
    up = on & ~np.vstack([np.zeros((2, w), bool), on[:-2]])
    moss = up & (noise(x / 2.5, y, 0, 3) > 0.3)
    col[moss] = pick(LEAF, 0.45 + 0.5 * noise(x, y, 0, 4))[moss]
    g = image(np.where(eyes[..., None], CRYSTAL[4] * 1.0, 0), eyes)
    return image(col, on), image(normals(hei, 0.7), 1.0), g


def far(w, h, colors, seed, tall=0.75, wide=46, light=0.5):
    """Ferne Höhle: Säulen und Zapfen als weiche Umrisse, wiederholt sich nach `w` Punkten"""
    x, y = grid(w, h)
    period = max(1, round(w / wide))
    u = x / w * period
    low = fbm(u * 2, np.zeros_like(x) + 0.5, 4, period * 2, seed)
    high = fbm(u * 2, np.zeros_like(x) + 7.5, 4, period * 2, seed + 40)
    k = np.abs((u + (noise(np.floor(u), u * 0, period, seed + 3) - 0.5) * 0.4) % 1 - 0.5)
    pillar = noise(np.floor(u), u * 0 + 3, period, seed + 9) > 0.45
    t = y / h
    waist = 0.07 + 0.32 * np.abs(t - 0.52) ** 1.8 * 2.4 + (fbm(u * 6, t * 9, 3, period * 6, seed + 5) - 0.5) * 0.09
    rough = (fbm(u * 9, t * 3, 3, period * 9, seed + 6) - 0.5) * 0.05
    ground = t > 1.02 - low * 0.62 * tall + rough
    roof = t < high * 0.55 * tall + rough - 0.08
    column = pillar & (k < waist)
    on = ground | roof | column
    v = light + (fbm(u * 10, t * 8, 4, period * 10, seed + 7) - 0.5) * 0.5
    v += np.where(column, (waist - k) * 0.5 - 0.1, 0)
    # Kante, auf die etwas Licht fällt
    upper = np.vstack([np.zeros((2, w), bool), on[:-2]])
    v = np.where(on & ~upper, v + 0.3, v)
    return image(blend(colors, v), on), None, None


def shaft(w=48, h=160):
    """Lichtstrahl, zum Hintergrund dazugezählt"""
    x, y = grid(w, h)
    k = np.abs(x / w - 0.5) * 2
    a = smooth(1, 0.1, k) * smooth(0, 0.08, y / h) * smooth(1, 0.15, y / h)
    a *= 0.6 + 0.4 * noise(x / 5, x * 0, 0, 2)
    a = np.floor(a * 8) / 8
    return image(np.zeros((h, w, 3)) + rgb("a8d8ff"), a * 0.5), None, None
