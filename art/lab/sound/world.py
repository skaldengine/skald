import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
sys.path.insert(0, os.path.join(ROOT, "art"))
import numpy as np
from noises import noise
from sdf import F, box, elbow, mesh, poly, smax, smin, st
from skraw import Part, write
from build import torch, roller, tavern

TARGET = os.path.join(ROOT, "tests/lab/models")
PASSAGE = [(0, 1.25, 1), (0.2, 1.25, -5), (2.6, 1.2, -11), (4.4, 1.15, -17), (2.6, 1.2, -23), (-0.4, 1.4, -29)]
MIDDLE, HALF = (-1.5, 3.2, -42), (12.5, 9.0, 13.5)
POND = (-3.5, -48.6, 6.6, 5.6)


def ground(x, z):
    p = np.stack([x, 0 * x, z], 1)
    meadow = 0.5 * noise(p, 0.05, 3, seed=3) + 0.12 * noise(p, 0.4, 2, seed=4)
    way = np.exp(-((x / 3.2) ** 2)) + np.exp(-(((x - 9.5) / 6) ** 2) - ((z - 8) / 6) ** 2)
    meadow = meadow * (1 - 0.92 * np.clip(way, 0, 1)) + 0.03 * np.abs(x).clip(0, 30) * st(6, 30, np.abs(x)) * 2.2
    edge = -1.2 + 2.6 * noise(p, 0.09, 3, seed=7) - 0.02 * x * x * 0.4
    t = edge - z
    rough = 1.6 * noise(p, 0.13, 4, seed=8) * st(1, 5, t)
    rock = 7.5 * st(0, 2.6, t) + 5.5 * st(3.2, 6.2, t) + 5.0 * st(6, 24, t) + rough
    return meadow + rock


def hollow(p):
    rough = 0.32 * noise(p, 0.5, 4, 0.55, 11) + 0.10 * noise(p, 2.1, 3, 0.5, 12)
    q = p * np.array([1, 0.86, 1], F)
    passage = poly(q, [(a, b * 0.86, c) for a, b, c in PASSAGE], [1.75, 1.55, 1.5, 1.65, 1.6, 2.1]) + rough
    room = elbow(p, MIDDLE, HALF) + 1.5 * noise(p, 0.16, 4, 0.5, 13) + rough
    niche = elbow(p, (7.5, 1.6, -45), (5, 3.2, 4)) + rough
    shaft = poly(p, [(4.2, 8, -39.5), (5.0, 24, -38)], [1.5, 2.1]) + rough
    h = smin(smin(passage, room, 1.6), smin(niche, shaft, 0.5), 1.0)
    x, y, z = p.T
    e = np.sqrt(((x - POND[0]) / POND[2]) ** 2 + ((z - POND[1]) / POND[3]) ** 2)
    base = 0.05 * noise(p, 0.7, 3, seed=14) + 0.16 * noise(p, 0.22, 2, seed=15) * st(-29, -34, z)
    base = base - 1.15 * st(1.12, 0.62, e) + 1.1 * st(-55, -58, z)
    h = smax(h, base - y, 0.25)
    return smax(h, -pinecone(p), 0.25)


_r = np.random.RandomState(5)
PEAKS = []
for _ in range(34):
    a, r = _r.uniform(0, 6.28), _r.uniform(3.5, 11.5)
    c = np.array([MIDDLE[0] + np.cos(a) * r, 0, MIDDLE[2] + np.sin(a) * r])
    if np.hypot(c[0] + 0.4, c[2] + 34) < 4.5 or np.hypot(c[0] - 4.2, c[2] + 39.5) < 2.5:
        continue
    PEAKS.append((c, _r.uniform(0.25, 0.62), _r.uniform(1.2, 3.6), _r.rand() < 0.4))


def pinecone(p):
    d = np.full(len(p), 9.0, F)
    for c, r, l, bottom in PEAKS:
        q = p - c.astype(F)
        w = np.hypot(q[:, 0], q[:, 2])
        near = w < 2.5
        if not near.any():
            continue
        k = np.sqrt(max(1e-3, 1 - ((c[0] - MIDDLE[0]) / HALF[0]) ** 2 - ((c[2] - MIDDLE[2]) / HALF[2]) ** 2))
        upper = MIDDLE[1] + HALF[1] * k + 0.6
        t = q[near, 1] / (l * 0.55) if bottom else (upper - q[near, 1]) / l
        e = (w[near] - r * (1.35 - t.clip(0, 1.35)) * (1 + 0.15 * noise(p[near], 2.0, 2, seed=16))) * 0.8
        d[near] = np.minimum(d[near], np.maximum(e, (t - 1.3) * l * 0.4))
    return d


