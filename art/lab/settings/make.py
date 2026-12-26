import os, struct, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
sys.path[:0] = [HERE, os.path.join(ROOT, "art")]
import skraw
from shapes import rotate, grid, smooth, tip, ball, cuboid, hoop, together
from paints import every as textures

TARGET = os.path.join(ROOT, "tests", "lab")
rng = np.random.default_rng(5)


def part(textile, g, ao=1.0, mask=0.0, colourful=None):
    p, n, t = g
    c = np.tile(np.array([1, 0, 0.5, 0], float), (len(p), 1))
    c[:, 0], c[:, 3] = ao, mask
    c[:, 2] = 0.5 if colourful is None else colourful
    return skraw.Part(textile, p, n, t, col=c)


def emit(name, *parts):
    skraw.write(os.path.join(TARGET, "models", f"settings_{name}.skraw"), list(parts))


def quarter(name, textile, stones, ao, mask, colourful):
    place = np.array([(g[0][:, 0].mean() > 0) * 2 + (g[0][:, 2].mean() > 0) for g in stones])
    for q in range(4):
        i = np.flatnonzero(place == q)
        je = lambda w: np.concatenate([np.full(len(stones[k][0]), w[k]) for k in i])
        emit(f"{name}{q}", part(textile, together([stones[k] for k in i]), ao, je(mask), je(colourful)))


INSIDE, OUTSIDE, YARD = 4.1, 4.75, 9.6


def yard():
    slabs, moss, colourful = [], [], []
    y = -YARD
    while y < YARD - 0.05:
        deep = min(rng.uniform(0.75, 1.15), YARD - y)
        x = -YARD + rng.uniform(-0.3, 0)
        while x < YARD:
            wide = rng.uniform(0.8, 1.7)
            a, b = max(x, -YARD), min(x + wide, YARD)
            x += wide
            if b - a < 0.12:
                continue
            mx, my = (a + b) / 2, y + deep / 2
            if max(abs(mx), abs(my)) + 0.2 < OUTSIDE - 0.35:
                continue
            h = rng.normal(0, 0.008)
            g = cuboid((0, 0, 0), ((b - a) / 2 - 0.012, 0.14, deep / 2 - 0.012), 0.014, rng, 0.006)
            slabs.append(tip(g, 0, rng.normal(0, 0.25), rng.normal(0, 0.25), (mx, -0.14 + h, my)))
            near = max(0.0, 1 - (YARD - max(abs(mx), abs(my))) / 2.2)
            moss.append(np.clip(rng.uniform(-0.2, 0.5) + near * 0.6, 0, 1))
            colourful.append(rng.uniform(0.1, 0.9))
        y += deep
    quarter("yard", "settings_stone", slabs, 1.0, moss, colourful)
    bottom = cuboid((0, -0.62, 0), (YARD - 0.05, 0.42, YARD - 0.05), 0.03)
    emit("sole", part("settings_stone", bottom, 0.5, 0.6))
    rand = []
    for k in range(2):
        rand += rampart(YARD + 0.32 * (k + 1), 0.36, -0.17 * (k + 1), 0.17, 1.3)
    quarter("stages", "settings_stone", rand, 0.95, [0.55] * len(rand), rng.uniform(0.2, 0.8, len(rand)))


def rampart(a, thick, upper, high, long):
    bl = []
    for s in range(4):
        x = -a
        while x < a - thick - 1e-3:
            l = min(rng.uniform(0.75, 1.25) * long, a - thick - x)
            if a - thick - x - l < 0.3:
                l = a - thick - x
            h = (l / 2 - 0.006, high / 2, thick / 2)
            g = cuboid((x + l / 2, upper - high / 2 + rng.normal(0, 0.003), a - thick / 2), h, 0.016, rng, 0.004)
            bl.append(tip(g, 90 * s))
            x += l
    return bl


