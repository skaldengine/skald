from shapes import *


def strawsack():
    p, t = cube(40)
    half = np.array([0.5, 0.18, 0.34])
    q = p / (np.abs(p) ** 5).sum(1)[:, None] ** 0.2
    thin = np.sqrt(np.clip(1 - 0.8 * np.maximum(np.abs(q[:, 0]) ** 3, np.abs(q[:, 2]) ** 4), 0.05, 1))
    p = q * half
    p[:, 1] *= thin
    neck = np.exp(-(((p[:, 0] - 0.40) / 0.05) ** 2))
    p[:, 2] *= 1 - 0.72 * neck
    p[:, 1] *= 1 - 0.55 * neck
    near = np.exp(-(((p[:, 0] - 0.40) / 0.22) ** 2))
    n = normals(p, t)
    p = p + n * (np.sin(np.arctan2(p[:, 1], p[:, 2]) * 13 + noise(p, 3, 2) * 2) * 0.012 * near)[:, None]
    p = p + n * (noise(p + 7.3, 7, 3)[:, None] * 0.022 + noise(p + 2.1, 26, 2)[:, None] * 0.004)
    p[:, 1] -= p[:, 1].min()
    patch = np.clip(noise(p + 3.7, 4.0, 3) * 1.5 - 0.3, 0, 1)
    w = np.linspace(0, 2 * np.pi, 25)[:-1]
    cord = []
    for k in range(3):
        x = 0.385 + k * 0.014
        ring = np.abs(p[:, 0] - x) < 0.02
        hy, hz, my = np.ptp(p[ring, 1]) / 2 + 0.004, np.abs(p[ring, 2]).max() + 0.004, p[ring, 1].mean()
        cord.append(np.stack([0 * w + x, my + hy * np.sin(w), hz * np.cos(w)], 1))
    return [part("physics_sack", p, t, None, None, 0.5, patch)] + [hoop(s, 0.0075) for s in cord]


def hoop(middle, r, n=7):
    m, a = len(middle), np.arange(n) / n * 2 * np.pi
    core = middle.mean(0)
    off = middle - core
    off /= np.linalg.norm(off, axis=1)[:, None]
    across = np.array([1.0, 0, 0])
    way = np.cos(a)[None, :, None] * off[:, None] + np.sin(a)[None, :, None] * across
    p = (middle[:, None] + r * way).reshape(-1, 3)
    i, j = np.meshgrid(np.arange(m), np.arange(n), indexing="ij")
    q = lambda x, y: ((x % m) * n + y % n).ravel()
    t = np.concatenate(
        [np.stack([q(i, j), q(i + 1, j), q(i + 1, j + 1)], 1), np.stack([q(i, j), q(i + 1, j + 1), q(i, j + 1)], 1)]
    )
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    ring = middle[(t[:, 0] // n)]
    if (f * (p[t[:, 0]] - ring)).sum() < 0:
        t = t[:, ::-1]
    return part(ROPE, p, t)


def leatherball():
    p, t = cube(34)
    p = p / np.linalg.norm(p, axis=1)[:, None]
    long = np.arctan2(p[:, 2], p[:, 0])
    seam = np.abs(((long / (2 * np.pi) * 12) % 1) - 0.5) * 2
    deep = np.clip((seam - 0.86) / 0.14, 0, 1) * np.clip((0.97 - np.abs(p[:, 1])) / 0.1, 0, 1)
    r = 0.30 - deep * 0.007 + noise(p * 2.0, 2.2, 3) * 0.006
    lane = np.floor(long / (2 * np.pi) * 12) % 2
    return [part("physics_leather", p * r[:, None], t, None, None, 0.35 + 0.3 * lane, deep)]
