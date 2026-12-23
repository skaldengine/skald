"""Pixelfigur von schräg oben: Wanderer mit Kapuze in drei Richtungen, dazu Schleime."""

import numpy as np

from core import grid, image, normals, pick, ramp, rgb, rim, sheet

W, H = 40, 40
FOOT = (20, 31)
CLOAK = ramp("1d1b3e 2f3166 4a5696 7189bd a9cbe4")
SCARF = ramp("7a1630 c33a40 f06a44 ffb765")
SKIN = ramp("8a4a4a d18b6a f3c49a")
BLADE = ramp("6f86a8 b9d4e6 ffffff")
EDGE = "0d0b1e"


def disc(x, y, cx, cy, a, b):
    return ((x - cx) / a) ** 2 + ((y - cy) / b) ** 2


def paint(out, hi, on, colors, light, high):
    c = pick(colors, np.broadcast_to(light, on.shape))
    out[on] = np.dstack([c, np.ones(on.shape)])[on]
    hi[on] = np.broadcast_to(high, on.shape)[on]


def pose(way, step=0.0, bob=0.0, lean=0.0, swing=None, roll=None, wind=0.0):
    """way: down, up oder side (nach rechts). step: Schritt −1 bis 1, swing: 0 bis 1 durch einen Hieb, roll: 0 bis 1"""
    x, y = grid(W, H)
    out, hi = np.zeros((H, W, 4)), np.zeros((H, W))
    mx, low = FOOT[0], FOOT[1]
    if roll is not None:
        # Zusammengerollt, das Tuch läuft außen herum
        cy = low - 6.5
        r = disc(x, y, mx, cy, 7, 6.6)
        a = np.arctan2(y - cy, x - mx) + roll * 2 * np.pi
        paint(out, hi, r < 1, CLOAK, 0.75 - r * 0.35 - (y - cy) * 0.03 + 0.15 * (np.sin(a * 2) > 0.4), 5 - r * 4)
        paint(out, hi, (r < 1) & (np.abs(np.sin(a + 0.4)) < 0.28) & (r > 0.1), SCARF, 0.75 - (y - cy) * 0.06, 5 - r * 3)
        return finish(out, hi)
    side = way == "side"
    # Füße
    for k in (-1, 1):
        up = max(step * k, 0) * 2.2
        fx = mx + (step * k * 3.4 + 0.6 if side else k * 2.6)
        fy = low - 0.6 - up + (0 if side else -abs(step) * 0.2)
        paint(out, hi, disc(x, y, fx + (0.8 if side else 0), fy, 2.3 if side else 1.8, 1.5) < 1, CLOAK, 0.15, 1)
    by = low - 7.5 + bob
    # Umhang
    top, wide = by - 5.5, 5.4 if side else 6.2
    t = np.clip((y - top) / 11.0, 0, 1)
    half = 3.2 + (wide - 3.2) * t**0.8
    cx = mx + lean * (1 - t) - (wind * 2.2 * t if side else 0)
    on = (np.abs(x - cx) < half) & (y > top) & (y < by + 5.6 + np.sin(x * 1.3 + step * 2) * 0.6)
    u = (x - cx) / half
    fold = np.sin(u * 5 + step * 1.6) * 0.10 * t
    paint(out, hi, on, CLOAK, 0.52 - u * 0.24 - t * 0.12 + fold, 4 * (1 - u * u))
    # Tuch
    ny = by - 5.2
    tail = -1 if side else (0.8 if way == "up" else 0)
    if tail:
        for i in range(9):
            s = i / 8
            px = mx + lean * 0.8 + (-3 - s * (4 + 5 * wind) if side else -1 + s * 2 + np.sin(step * 2 + s * 3) * 1.4)
            py = ny + 1 + s * (6 - 5 * wind if side else 7) + np.sin(s * 5 + step * 3) * (1.2 * wind)
            paint(out, hi, disc(x, y, px, py, 1.9 - s * 0.7, 1.7 - s * 0.5) < 1, SCARF, 0.75 - s * 0.45, 5)
    paint(out, hi, disc(x, y, mx + lean * 0.8, ny + 0.6, 4.6, 2.1) < 1, SCARF, 0.62 - (x - mx) * 0.05, 5)
    # Kopf mit Kapuze
    hx, hy = mx + lean, by - 10.0
    r = disc(x, y, hx, hy, 6.4, 5.9)
    paint(out, hi, r < 1, CLOAK, 0.80 - r * 0.24 - (y - hy) * 0.035 - (x - hx) * 0.025, 8 - r * 5)
    peak = disc(x, y, hx - (4.6 if side else 0), hy - (4.2 if side else 5.6), 2.3, 2.0) < 1
    paint(out, hi, peak & (r >= 0.9), CLOAK, 0.72, 5)
    if way != "up":
        fx = hx + (2.6 if side else 0)
        f = disc(x, y, fx, hy + 1.5, 3.4 if side else 4.2, 3.4)
        paint(out, hi, (f < 1) & (r < 0.96), ramp("171433 241d45"), 0.3 + (y - hy) * 0.1, 3)
        f2 = disc(x, y, fx, hy + 2.6, 3.0 if side else 3.8, 2.3)
        paint(out, hi, (f2 < 1) & (r < 0.94), SKIN, 0.75 - (hy + 2.4 - y) * 0.25, 4)
        for e in (2.0,) if side else (-1.6, 1.6):
            ex, ey = int(np.floor(fx + e - (0.4 if side else 0))), int(np.floor(hy + 2.0))
            out[ey : ey + 2, ex : ex + 1] = [*rgb("1a1230"), 1]
    out_, hi_ = out, hi
    if swing is not None:
        # Klinge: ein Bogen, der hinter ihr ausläuft
        base = {"side": 0.0, "down": np.pi / 2, "up": -np.pi / 2}[way]
        a0 = base - 1.9 + 3.6 * swing
        cx, cy = mx + np.cos(base) * 1.5, by - 2 + np.sin(base) * 1.5
        ang = (np.arctan2(y - cy, x - cx) - a0 + np.pi) % (2 * np.pi) - np.pi
        rr = np.hypot(x - cx, y - cy)
        trail = (
            (ang < 0.1)
            & (ang > -1.5 * min(swing * 2 + 0.2, 1))
            & (rr > 7.5 + (-ang) * 1.6)
            & (rr < 13.2 - (-ang) * 0.9)
        )
        blade = (np.abs(ang) * rr < 1.0) & (rr > 5) & (rr < 13.5)
        paint(out_, hi_, trail, BLADE, 0.95 + ang * 0.6, 3)
        paint(out_, hi_, blade, BLADE, 0.9, 3)
    return finish(out_, hi_)


