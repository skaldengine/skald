import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make import TARGET, Part, cuboid, st, write  # noqa: E402


def place(t, a):
    long = 4.3 * (t - 0.5)
    wide = 0.93 * np.sqrt(np.clip(1 - np.abs(2 * t - 1) ** 5, 0, 1)) * (1 + 0.05 * np.sin(t * 9.5 - 0.6))
    hood = (0.50 + 0.16 * st(0.0, 0.7, t)) * np.sqrt(np.clip(1 - np.abs(2 * t - 1) ** 7, 0, 1))
    roof = 0.50 * st(0.26, 0.52, t) * st(0.99, 0.62, t)
    c, s = np.cos(a), np.sin(a)
    x = wide * np.sign(c) * np.abs(c) ** 0.72
    dome = np.exp(-((np.abs(x) / 0.66) ** 5))
    upper = (hood + roof * dome) * np.abs(s) ** 0.62
    bottom = 0.20 * np.abs(s) ** 0.62
    y = np.where(s >= 0, 0.38 + upper, 0.38 - bottom)
    fold = np.exp(-(((y - 0.66) / 0.085) ** 2)) * st(0.35, 0.8, np.abs(x)) * st(0.08, 0.2, t) * st(0.94, 0.8, t)
    x = x * (1 - 0.034 * fold)
    return np.stack([x, y, long], -1)


def form():
    n, m = 260, 360
    t = 0.5 - 0.5 * np.cos(np.linspace(0.012, np.pi - 0.012, n))
    a = np.linspace(0, 2 * np.pi, m)
    tt, aa = np.meshgrid(t, a, indexing="ij")
    p = place(tt, aa)
    e = 2e-4
    nrm = np.cross(place(tt, aa + e) - place(tt, aa - e), place(tt + e, aa) - place(tt - e, aa))
    long = np.linalg.norm(nrm, axis=-1, keepdims=True)
    nrm = np.where(long > 1e-12, nrm / np.maximum(long, 1e-12), [0, 1, 0])
    outside = np.sum(nrm * (p - [0, 0.45, 0]), -1, keepdims=True)
    nrm = np.where(np.median(outside) < 0, -nrm, nrm)
    i = np.arange(n * m).reshape(n, m)
    q = np.stack([i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]], -1).reshape(-1, 4)
    tris = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    p, nrm = p.reshape(-1, 3), nrm.reshape(-1, 3)
    f = np.cross(p[tris[:, 1]] - p[tris[:, 0]], p[tris[:, 2]] - p[tris[:, 0]])
    if np.median(np.sum(f * nrm[tris[:, 0]], -1)) < 0:
        tris = tris[:, ::-1]
    col = np.tile([1.0, 0.0, 0.5, 0.0], (len(p), 1))
    uv = np.stack([p[:, 2] / 4.3 + 0.5, p[:, 1] / 1.3], -1)
    s, st_ = cuboid(3)
    s = s * [0.62, 0.11, 1.5] + [0, 0.11, 0]
    sn = np.repeat(np.repeat(np.eye(3), 2, 0) * np.tile([[-1], [1]], (3, 1)), 9, 0)
    sc = np.tile([1.0, 0.0, 0.5, 0.0], (len(s), 1))
    write(
        os.path.join(TARGET, "models", "surfaces_form.skraw"),
        [Part("surfaces_lacquer_red", p, nrm, tris, uv=uv, col=col), Part("surfaces_plinth", s, sn, st_, col=sc)],
    )


def casing(middle, half):
    p, t = cuboid(2)
    n = np.repeat(np.repeat(np.eye(3), 2, 0) * np.tile([[-1], [1]], (3, 1)), 4, 0)
    return p * half + middle, n, t


def mesh(crates, mat):
    down, p, n, t = 0, [], [], []
    for a, b, c in crates:
        p.append(a), n.append(b), t.append(c + down)
        down += len(a)
    p = np.concatenate(p)
    return Part(mat, p, np.concatenate(n), np.concatenate(t), col=np.tile([1.0, 0.0, 0.5, 0.0], (len(p), 1)))


def hall():
    concrete = [casing([0, 2.1, -7.2], [13, 2.3, 0.2]), casing([0, 4.5, -4.6], [13, 0.14, 2.8])]
    concrete += [casing([x, 2.1, -2.1], [0.16, 2.3, 0.16]) for x in np.arange(-12, 12.1, 4)]
    light = [casing([x, 4.33, z], [1.5, 0.02, 0.07]) for x in np.arange(-10, 10.1, 4) for z in (-3.2, -5.4)]
    write(os.path.join(TARGET, "models", "surfaces_hall.skraw"), [mesh(concrete, "surfaces_concrete")])
    write(os.path.join(TARGET, "models", "surfaces_light.skraw"), [mesh(light, "surfaces_light")])
    a = np.linspace(-60, 60, 61)
    x, z = np.meshgrid(a, a, indexing="ij")
    p = np.stack([x, 0 * x, z], -1).reshape(-1, 3)
    i = np.arange(61 * 61).reshape(61, 61)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    ground = Part(
        "surfaces_square",
        p,
        np.tile([0.0, 1.0, 0.0], (len(p), 1)),
        np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]]),
        col=np.tile([1.0, 0.0, 0.5, 0.0], (len(p), 1)),
    )
    write(os.path.join(TARGET, "models", "surfaces_square.skraw"), [ground])


if __name__ == "__main__":
    form()
    hall()
