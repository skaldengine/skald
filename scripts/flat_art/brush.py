"""Gemalte Bilder aus Formen: Jede Form ist ein Abstand zu ihrem Rand in Punkten, innen negativ. Daraus entstehen
glatte Kanten, eine Wölbung für die Normalen und Licht am Rand."""

import numpy as np

from core import fbm, noise, normals, rgb, smooth


def circle(x, y, cx, cy, r):
    return np.hypot(x - cx, y - cy) - r


def oval(x, y, cx, cy, a, b, turn=0.0):
    c, s = np.cos(turn), np.sin(turn)
    u, v = (x - cx) * c + (y - cy) * s, (y - cy) * c - (x - cx) * s
    k = np.hypot(u / a, v / b)
    g = np.hypot(u / a**2, v / b**2)
    return k * (k - 1) / np.maximum(g, 1e-6)


def limb(x, y, p, q, r0, r1):
    """Glied von p nach q, an den Enden so dick"""
    px, py = q[0] - p[0], q[1] - p[1]
    t = np.clip(((x - p[0]) * px + (y - p[1]) * py) / max(px * px + py * py, 1e-6), 0, 1)
    return np.hypot(x - p[0] - px * t, y - p[1] - py * t) - (r0 + (r1 - r0) * t)


def curve(pts, n=14):
    """Punkte einer glatten Linie durch alle Stützen (Catmull-Rom)"""
    p = [np.array(q, float) for q in pts]
    p = [2 * p[0] - p[1], *p, 2 * p[-1] - p[-2]]
    out = []
    for i in range(1, len(p) - 2):
        a, b, c, d = p[i - 1 : i + 3]
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(
                0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3)
            )
    return out + [p[-2]]


