import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make import TARGET, Part, fbm, write  # noqa: E402


def grid(a, b):
    i = np.arange(a * b).reshape(a, b)
    q = np.stack([i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]], -1).reshape(-1, 4)
    return np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])


def beam(middle, half, r=0.010):
    middle, half = np.asarray(middle, float), np.asarray(half, float)
    axis = []
    for h in half:
        rand = h - r + r * np.linspace(0, 1, 4)
        axis.append(np.concatenate([-rand[::-1], np.linspace(-(h - r), h - r, max(int(h / 0.03), 2) + 1)[1:-1], rand]))
    pos, tris, down = [], [], 0
    for k in range(3):
        u, v = axis[(k + 1) % 3], axis[(k + 2) % 3]
        for s in (-1, 1):
            p = np.empty((len(u), len(v), 3))
            p[..., k], p[..., (k + 1) % 3], p[..., (k + 2) % 3] = s * half[k], u[:, None], v[None]
            t = grid(len(u), len(v))
            tris.append((t if s > 0 else t[:, ::-1]) + down)
            pos.append(p.reshape(-1, 3))
            down += len(pos[-1])
    p = np.concatenate(pos)
    core = np.clip(p, r - half, half - r)
    n = p - core
    n /= np.linalg.norm(n, axis=1)[:, None]

    def field(q):
        d = np.abs(q - middle) - (half - r)
        return np.linalg.norm(np.maximum(d, 0), axis=1) + np.minimum(d.max(1), 0) - r

    return core + n * r + middle, n, np.concatenate(tris), field


def barrel(middle, radius=0.29, high=0.88, circular=72):
    y = np.concatenate([np.linspace(0, 0.03, 7), np.linspace(0.04, high - 0.04, 90), np.linspace(high - 0.03, high, 7)])
    rabbet = np.exp(-(((y - 0.012) / 0.009) ** 2)) + np.exp(-(((y - high + 0.012) / 0.009) ** 2))
    bead = sum(np.exp(-(((y - high * k) / 0.014) ** 2)) for k in (0.34, 0.67))
    r = radius + 0.010 * rabbet + 0.014 * bead
    inside = np.array([[radius - 0.004, high], [radius - 0.012, high - 0.004], [radius - 0.016, high - 0.020]])
    lid = np.stack([np.linspace(radius - 0.022, 0.001, 9), np.full(9, high - 0.024)], -1)
    prof = np.concatenate([np.stack([r, y], -1), inside, lid])
    w = np.linspace(0, 2 * np.pi, circular + 1)
    p = np.stack([prof[:, :1] * np.cos(w), np.repeat(prof[:, 1:], circular + 1, 1), prof[:, :1] * np.sin(w)], -1)
    t = np.gradient(prof, axis=0)
    t /= np.linalg.norm(t, axis=1)[:, None]
    n = np.stack([t[:, 1:] * np.cos(w), np.repeat(-t[:, :1], circular + 1, 1), t[:, 1:] * np.sin(w)], -1)

    def field(q):
        q = q - middle
        return np.maximum(np.hypot(q[:, 0], q[:, 2]) - radius, np.abs(q[:, 1] - high / 2 + 0.012) - high / 2 + 0.012)

    return p.reshape(-1, 3) + middle, n.reshape(-1, 3), grid(len(prof), circular + 1), field


def model(name, parts, mat="surfaces_metal"):
    p, n, t, down = [], [], [], 0
    for a, b, c, _ in parts:
        f = np.cross(a[c[:, 1]] - a[c[:, 0]], a[c[:, 2]] - a[c[:, 0]])
        wrong = np.sum(f * b[c[:, 0]], -1) < 0
        c = np.where(wrong[:, None], c[:, ::-1], c)
        p.append(a), n.append(b), t.append(c + down)
        down += len(a)
    p, n, t = map(np.concatenate, (p, n, t))
    air = np.ones(len(p))
    for far in (0.015, 0.04, 0.10):
        q = p + n * far
        d = np.min([f(q) for *_, f in parts] + [q[:, 1]], 0)
        air *= 1 - 0.55 * (1 - np.clip(d / far, 0, 1))
    clay = np.clip(0.5 + 0.12 * fbm(p, 1.3), 0, 1)
    col = np.stack([air, 0 * air, clay, 0 * air], -1)
    print(name, len(t), "triangles")
    write(os.path.join(TARGET, "models", name + ".skraw"), [Part(mat, p, n, t, col=col)])


def crate():
    x, y, z = 1.0, 0.56, 0.52
    parts = [beam([0, y, 0], [x, y - 0.03, z], 0.012)]
    for a in (-1, 1):
        for b in (-1, 1):
            parts.append(beam([a * x, y, b * z], [0.05, y, 0.05], 0.014))
            parts.append(beam([0, y + a * (y - 0.05), b * z], [x - 0.05, 0.05, 0.035], 0.008))
            parts.append(beam([a * x, y + b * (y - 0.05), 0], [0.035, 0.05, z - 0.05], 0.008))
        for k in range(5):
            parts.append(beam([(k - 2) * 0.33, y, a * z], [0.035, y - 0.10, 0.022], 0.006))
    return parts


def girder():
    parts = []
    for k, (x, y) in enumerate([(0, 0.15), (0.34, 0.15), (0.16, 0.45)]):
        z = 0.05 * (k - 1)
        parts.append(beam([x, y - 0.14, z], [0.14, 0.010, 1.6], 0.004))
        parts.append(beam([x, y + 0.14, z], [0.14, 0.010, 1.6], 0.004))
        parts.append(beam([x, y, z], [0.007, 0.132, 1.6], 0.003))
    return parts


if __name__ == "__main__":
    model("surfaces_crate", crate())
    model("surfaces_barrel", [barrel([0, 0, 0])])
    model("surfaces_girder", girder())
