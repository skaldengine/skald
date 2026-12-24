"""Pixelwesen der Tiefe: Krabbler, Fledermaus und der Wächter, dazu die Welle, die er schlägt."""

import numpy as np

import cave
from core import fbm, grid, image, noise, normals, pick, ramp, rim, sheet

SHELL = ramp("170f2b 34204f 5c3a78 8d5fa3 c79ad0")
HIDE = ramp("12132b 24284f 3d4478 6470a6 9fb0d6")
STONE = ramp("120e1f 1f1b36 302d52 494a74 6d7299 9aa3bd")
EMBER = ramp("7a2412 d2551c f79a34 ffd873 fff6cf")
EDGE = "0b0a1c"


class Clay:
    """Farbe, Höhe und Leuchten eines Bilds, aus Ovalen und Strichen aufgebaut"""

    def __init__(self, w, h):
        self.x, self.y = grid(w, h)
        self.color, self.glow = np.zeros((h, w, 4)), np.zeros((h, w, 4))
        self.height = np.zeros((h, w))

    def oval(self, cx, cy, rx, ry, colors, light=0.6, rough=0.0, seed=0, turn=0.0):
        c, s = np.cos(turn), np.sin(turn)
        u, v = self.x - cx, self.y - cy
        a, b = (u * c + v * s) / rx, (v * c - u * s) / ry
        r = a * a + b * b
        on = r < 1
        tone = light - (u / rx) * 0.12 - (v / ry) * 0.24 - (r > 0.72) * 0.1
        if rough:
            tone = tone + (fbm(self.x / 3, self.y / 3, 3, 0, seed) - 0.5) * rough
        self.color[on] = np.dstack([pick(colors, tone), np.ones_like(r)])[on]
        self.height = np.where(on, np.sqrt(np.clip(1 - r, 0, 1)) * min(rx, ry), self.height)
        return on

    def line(self, p, q, wide, color):
        (ax, ay), (bx, by) = p, q
        dx, dy = bx - ax, by - ay
        t = np.clip(((self.x - ax) * dx + (self.y - ay) * dy) / max(dx * dx + dy * dy, 1e-9), 0, 1)
        on = np.hypot(self.x - ax - dx * t, self.y - ay - dy * t) < wide
        self.color[on] = [*color, 1]
        self.height = np.where(on, wide, self.height)

    def shine(self, on, color, power=1.0):
        on = on & (self.color[..., 3] > 0)
        self.color[on] = [*color, 1]
        self.glow[on] = [*(np.asarray(color) * power), 1]

    def spot(self, cx, cy, r, color, power=1.0):
        self.shine(np.hypot(self.x - cx, self.y - cy) < r, color, power)

    def done(self):
        return rim(self.color, EDGE), image(normals(self.height, 0.8), 1.0), self.glow


def crawler(p):
    """Buckliger Käfer, 26 × 18, schaut nach rechts. p: Phase des Schritts 0 bis 1"""
    c = Clay(26, 18)
    for i, x in enumerate((8, 12, 16)):
        a = np.sin((p + i / 3) * 2 * np.pi)
        lift = max(0, np.cos((p + i / 3) * 2 * np.pi)) * 1.6
        c.line((x, 12), (x + a * 2.2 - 0.6, 16.4 - lift), 0.85, SHELL[1])
    bob = abs(np.sin(p * 2 * np.pi)) * 0.7
    c.oval(20, 11.6 - bob, 3.6, 3.3, SHELL, 0.42)
    c.oval(12, 9.2 - bob, 8.6, 6.6, SHELL, 0.62, 0.25, 3)
    ridge = np.abs(np.hypot(c.x - 12, (c.y - 14 + bob) * 1.1) % 3.4 - 1.7) < 0.45
    dark = ridge & (np.hypot((c.x - 12) / 8, (c.y - 9.2 + bob) / 6) < 1)
    c.color[dark, :3] = SHELL[1]
    c.line((8, 4 - bob), (6.4, 1.6 - bob), 0.8, SHELL[4])
    c.line((13, 3 - bob), (12.4, 0.9 - bob), 0.8, SHELL[4])
    c.spot(21.6, 11 - bob, 1.15, EMBER[3])
    return c.done()