def stroke(x, y, pts, widths, n=14):
    """Pinselstrich durch Punkte. `widths`: halbe Breite an gleichmäßig verteilten Stellen"""
    line = curve(pts, n)
    w = np.interp(np.linspace(0, 1, len(line)), np.linspace(0, 1, len(widths)), widths)
    # Erst grob, dann genau nur dort, wo der Strich überhaupt hinkommt
    near = np.full(np.shape(x), 60.0, np.float32)
    k = 8
    rough_ = np.min(
        [
            limb(x[k // 2 :: k, k // 2 :: k], y[k // 2 :: k, k // 2 :: k], line[i], line[i + 1], w[i], w[i + 1])
            for i in range(len(line) - 1)
        ],
        0,
    )
    on = np.repeat(np.repeat(rough_ < 16, k, 0), k, 1)[: x.shape[0], : x.shape[1]]
    on = np.pad(on, ((0, x.shape[0] - on.shape[0]), (0, x.shape[1] - on.shape[1])), mode="edge")
    px, py = x[on], y[on]
    if px.size:
        near[on] = np.min([limb(px, py, line[i], line[i + 1], w[i], w[i + 1]) for i in range(len(line) - 1)], 0)
    return near


def area(x, y, pts, n=0):
    """Vieleck, mit `n` durch glatte Linien verbunden und geschlossen"""
    p = [np.array(q, float) for q in pts]
    if n:
        k = len(p)
        ring = [p[(i + j) % k] for i in range(k) for j in (0,)]
        line = curve([ring[-1], *ring, ring[0], ring[1]], n)
        p = line[n : -n - 1]
    best, inside = np.full(np.shape(x), 1e18), np.zeros(np.shape(x), bool)
    for i in range(len(p)):
        a, b = p[i], p[(i + 1) % len(p)]
        ex, ey = b[0] - a[0], b[1] - a[1]
        t = np.clip(((x - a[0]) * ex + (y - a[1]) * ey) / max(ex * ex + ey * ey, 1e-9), 0, 1)
        best = np.minimum(best, (x - a[0] - ex * t) ** 2 + (y - a[1] - ey * t) ** 2)
        if ey != 0:
            hit = (a[1] > y) != (b[1] > y)
            inside ^= hit & (x < (b[0] - a[0]) * (y - a[1]) / ey + a[0])
    return np.where(inside, -1, 1) * np.sqrt(best)


def melt(a, b, k):
    """Zwei Formen weich verbinden"""
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b + (a - b) * h - k * h * (1 - h)


def rough(x, y, d, by, size, seed=0):
    """Rand unruhig wie gemalt"""
    return d + (fbm(x / size, y / size, 3, 0, seed) - 0.5) * 2 * by


class Sheet:
    """Leinwand in `ss`-facher Größe. Farben sind die des Bildschirms, 0 bis 1"""

    def __init__(self, w, h, ss=3):
        self.w, self.h, self.ss = w, h, ss
        y, x = np.mgrid[0 : h * ss, 0 : w * ss]
        self.x, self.y = ((x + 0.5) / ss).astype(np.float32), ((y + 0.5) / ss).astype(np.float32)
        self.color = np.zeros((h * ss, w * ss, 3))
        self.alpha = np.zeros((h * ss, w * ss))
        self.high = np.zeros((h * ss, w * ss))
        self.light = np.zeros((h * ss, w * ss, 3))

    def lay(
        self,
        d,
        color,
        bulge=6.0,
        height=0.0,
        rim=None,
        rim_width=2.5,
        soft=0.35,
        alpha=1.0,
        glow=0.0,
        dry=0.10,
        seed=0,
        flat=False,
    ):
        """Form auftragen. `color`: ein Ton oder zwei von oben nach unten, `bulge`: Wölbung in Punkten, `rim`: Farbe
        am oberen Rand, `dry`: Unruhe des Pinsels"""
        a = smooth(soft, -soft, d) * alpha
        if a.max() <= 0:
            return self
        c = self.tone(color, d)
        if dry:
            streak = fbm(self.x / 9 + self.y / 40, self.y / 14, 3, 0, seed) - 0.5
            c = c * (1 + streak[..., None] * 2 * dry)
        if rim is not None:
            up = np.gradient(d, axis=0) * self.ss
            edge = smooth(-rim_width, 0, d) * smooth(-0.1, -0.9, up)
            c = c + (rgb(rim) - c) * edge[..., None]
        k = a[..., None]
        self.color = self.color * (1 - k) + c * k
        self.light = self.light * (1 - k) + c * glow * k
        t = np.clip(-d / bulge, 0, 1)
        dome = np.sqrt(1 - (1 - t) ** 2) * bulge
        self.high = self.high * (1 - a) + (height + (0 if flat else dome)) * a
        self.alpha = self.alpha + a * (1 - self.alpha)
        return self

    def tone(self, color, d):
        if isinstance(color, str):
            both = [rgb(c) for c in color.split()]
        else:
            both = [np.asarray(color, float)]
        if len(both) == 1:
            return np.zeros(d.shape + (3,)) + both[0]
        inside = d < 0.5
        ys = self.y[inside]
        lo, hi = (ys.min(), ys.max()) if ys.size else (0, 1)
        t = np.clip((self.y - lo) / max(hi - lo, 1e-6), 0, 1) * (len(both) - 1)
        i = np.clip(t.astype(int), 0, len(both) - 2)
        f = (t - i)[..., None]
        both = np.array(both)
        return both[i] * (1 - f) + both[i + 1] * f

    def tint(self, color, amount):
        """Alles Gemalte einfärben, `amount` ist ein Feld von 0 bis 1"""
        k = np.clip(amount, 0, 1)[..., None]
        self.color = self.color + (rgb(color) - self.color) * k
        return self

    def small(self, v):
        s = self.ss
        return v.reshape(self.h, s, self.w, s, *v.shape[2:]).mean((1, 3))

    def out(self, strength=1.0, detail=0.0):
        """Farbe, Normalen und Leuchten, jedes als Bild mit vier Kanälen. Leuchten fehlt, wenn nichts leuchtet"""
        a = self.small(self.alpha)
        # Nach außen fortgesetzt, damit an den Kanten nichts Schwarzes hineinläuft
        c = self.small(self.color * self.alpha[..., None]) / np.maximum(a, 1e-4)[..., None]
        high = self.small(self.high)
        if detail:
            high = (
                high
                + (noise(self.x[:: self.ss, :: self.ss] / 2.2, self.y[:: self.ss, :: self.ss] / 3.1) - 0.5) * detail
            )
        n = normals(high, strength)
        n = np.dstack([n * a[..., None] + np.array([0.5, 0.5, 1.0]) * (1 - a[..., None]), np.ones(a.shape)])
        g = self.small(self.light * self.alpha[..., None])
        light = np.dstack([g, np.ones(a.shape)]) if g.max() > 0.01 else None
        return np.dstack([np.clip(c, 0, 1), a]), n, light
