import os, sys, time
import numpy as np
from numba import njit
from scipy.spatial import cKDTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from torso import body

TARGET = "cache/faces/robe.npz"
CORNER, REACH = np.array([-0.6, -0.02, -0.6]), 0.01


def grid():
    ax = [np.arange(a, b, REACH) for a, b in ((-0.6, 0.6), (-0.02, 1.7), (-0.6, 0.6))]
    return np.stack(np.meshgrid(*ax, indexing="ij"), -1)


def thereover(D, g, p):
    d, _ = cKDTree(p.reshape(-1, 3)).query(g.reshape(-1, 3), distance_upper_bound=0.08, workers=4)
    return np.minimum(D, np.minimum(d, 0.08).reshape(D.shape))


@njit(cache=True)
def depth(D, x, y, z):
    a, b, c = (x + 0.6) / REACH, (y + 0.02) / REACH, (z + 0.6) / REACH
    i = min(max(int(a), 0), D.shape[0] - 2)
    j = min(max(int(b), 0), D.shape[1] - 2)
    k = min(max(int(c), 0), D.shape[2] - 2)
    a, b, c = a - i, b - j, c - k
    e = (D[i, j, k] * (1 - a) + D[i + 1, j, k] * a) * (1 - b) + (D[i, j + 1, k] * (1 - a) + D[i + 1, j + 1, k] * a) * b
    l = k + 1
    f = (D[i, j, l] * (1 - a) + D[i + 1, j, l] * a) * (1 - b) + (D[i, j + 1, l] * (1 - a) + D[i + 1, j + 1, l] * a) * b
    return e * (1 - c) + f * c


@njit(cache=True)
def train(p, w, r, a, s, b, t, calm, soft):
    d0, d1, d2 = p[a, s, 0] - p[b, t, 0], p[a, s, 1] - p[b, t, 1], p[a, s, 2] - p[b, t, 2]
    l = (d0 * d0 + d1 * d1 + d2 * d2) ** 0.5 + 1e-12
    g = w[a] + w[b]
    if g == 0:
        return
    k = (l - calm) / (l * (g + soft))
    for i, d in enumerate((d0, d1, d2)):
        p[a, s, i] -= w[a] * k * d
        p[b, t, i] += w[b] * k * d


@njit(cache=True)
def compute(p, w, pairs, calm, D, thick, steps, dt, friction):
    R, n = p.shape[:2]
    v = np.zeros_like(p)
    h = 0.004
    for step in range(steps):
        alt = p.copy()
        for i in range(R):
            if w[i] > 0:
                for j in range(n):
                    v[i, j, 1] -= 9.8 * dt
                    p[i, j] += v[i, j] * dt
        for q in range(len(pairs)):
            di, dj, soft = int(pairs[q, 0]), int(pairs[q, 1]), pairs[q, 2] / (dt * dt)
            for m in range((R - di) * n):
                if step % 2:
                    m = (R - di) * n - 1 - m
                i, j = m // n, m % n
                train(p, w, R, i, j, i + di, (j + dj) % n, calm[q, i, j], soft)
        for i in range(R):
            if w[i] == 0:
                continue
            for j in range(n):
                x, y, z = p[i, j]
                t = thick - depth(D, x, y, z)
                on = t > 0
                if on:
                    g0 = depth(D, x + h, y, z) - depth(D, x - h, y, z)
                    g1 = depth(D, x, y + h, z) - depth(D, x, y - h, z)
                    g2 = depth(D, x, y, z + h) - depth(D, x, y, z - h)
                    l = (g0 * g0 + g1 * g1 + g2 * g2) ** 0.5 + 1e-9
                    p[i, j, 0] += g0 / l * t
                    p[i, j, 1] += g1 / l * t
                    p[i, j, 2] += g2 / l * t
                for k in range(3):
                    if on:
                        p[i, j, k] += (alt[i, j, k] - p[i, j, k]) * friction
                    v[i, j, k] = (p[i, j, k] - alt[i, j, k]) / dt * 0.9985
    return p