def finish(out, hi):
    a = out[..., 3] > 0
    return rim(out, EDGE), image(normals(np.where(a, hi, 0), 0.55), np.ones(a.shape)), None


def build():
    """Bilder und Bewegungen"""
    frames, clips = [], {}

    def clip(name, some, **o):
        first = len(frames)
        frames.extend(some)
        clips[name] = {"frames": f"{first}-{len(frames) - 1}", **o}

    for way in ("down", "side", "up"):
        clip(f"idle_{way}", [pose(way, bob=b, wind=0.1) for b in (0, 0, 0.6, 1.0, 1.0, 0.6)], speed=5)
        s = [np.sin(i / 8 * 2 * np.pi) for i in range(8)]
        clip(
            f"run_{way}",
            [
                pose(
                    way,
                    step=v,
                    bob=-abs(np.cos(i / 8 * 2 * np.pi)) * 1.2 + 0.6,
                    lean=1.6 if way == "side" else 0,
                    wind=0.8,
                )
                for i, v in enumerate(s)
            ],
            speed=13,
            events={2: "step", 6: "step"},
        )
        clip(
            f"slash_{way}",
            [
                pose(way, step=0.6, lean=(1.8 if way == "side" else 0), swing=v, wind=0.5)
                for v in (0.12, 0.45, 0.8, 0.98)
            ],
            speed=18,
            once=True,
        )
    clip("roll", [pose("side", roll=i / 6) for i in range(6)], speed=22)
    n = 10
    return tuple(sheet([f[i] for f in frames], n) for i in range(2)) + (None,), clips


def slime(k=1.0, colors="123a3e 1c6a5c 2fa57a 74dba0 d6ffd0", light="5cf0a0"):
    """Schleim: sammelt sich, springt, zerläuft. Bild 0–3 ruht, 4–7 springt. `k` vergrößert ihn"""
    out, body, n = [], ramp(colors), int(24 * k)
    x, y = grid(n, n)
    mx, low = n / 2, n - 3
    for flat, up in ((0.0, 0), (0.4, 0), (0.8, 0), (0.4, 0), (1.6, 0), (-1.6, 4), (-1.0, 6), (1.2, 1)):
        img, hi = np.zeros((n, n, 4)), np.zeros((n, n))
        a, b = (7.6 + flat) * k, (6.6 - flat) * k
        cy = low - b - up * min(k, 1.3)
        r = disc(x, y, mx, cy, a, b)
        shine = disc(x, y, mx - 3 * k, cy - b * 0.45, 2.2 * k, 1.3 * k) < 1
        on = r < 1
        paint(
            img, hi, on, body, np.clip(0.62 - r * 0.32 - (y - cy) / k * 0.035 + shine * 0.5, 0, 0.99), (6 - r * 5) * k
        )
        for e in (-2.4, 2.4):
            ey, ex, w = int(cy + 0.6 * k), int(mx + e * k), max(int(k), 1)
            img[ey : ey + int(2 * k), ex : ex + w] = [*rgb("0c1a24"), 1]
        g = np.zeros((n, n, 4)) + [0, 0, 0, 1]
        g[(disc(x, y, mx, cy + 1.6 * k, 3.2 * k, 2.2 * k) < 1) & on] = [*(rgb(light) * 0.55), 1]
        out.append((rim(img, "07181c"), image(normals(hi, 0.6), np.ones((n, n))), g))
    return tuple(sheet([f[i] for f in out]) for i in range(3))