def firm(p):
    x, y, z = p.T
    rough = 0.45 * noise(p, 0.35, 5, 0.55, 21)
    h = ground(x, z)
    steep = st(1.0, 4.0, h)
    stage = 0.22 * np.sin(y * 2.3 + 2 * noise(p, 0.12, 2, seed=22)) * steep
    d = (y - h) * (0.92 - 0.42 * steep) + rough * steep + stage
    return smax(d, -hollow(p), 0.35)


def share(P, N, T):
    m, n = P[T].mean(1), N[T].mean(1)
    inside = hollow(m.astype(F)) < 0.55
    deep = inside & (m[:, 2] < 0.8)
    meadow = ~deep & (n[:, 1] > 0.72) & (m[:, 1] < 3.0)
    bottom = deep & (n[:, 1] > 0.75)
    return dict(meadow=meadow, rock=~deep & ~meadow, ground=bottom, cave=deep & ~bottom)


def part(name, mat, P, N, T, colour):
    k, new = np.unique(T, return_inverse=True)
    write(os.path.join(TARGET, "sound_%s.skraw" % name), [Part(mat, P[k], N[k], new.reshape(-1, 3), col=colour[k])])


def landscape():
    P, N, T = mesh(firm, (-46, -2.6, -62), (46, 25, 44), float(os.environ.get("GRID", 0.24)))
    m = P[T].mean(1)
    T = T[(m[:, 1] < 24.6) & (m[:, 1] > -2.3) & (np.abs(m[:, 0]) < 45.8) & (m[:, 2] < 43.8) & (m[:, 2] > -61.8)]
    ao = np.ones(len(P), F)
    for a in (0.35, 0.9, 2.2):
        ao *= 1 - 0.42 * np.clip(1 - firm((P + N * a).astype(F)) / a, 0, 1)
    moss = np.clip(0.5 + 0.9 * noise(P, 0.5, 4, seed=31) + 0.5 * (N[:, 1] - 0.3), 0, 1)
    way = np.exp(-(((P[:, 0] - 0.5 * np.sin(P[:, 2] * 0.25)) / 0.95) ** 2) * (1 + 0.5 * noise(P, 0.8, 3, seed=32)))
    door = np.exp(-(((P[:, 2] - 8) / 0.9) ** 2)) * st(0, 1, P[:, 0]) * st(7.5, 5.8, P[:, 0])
    way = np.clip(np.maximum(way, door), 0, 1)
    outside = (N[:, 1] > 0.6) & (P[:, 1] < 3) & (P[:, 2] > -3)
    mask = np.where(outside, way, moss)
    colour = np.stack([ao, 0 * ao, 0.5 + 0.5 * noise(P, 0.2, 2, seed=33), mask], 1)
    for n, w in share(P, N, T).items():
        part(n, "sound_" + n, P, N, T[w], colour)


def distance():
    a = np.sinh(np.linspace(-3.2, 3.2, 221)) * 38
    x, z = np.meshgrid(a, a - 9, indexing="ij")
    n = len(a)
    h = ground(x.ravel().astype(F), z.ravel().astype(F)).reshape(n, n) - 0.05
    P = np.stack([x, h, z], -1)
    d = np.cross(np.gradient(P, axis=1), np.gradient(P, axis=0))
    N = (d / np.linalg.norm(d, axis=-1, keepdims=True)).reshape(-1, 3)
    P = P.reshape(-1, 3)
    i = (np.arange(n - 1)[:, None] * n + np.arange(n - 1)).ravel()
    T = np.concatenate([np.stack([i, i + 1, i + n], 1), np.stack([i + 1, i + n + 1, i + n], 1)])
    m = P[T]
    inside = ((np.abs(m[..., 0]) < 45.7) & (m[..., 2] < 43.7) & (m[..., 2] > -61.7)).all(1)
    T, even = T[~inside], N[T[~inside], 1].mean(1) > 0.8
    colour = np.stack([np.ones(len(P)), 0 * P[:, 0], 0.5 + 0.5 * noise(P.astype(F), 0.02, 3, seed=33), 0 * P[:, 0]], 1)
    parts = []
    for mat, w in (("sound_meadow", even), ("sound_rock", ~even)):
        k, new = np.unique(T[w], return_inverse=True)
        parts.append(Part(mat, P[k], N[k], new.reshape(-1, 3), col=colour[k]))
    write(os.path.join(TARGET, "sound_distance.skraw"), parts)


if __name__ == "__main__":
    was = sys.argv[1:] or ["landscape", "distance", "tavern", "roller", "torch"]
    for w in was:
        globals()[w]()
