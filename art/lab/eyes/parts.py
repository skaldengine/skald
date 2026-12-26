import os, sys
import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
sys.path.insert(0, os.path.join(ROOT, "art"))
import skraw

TARGET = os.path.join(ROOT, "tests", "lab")
SIDES = {"+x": (0, 1), "-x": (0, -1), "+y": (1, 1), "-y": (1, -1), "+z": (2, 1), "-z": (2, -1)}


def casing(mat, a, b, without=()):
    a, b = np.array(a, float), np.array(b, float)
    pos, nrm, uv, tris = [], [], [], []
    for name, (k, s) in SIDES.items():
        if name in without:
            continue
        u, v = [i for i in range(3) if i != k]
        if k == 0:
            u, v = 2, 1
        n = np.zeros(3)
        n[k] = s
        corners = []
        for p, q in ((0, 0), (1, 0), (1, 1), (0, 1)):
            e = np.zeros(3)
            e[k] = b[k] if s > 0 else a[k]
            e[u] = (a, b)[p][u]
            e[v] = (a, b)[q][v]
            corners.append(e)
        o = len(pos)
        t = [[0, 1, 2], [0, 2, 3]]
        if np.dot(np.cross(corners[1] - corners[0], corners[2] - corners[0]), n) < 0:
            t = [[0, 2, 1], [0, 3, 2]]
        pos += corners
        nrm += [n] * 4
        uv += [(e[u], e[v]) for e in corners]
        tris += [[o + i for i in d] for d in t]
    return skraw.Part(mat, pos, nrm, tris, uv)


def model(name, *parts):
    skraw.write(os.path.join(TARGET, "models", f"eyes_{name}.skraw"), list(parts))


def noises(n, fields, chance):
    k = np.hypot(*np.meshgrid(np.fft.fftfreq(n, 1 / n), np.fft.fftfreq(n, 1 / n)))
    h = np.zeros((n, n))
    for f, w in fields:
        band = np.exp(-((np.log(np.maximum(k, 1e-3) / f) / 0.5) ** 2)) * (k > 0)
        t = np.fft.ifft2(np.fft.fft2(chance.standard_normal((n, n))) * band).real
        h += w * t / t.std()
    h -= h.min()
    return h / h.max()


def texture(name, colour, height, rough):
    n = len(height)
    d = [np.roll(height, -1, k) - np.roll(height, 1, k) for k in (1, 0)]
    nor = np.dstack([-d[0] * n * 0.012, -d[1] * n * 0.012, np.ones((n, n))])
    nor /= np.linalg.norm(nor, axis=2)[..., None]
    orm = np.dstack([np.ones((n, n)), rough, np.zeros((n, n))])
    for art, picture in dict(base=colour, norm=nor * 0.5 + 0.5, orm=orm, height=height).items():
        picture = (np.clip(picture, 0, 1) * 255 + 0.5).astype(np.uint8)
        Image.fromarray(picture).save(os.path.join(TARGET, "textures", f"eyes_{name}_{art}.png"))


def main():
    model("plate", casing("eyes_stone", (-1, 0, -1), (1, 0.12, 1)))
    model("wall", casing("eyes_plaster", (-2, 0, -0.12), (2, 3, 0.12)))
    model("chest", casing("eyes_stone", (-0.6, 0, -0.45), (0.6, 0.9, 0.45), without=("+z",)))
    rods = [casing("eyes_wire", (x, 0.1, -0.002), (x + 0.004, 2.2, 0.002)) for x in np.arange(-1, 1, 0.05)]
    model("wires", casing("eyes_stone", (-1.1, -0.6, -0.12), (1.1, 0.12, 0.12)), *rods)
    foot = casing("eyes_stone", (-0.25, -0.6, -0.25), (0.25, 0.42, 0.25))
    model("lamp", foot, casing("eyes_burnt", (-0.7, 0.4, -0.7), (0.7, 1.8, 0.7)))
    z = np.random.default_rng(5)
    os.makedirs(os.path.join(TARGET, "textures"), exist_ok=True)
    h = noises(512, ((5, 0.8), (18, 0.7), (60, 0.5)), z)
    y, x = np.mgrid[0:512, 0:512] / 512 - 0.5
    patch = np.exp(-((x + 0.1) ** 2 + (y - 0.05) ** 2) * 26) + 0.6 * np.exp(-((x - 0.28) ** 2 + (y + 0.27) ** 2) * 70)
    clay = 0.62 + 0.12 * h - 0.34 * patch
    texture("plaster", np.dstack([clay, clay * 0.93, clay * 0.82]), h, 0.75 + 0.2 * h)
    h = noises(512, ((4, 1.0), (12, 0.7), (40, 0.5), (110, 0.35)), z)
    clay = 0.40 + 0.16 * h
    texture("stone", np.dstack([clay, clay * 0.98, clay * 0.94]), h, 0.7 + 0.25 * h)


main()