def fallen(D, p, further, thick, seconds, bend, slanted=2e-7, firm=1):
    calm, pairs = [], []
    for di, dj, soft in (
        (0, 1, 0),
        (1, 0, 0),
        (1, 1, slanted),
        (1, -1, slanted),
        (0, 2, bend),
        (2, 0, bend),
        (0, 4, bend * 3),
    ):
        q = p[: len(p) - di] - np.roll(p[di:], -dj, 1)
        width = further[: len(p) - di, None] if dj else 1.0
        l = np.linalg.norm(q, axis=2) * np.where(di and dj, (1 + width) / 2, width)
        calm.append(np.concatenate([l, np.zeros((di, p.shape[1]))]))
        pairs.append((di, dj, soft))
    w = np.ones(len(p))
    w[:firm] = 0
    dt = 1 / 900
    return compute(p.copy(), w, np.array(pairs, float), np.stack(calm), D, thick, int(seconds / dt), dt, 0.10)


def billows(a, seed, sorts):
    r = np.random.default_rng(seed)
    return sum(
        np.sin(a * k + r.uniform(0, 6.3) + 0.8 * np.sin(a + r.uniform(0, 6.3))) * r.uniform(0.5, 1) for k in sorts
    ) / len(sorts)


def bell(a, t, inside, outside, fall, far, high, amp, seed):
    long = outside - inside + fall
    flat = np.clip(t * long / (outside - inside), 0, 1)
    deep = np.clip((t * long - (outside - inside)) / fall, 0, 1)
    r = inside + (outside - inside) * flat + far * deep + amp * billows(a, seed, (7, 9, 11, 14)) * (0.15 * flat + deep)
    y = np.full_like(a, high + 0.02 * (1 - flat) - fall * deep)
    return np.stack([np.cos(a) * r * 1.05, y, np.sin(a) * r * (1 - 0.26 * flat) + 0.015], 1)


def rock(a, t):
    r = 0.155 + 0.05 * t + 0.028 * billows(a, 2, (11, 14, 17)) * (0.3 + t)
    return np.stack([np.cos(a) * r * 1.12, np.full_like(a, 1.04 - 1.02 * t), np.sin(a) * r * 0.95], 1)


def cowl(a, t):
    h = (0.5 + 0.5 * np.sin(a)) ** 1.5
    x = np.interp(t, [0, 0.22, 0.36, 0.5, 0.8, 1], [0, 0.006, 0.03, 0.06, 0.085, 0.080])
    y = np.interp(t, [0, 0.22, 0.36, 0.5, 0.8, 1], [0, 0.055, 0.072, 0.055, -0.005, -0.03])
    r = 0.082 + x * (1 + 0.9 * h) + 0.006 * billows(a, 6, (3, 5, 8)) * np.sin(np.pi * t)
    high = 1.485 + 0.045 * h + y * (1 + 0.5 * h) - 0.10 * h * np.clip(t - 0.5, 0, 1)
    return np.stack([np.cos(a) * r, high, np.sin(a) * r + 0.018], 1)


def main():
    g, out = grid(), {}
    D = body(g.reshape(-1, 3)).reshape(g.shape[:3])
    shoulders = lambda a, t: bell(a, t, 0.080, 0.275, 0.52, 0.055, 1.490, 0.022, 3)
    thereon = lambda a, t: bell(a, t, 0.086, 0.300, 0.11, 0.020, 1.530, 0.010, 4)
    parts = (
        ("rock", 240, 60, rock, 1.0, 0.006, 1.2, 4e-8),
        ("cloak", 320, 72, shoulders, 1.10, 0.009, 2.2, 6e-8),
        ("collar", 320, 36, thereon, 1.04, 0.008, 1.8, 2e-7),
        ("cowl", 260, 44, cowl, 1.20, 0.008, 1.0, 5e-8),
    )
    for name, n, rows, form, far, thick, seconds, bend in parts:
        t0 = time.time()
        a, t = np.linspace(0, 2 * np.pi, n, endpoint=False), np.linspace(0, 1, rows)
        p = np.stack([form(a, k) for k in t])
        further = 1 + (far - 1) * np.clip(t * 4, 0, 1)
        p = fallen(D, p, further, thick, seconds, bend)
        D = thereover(D, g, p)
        out[name + "_p"] = p.reshape(-1, 3)
        out[name + "_n"] = np.array([n, rows])
        out[name + "_uv"] = np.stack([np.tile(a / (2 * np.pi), rows), np.repeat(t, n)], 1)
        print("%s: %d vertices, %.0f s" % (name, n * rows, time.time() - t0), flush=True)
    np.savez(TARGET, **out)


if __name__ == "__main__":
    main()