def basin():
    wall = rampart(OUTSIDE, OUTSIDE - INSIDE, 0.46, 0.13, 1.5)
    foot = rampart(OUTSIDE - 0.09, OUTSIDE - INSIDE - 0.12, 0.335, 0.46, 1.1)
    w = together(wall + foot)
    ground = []
    for ring in range(1, 13):
        r = ring * 0.46
        n = max(6, int(2 * np.pi * r / 0.44))
        for k in range(n):
            a = 2 * np.pi * (k + ring * 0.37) / n
            x, z = np.cos(a) * r, np.sin(a) * r
            if max(abs(x), abs(z)) > INSIDE + 0.1:
                continue
            q = cuboid((0, 0, 0), (np.pi * r / n - 0.01, 0.05, 0.215), 0.012, rng, 0.003)
            ground.append(tip(q, 90 - np.degrees(a), 0, 0, (x, -0.27 + rng.normal(0, 0.004), z)))
    colour = rng.uniform(0, 1, len(ground))
    quarter("base", "settings_base", ground, 0.9, (colour > 0.62) * 1.0, colour)
    base = cuboid((0, -0.36, 0), (INSIDE + 0.1, 0.05, INSIDE + 0.1), 0.01)
    emit("ground", part("settings_base", base, 0.6, 0.0))
    emit(
        "basin",
        part("settings_stone", w, 1.0, 0.25, rng.uniform(0.2, 0.8, len(w[0]) // 132).repeat(132)),
    )


def plinth():
    p = [(0.0, -0.3), (1.02, -0.3), (1.02, 0.1), (0.98, 0.14), (0.84, 0.16), (0.78, 0.2), (0.76, 0.26), (0.7, 0.3)]
    p += [(0.62, 0.34), (0.58, 0.42), (0.56, 0.9), (0.6, 0.96), (0.68, 1.0), (0.72, 1.04), (0.74, 1.1), (0.72, 1.16)]
    p += [(0.68, 1.18), (0.3, 1.2), (0.0, 1.2)]
    s = rotate(p, 96, edgy=8)
    f = [(0.0, 1.18), (0.34, 1.18), (0.36, 1.2), (0.36, 1.23), (0.33, 1.25), (0.2, 1.27), (0.12, 1.32), (0.085, 1.4)]
    f += [(0.075, 1.5), (0.1, 1.53), (0.11, 1.56), (0.1, 1.59), (0.07, 1.62), (0.0, 1.63)]
    foot = [rotate(f, 48)]
    for k in range(4):
        w = np.linspace(0, np.pi / 2, 28)
        lane = np.stack([np.sin(w) * 1.72, 3.32 - np.cos(w) * 1.72, 0 * w], 1)
        foot.append(tip(pipe(lane, 0.034 + 0.012 * np.cos(np.linspace(0, 7, 28)) ** 2), 45 + 90 * k))
    m = together(foot)
    emit("plinth", part("settings_stone", s, 1.0, 0.12), part("settings_brass", m, 1.0, 0.45))


def pipe(lane, r, n=14):
    t = np.gradient(lane, axis=0)
    t /= np.linalg.norm(t, axis=1, keepdims=True)
    z = np.array([0, 0, 1.0])
    b = np.cross(t, z)
    w = np.linspace(0, 2 * np.pi, n, endpoint=False)
    k = np.cos(w)[None, :, None] * b[:, None] + np.sin(w)[None, :, None] * z
    p = lane[:, None] + k * np.broadcast_to(np.atleast_1d(r), (len(lane),))[:, None, None]
    tr = grid(p, shut_v=True)
    p, k = p.reshape(-1, 3), k.reshape(-1, 3)
    f = np.cross(p[tr[:, 1]] - p[tr[:, 0]], p[tr[:, 2]] - p[tr[:, 0]])
    if (f * k[tr[:, 0]]).sum() < 0:
        tr = tr[:, ::-1]
    return p, k, tr


def rings():
    emit("horizon", part("settings_brass", hoop(1.72, 0.05, 0.17, 0.008, 220), 1.0, 0.35))
    for i, (r, b) in enumerate(((1.52, 0.13), (1.36, 0.11), (1.21, 0.15))):
        g = [hoop(r, b, 0.026, 0.006, 200, notches=180, deep=0.003)]
        for s in (-1, 1):
            z = rotate([(0, -0.07), (0.03, -0.07), (0.034, -0.05), (0.034, 0.05), (0.03, 0.07), (0, 0.07)], 20)
            g.append(tip(z, 0, 0, 90, (s * (r + 0.02), 0, 0)))
        emit(f"ring{i}", part("settings_brass", together(g), 1.0, 0.2 + 0.15 * i))
    k = ball(0.46, 96)
    a = [rotate([(0, -1.2), (0.012, -1.2), (0.012, 1.2), (0, 1.2)], 12)]
    a += [hoop(0.475, 0.03, 0.02, 0.004, 120), tip(hoop(0.475, 0.03, 0.02, 0.004, 120), 0, 90, 0)]
    emit("core", part("settings_glut", k), part("settings_brass", together(a), 1.0, 0.3))


def balls():
    foot = [(0, 0), (0.24, 0), (0.25, 0.015), (0.25, 0.09), (0.235, 0.105), (0.17, 0.12), (0.15, 0.16), (0.15, 0.5)]
    foot += [(0.17, 0.54), (0.21, 0.56), (0.22, 0.58), (0.22, 0.63), (0.205, 0.645), (0.12, 0.65)]
    foot += [(0.1, 0.63), (0, 0.62)]
    s = rotate(foot, 72, edgy=8)
    for i in range(5):
        p, n, t = ball(0.27, 96)
        k = part(f"settings_ball{i}", (p + [0, 0.89, 0], n, t))
        emit(f"ball{i}", part("settings_stone", s, 1.0, 0.1), k)


def bowl():
    p = [(0.0, 0.0), (0.2, 0.0), (0.21, 0.02), (0.2, 0.045), (0.1, 0.08), (0.075, 0.16), (0.09, 0.22), (0.2, 0.28)]
    p += [(0.36, 0.38), (0.44, 0.5), (0.455, 0.53), (0.45, 0.55), (0.43, 0.55), (0.415, 0.52), (0.33, 0.41)]
    p += [(0.18, 0.33), (0.0, 0.31)]
    coal = []
    for _ in range(46):
        a, r = rng.uniform(0, 2 * np.pi), 0.31 * np.sqrt(rng.uniform())
        q = cuboid((0, 0, 0), rng.uniform(0.03, 0.065, 3), 0.012, rng, 0.012)
        about = (np.cos(a) * r, 0.42 + 0.05 * rng.uniform() - r * 0.1, np.sin(a) * r)
        coal.append(tip(q, *rng.uniform(0, 180, 3), about))
    k = together(coal)
    emit("bowl", part("settings_brass", rotate(p, 72), 0.9, 0.8), part("settings_coal", k, 0.8))


def height():
    n, step = 385, 0.75
    a = -(n // 2) * step
    x, z = np.meshgrid(a + np.arange(n) * step, a + np.arange(n) * step, indexing="ij")
    r = np.hypot(x * 0.9, z)
    h = np.zeros((n, n))
    for long, stark in ((95, 6.0), (41, 2.6), (17, 0.9), (7, 0.28), (3.1, 0.09)):
        for _ in range(5):
            w, ph = rng.uniform(0, 2 * np.pi, 2)
            k = 2 * np.pi / long * rng.uniform(0.8, 1.2)
            h += stark / 5**0.5 * np.sin((x * np.cos(w) + z * np.sin(w))* k + ph)
    free = np.clip((r - 13.5) / 26, 0, 1)
    free = free * free * (3 - 2 * free)
    fern = np.clip((r - 40) / 90, 0, 1)
    h = h * (0.05 + free * 0.95) - free * 5.0 - fern * 9.0 - 0.33
    quad = np.maximum(np.abs(x), np.abs(z))
    h = np.where(quad < 10.1, -0.9, h)
    with open(os.path.join(TARGET, "settings.hgt"), "wb") as f:
        f.write(b"SKHF" + struct.pack("<Iff", n, a, step) + h.astype("<f4").tobytes())
    e = np.concatenate([np.arange(-142, -30, 2.0), np.arange(-30, 30, 0.5), np.arange(30, 142.1, 2.0)])
    i = (e - a) / step
    u, v = np.meshgrid(i, i, indexing="ij")
    u0, v0 = np.minimum(u.astype(int), n - 2), np.minimum(v.astype(int), n - 2)
    fu, fv = u - u0, v - v0
    across = lambda s: h[u0, v0 + s] * (1 - fu) + h[u0 + 1, v0 + s] * fu
    y = across(0) * (1 - fv) + across(1) * fv
    px, pz = np.meshgrid(e, e, indexing="ij")
    pos = np.stack([px, y, pz], -1)
    t = grid(pos)[:, ::-1]
    pos = pos.reshape(-1, 3)
    c = np.tile(np.array([1, 0, 0, 0], float), (len(pos), 1))
    way = np.maximum(np.abs(pos[:, 0]), np.abs(pos[:, 2])) - 11.0
    c[:, 1] = np.clip(1 - np.abs(way) / 1.6, 0, 1) * 0.8
    emit("land", skraw.Part("ground", pos, smooth(pos, t), t, col=c))


if __name__ == "__main__":
    for f in (yard, basin, plinth, rings, balls, bowl, height):
        f()
    textures(os.path.join(TARGET, "textures"))
