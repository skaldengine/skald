"""Gemalte Hintergründe: Wald in mehreren Tiefen, jeder Streifen wiederholt sich waagerecht. Dunst kommt von der Ebene
der Szene, hier liegt nur Form und ein wenig Licht von oben."""

import numpy as np

from brush import curve
from core import blend, cells, fbm, noise, ramp, smooth


def wrap_strokes(w, h, lines):
    """Größte Deckung vieler Striche auf einer Fläche, die sich nach `w` wiederholt. lines: (Punkte, Breiten)"""
    out = np.full((h, w), 40.0, np.float32)
    for pts, widths in lines:
        line = np.array(curve(pts, 8))
        r = np.interp(np.linspace(0, 1, len(line)), np.linspace(0, 1, len(widths)), widths)
        for i in range(len(line) - 1):
            a, b, m = line[i], line[i + 1], max(r[i], r[i + 1]) + 6
            x0, x1 = int(np.floor(min(a[0], b[0]) - m)), int(np.ceil(max(a[0], b[0]) + m))
            y0, y1 = max(int(min(a[1], b[1]) - m), 0), min(int(max(a[1], b[1]) + m) + 1, h)
            if y0 >= y1:
                continue
            xs = np.arange(x0, x1)
            x, y = np.meshgrid(xs + 0.5, np.arange(y0, y1) + 0.5)
            px, py = b - a
            t = np.clip(((x - a[0]) * px + (y - a[1]) * py) / max(px * px + py * py, 1e-6), 0, 1)
            d = np.hypot(x - a[0] - px * t, y - a[1] - py * t) - (r[i] + (r[i + 1] - r[i]) * t)
            part = np.s_[y0:y1, xs % w]
            out[part] = np.minimum(out[part], d)
    return out


def tree(rng, x, base, tall, thick, reach):
    """Stamm mit Ästen als Striche"""
    lean = rng.uniform(-0.12, 0.12) * tall
    crook = rng.uniform(-0.05, 0.05) * tall
    pts = [
        (x - lean * 0.2, base + 10),
        (x + crook, base - tall * 0.35),
        (x + lean * 0.5 - crook, base - tall * 0.7),
        (x + lean, base - tall),
    ]
    out = [(pts, [thick * 1.7, thick, thick * 0.78, thick * 0.5])]
    for k in (-1, 1, -1, 1, 1):
        # Wurzeln
        far = rng.uniform(1.6, 3.6) * thick
        out.append(
            (
                [
                    (x + k * thick * 0.4, base - thick * 1.6),
                    (x + k * far * 0.6, base - thick * 0.3),
                    (x + k * far, base + 6),
                ],
                [thick * 0.55, thick * 0.4, thick * 0.2],
            )
        )
    line = curve(pts, 10)
    for i in range(int(rng.integers(5, 9))):
        t = rng.uniform(0.38, 0.98)
        p = line[int(t * (len(line) - 1))]
        side = 1 if i % 2 else -1
        long = reach * rng.uniform(0.5, 1.0) * (1.25 - t * 0.6)
        up = long * rng.uniform(0.15, 0.6)
        q = (p[0] + side * long, p[1] - up)
        mid = (p[0] + side * long * 0.45, p[1] - up * 0.15)
        w = thick * (1 - t * 0.55) * 0.42
        out.append(([p, mid, q], [w, w * 0.65, 0.5]))
        for j in range(2):
            u = rng.uniform(0.4, 0.8)
            s = (p[0] + side * long * u, p[1] - up * u * 0.6)
            out.append(
                (
                    [
                        s,
                        (s[0] + side * long * 0.15, s[1] - long * 0.12),
                        (s[0] + side * long * 0.3, s[1] - long * rng.uniform(0.1, 0.4)),
                    ],
                    [w * 0.4, w * 0.25, 0.4],
                )
            )
    return out


def crowns(w, h, rng, count, size, low, high, base):
    """Laub: Wolken aus vielen Blättern, deren Rand das Rauschen zerfranst"""
    y, x = np.mgrid[0:h, 0:w] + 0.5
    d = np.full((h, w), 99.0)
    for _ in range(count):
        cx, cy = rng.uniform(0, w), rng.uniform(low, high)
        a, b = size * rng.uniform(0.7, 1.5), size * rng.uniform(0.35, 0.65)
        dx = (x - cx + w / 2) % w - w / 2
        d = np.minimum(d, (np.hypot(dx / a, (y - cy) / b) - 1) * b)
    n = max(int(w / base), 1)
    leaf = fbm(x * n / w, y * n / w, 4, n, 3)
    # Einzelne Blätter am Rand: kleine Zellen, die ganz dazugehören oder gar nicht
    m = max(int(w / 9), 1)
    near, _, ident = cells(x * m / w, y * m / w, m, 6)
    return d + (leaf - 0.5) * size * 0.95 + (ident - 0.5) * 16 + near * 5