def bat(p):
    """Fledermaus, 30 × 24. p: Flügelschlag 0 bis 1"""
    c = Clay(30, 24)
    up = np.cos(p * 2 * np.pi)
    y = 12 - up * 1.4
    for s in (-1, 1):
        elbow, tip = (15 + s * 7, y - 2 - up * 5), (15 + s * 13, y + 2 - up * 7.5)
        for t in np.linspace(0, 1, 9):
            # Haut zwischen Arm und Leib
            a = np.array([15 + s * 2, y]) * (1 - t) + np.array(elbow) * t
            c.line(tuple(a), (a[0] + s * 0.4, y + 3.6 - t * 1.2), 0.75, HIDE[1])
            b = np.array(elbow) * (1 - t) + np.array(tip) * t
            c.line(tuple(b), (b[0] - s * 1.2, b[1] + 4.4 * (1 - t) + 0.8), 0.7, HIDE[1])
        c.line((15 + s * 2, y), elbow, 0.8, HIDE[3])
        c.line(elbow, tip, 0.75, HIDE[3])
        c.line((15 + s * 2.4, y - 3), (15 + s * 3.4, y - 6), 1.0, HIDE[2])
    c.oval(15, y, 4.4, 4.6, HIDE, 0.55, 0.2, 5)
    c.spot(13.4, y - 0.8, 0.9, EMBER[2])
    c.spot(16.8, y - 0.8, 0.9, EMBER[2])
    return c.done()


def warden(bob=0.0, lean=0.0, fists=((0, 0), (0, 0)), feet=((0, 0), (0, 0)), eye=1.0):
    """Wächter aus Stein, 80 × 72, schaut nach rechts. fists und feet: Abstand von der Ruhestelle, hinten und vorn"""
    c = Clay(80, 72)
    low = 70
    cx, cy = 39 + lean, 36 + bob

    def fist(k):
        (fx, fy), side = fists[k], (-1, 1)[k]
        sx, sy, hx, hy = cx + side * 15, cy - 8, 39 + side * 24 + fx, 52 + fy
        for t in np.linspace(0.1, 0.8, 4):
            c.oval(sx + (hx - sx) * t, sy + (hy - sy) * t, 5.2, 5.2, STONE, 0.5 if k else 0.34, 0.3, 11 + k)
        c.oval(hx, hy, 10.5, 9.5, STONE, 0.66 if k else 0.44, 0.5, 21 + k)
        for i in (-1, 0, 1):
            c.line((hx + i * 5, hy + 4), (hx + i * 5, hy + 8), 0.7, STONE[0])

    def foot(k):
        (fx, fy), side = feet[k], (-1, 1)[k]
        x, y = 39 + side * 9 + fx, low - 6 - fy
        c.oval((x + cx + side * 7) / 2, (y + cy + 14) / 2, 6.5, 8, STONE, 0.42, 0.3, 31 + k)
        c.oval(x + 2, y, 9.5, 6, STONE, 0.55 if k else 0.4, 0.4, 33 + k)

    fist(0)
    foot(0)
    foot(1)
    body = c.oval(cx, cy, 21, 22, STONE, 0.62, 0.5, 7)
    # Risse, in denen es glüht
    crack = np.abs(noise(c.x / 9 - lean / 9, (c.y - bob) / 9, 0, 17) - 0.5) < 0.022
    c.shine(crack & body & (np.hypot((c.x - cx) / 17, (c.y - cy - 2) / 18) < 1), EMBER[2], 0.4 + 0.5 * eye)
    # Kopf unter einer Haube aus Moos
    hx, hy = cx + 8 + lean * 0.4, cy - 19
    c.oval(hx, hy, 11, 10, STONE, 0.64, 0.4, 9)
    c.oval(hx + 3.2, hy + 1.4, 6.6, 5.8, ramp("0b0918 0d0b1e"), 0.5)
    c.spot(hx + 1.4, hy + 0.8, 1.5, EMBER[3 if eye > 0.5 else 0], eye)
    c.spot(hx + 6.4, hy + 0.8, 1.5, EMBER[3 if eye > 0.5 else 0], eye)
    on = c.color[..., 3] > 0
    top = on & ~np.vstack([np.zeros((3, 80), bool), on[:-3]]) & (noise(c.x / 3, c.y / 3, 0, 5) > 0.42)
    green = ramp("0f3b3d 17594f 2b7d5c 57a869 9fd486")
    c.color[top] = np.dstack([pick(green, 0.35 + 0.6 * noise(c.x, c.y, 0, 6)), on])[top]
    fist(1)
    return c.done()