def strip(w, h, seed, trees, thick, reach, ground, colors, crown=None, light=0.35, fern=0):
    """Ein Streifen Wald, Zeile 0 oben. ground: Höhe des Bodens am unteren Rand in Punkten"""
    rng = np.random.default_rng(seed)
    y, x = np.mgrid[0:h, 0:w] + 0.5
    lines = []
    for i in range(trees):
        px = (i + rng.uniform(0.2, 0.8)) * w / trees
        t = thick * rng.uniform(0.55, 1.35)
        lines += tree(
            rng, px, h - ground * rng.uniform(0.6, 1.0), h * rng.uniform(0.95, 1.4), t, reach * rng.uniform(0.7, 1.2)
        )
    for i in range(fern):
        px, py = rng.uniform(0, w), h - ground * 0.7
        for k in np.linspace(-1, 1, 7):
            long = reach * rng.uniform(0.35, 0.55)
            lines.append(
                (
                    [
                        (px, py + 6),
                        (px + k * long * 0.45, py - long * (0.75 - abs(k) * 0.3)),
                        (px + k * long, py - long * (0.6 - abs(k) * 0.5)),
                    ],
                    [1.8, 1.5, 0.4],
                )
            )
    d = wrap_strokes(w, h, lines)
    grain = fbm(x / 6, y / 30, 3, max(w // 6, 1), seed) - 0.5
    a = smooth(0.8, -0.8, d + grain * 1.2)
    period = max(w // 64, 1)
    hill = h - ground * (0.75 + 0.7 * (fbm(x / (w / period), y * 0 + seed, 3, period, seed) - 0.3))
    a = np.maximum(a, smooth(-1, 1, y - hill + (noise(x / 3, y * 0, w // 3, 5) - 0.5) * 5))
    rim = smooth(-3.5, -0.5, d) * smooth(0.5, -0.5, d) * 0.22 * smooth(2, -6, y - hill)
    grain = grain * smooth(12, -4, y - hill)
    if crown:
        count, size, low, high = crown
        c = crowns(w, h, rng, count, size, low, high, size * 0.45)
        k = smooth(1.0, -1.0, c)
        a = np.maximum(a, k)
        # Laub: helle Blätter obenauf, innen Schatten
        n = max(w // 16, 1)
        spots = fbm(x * n / w, y * n / w, 3, n, 11) - 0.5
        grain, rim = grain * (1 - k) + spots * 0.9 * k, rim * (1 - k * 0.7) + smooth(-14, -2, c) * k * 0.12
    # Von oben fällt Licht herein, an den Stämmen läuft es als Rand herunter
    v = light * smooth(h, h * 0.1, y) + 0.25 + grain * 0.35 + rim
    v = v + smooth(6, 0, np.abs(y - hill - 2)) * 0.18
    return colors, v, a


def moon(size=512):
    """Mond mit weitem Hof, zum Aufhellen"""
    y, x = (np.mgrid[0:size, 0:size] + 0.5) / size * 2 - 1
    r = np.hypot(x, y)
    disc = smooth(0.305, 0.295, r)
    spots = 1 - 0.22 * smooth(0.45, 0.7, fbm(x * 5 + 9, y * 5 + 3, 4, 0, 8))
    halo = np.exp(-np.maximum(r - 0.28, 0) * 5.5) * 0.42 * smooth(1.0, 0.55, r)
    v = disc * spots + halo * (1 - disc)
    c = np.array([0.80, 0.97, 1.0]) * np.ones(x.shape + (3,))
    return np.dstack([c, np.clip(v, 0, 1)])


FAR = ramp("0f3340 1c5560 2f7f84 5bb0a8")
MID = ramp("0a2230 123c48 1e5c62 3a8a84")
NEAR = ramp("060f1a 0b1f2c 123642 215560")


def main(name):
    return {
        "far": lambda: strip(1280, 480, 4, 17, 5, 60, 70, FAR, (34, 60, -20, 90), 0.6),
        "mid": lambda: strip(1280, 520, 7, 9, 11, 110, 60, MID, (24, 80, -40, 60), 0.5, 6),
        "near": lambda: strip(1536, 640, 12, 5, 24, 190, 50, NEAR, (16, 100, -70, 30), 0.45, 9),
    }[name]()