def warden_poses():
    f, clips = [], {}

    def put(name, frames, **more):
        clips[name] = {"frames": f"{len(f)}-{len(f) + len(frames) - 1}" if len(frames) > 1 else f"{len(f)}", **more}
        f.extend(frames)

    put("idle", [warden(b, fists=((0, b), (0, b * 0.6))) for b in (0, 0.6, 1.2, 0.6)], speed=4)
    walk = []
    for i in range(6):
        a = i / 6 * 2 * np.pi
        s, k = np.sin(a), np.cos(a)
        step = ((k * 6, max(0, -s) * 5), (-k * 6, max(0, s) * 5))
        walk.append(warden(-abs(k) * 1.6 + 1, 2, ((-k * 4, -abs(k)), (k * 4, -abs(k))), step))
    put("walk", walk, speed=7)
    put("raise", [warden(0, -4, ((6, -32), (-6, -34))), warden(-1, -5, ((8, -40), (-9, -42)))], speed=5, once=True)
    down = [warden(5, 6, ((12, 7), (3, 8)), ((-3, 0), (3, 0))), warden(4, 5, ((12, 8), (3, 9)))]
    put("slam", down, speed=6, once=True)
    put("jump", [warden(-3, 2, ((-2, -12), (3, -12)), ((-2, 5), (2, 7)))])
    put("tired", [warden(7 + b, 5, ((6, 8), (0, 9)), eye=0.45) for b in (0, 1)], speed=3)
    put("fallen", [warden(16, 9, ((2, 8), (4, 9)), ((-6, -2), (6, -2)), eye=0.0)])
    return f, clips


def wave(i, w=26, h=24):
    """Stoß, der über den Boden läuft"""
    x, y = grid(w, h)
    up = h - y
    top = 17 * np.exp(-(((x - 15) / 5.5) ** 2)) + 3 + (noise(x / 2.2 + i * 3, x * 0, 0, 4) - 0.5) * 7
    on = (up < top) & (x > 1.5) & (x < w - 1.5)
    v = 1.05 - up / np.maximum(top, 1) * 0.75 + (noise(x / 2, y / 2 + i * 2, 0, 9) - 0.5) * 0.4
    col = pick(EMBER, v)
    return image(col, on), None, image(col * 0.9, on)


def write(out):
    """Alle nach `out` schreiben"""

    def strip(name, f, head, speed):
        three = [None if f[0][i] is None else sheet([p[i] for p in f]) for i in range(3)]
        cave.put(out, name, three, f'{head}\n[clip.idle]\nframes = "0-{len(f) - 1}"\nspeed = {speed}')

    strip("crawler", [crawler(i / 6) for i in range(6)], "cell = [26, 18]", 10)
    strip("bat", [bat(i / 6) for i in range(6)], "cell = [30, 24]\nfoot = [15, 17]", 12)
    strip("wave", [wave(i) for i in range(3)], "cell = [26, 24]", 12)
    f, clips = warden_poses()
    sheets = [sheet([p[i] for p in f], 6) for i in range(3)]
    cave.put(out, "warden", sheets, "cell = [80, 72]\nfoot = [39, 71]\n" + cave.clip_text(clips))
