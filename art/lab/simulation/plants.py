import numpy as np
from form import Form


def leaf(f, mat, foot, direction, high, bend, wide, stages=3, var=0.5, wind=0.14):
    d = np.array([np.cos(direction), 0, np.sin(direction)])
    q = np.array([-d[2], 0, d[0]])
    t = np.linspace(0, 1, stages + 1)
    middle = foot + np.outer(t * high * (1 - 0.35 * bend * t), [0, 1, 0]) + np.outer(t**2 * bend * high, d)
    b = wide * (1 - t**2) * 0.5
    links, right = middle[:-1] - np.outer(b, q)[:-1], middle[:-1] + np.outer(b, q)[:-1]
    pos = np.concatenate([np.stack([links, right], 1).reshape(-1, 3), middle[-1:]])
    tri = [z for i in range(stages - 1) for z in ([2 * i, 2 * i + 1, 2 * i + 3], [2 * i, 2 * i + 3, 2 * i + 2])]
    tri.append([2 * stages - 2, 2 * stages - 1, 2 * stages])
    nrm = np.tile(np.array([0, 1.0, 0]) + d * 0.5, (len(pos), 1))
    s = np.append(np.repeat(t[:-1], 2), 1.0)
    f.mesh(mat, pos, nrm / np.linalg.norm(nrm[0]), tri, var=var, ao=0.45 + 0.55 * s, mask=wind * s**2)
    return middle[-1], d


def spindel(f, mat, a, b, thick, var, wind):
    a, b = np.asarray(a, float), np.asarray(b, float)
    z = (b - a) / np.linalg.norm(b - a)
    x = np.cross(z, [0.3, 0.1, 1.0])
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    w = np.arange(3) * 2 * np.pi / 3
    off = np.outer(np.cos(w), x) + np.outer(np.sin(w), y)
    pos = np.concatenate([[a], a + (b - a) * 0.4 + off * thick, [b]])
    nrm = np.concatenate([[-z], off, [z]]) + [0, 0.5, 0]
    nrm /= np.linalg.norm(nrm, axis=1, keepdims=True).clip(1e-6)
    tri = [q for i in range(3) for q in ([0, 1 + (i + 1) % 3, 1 + i], [4, 1 + i, 1 + (i + 1) % 3])]
    f.mesh(mat, pos, nrm, tri, var=var, mask=wind)


def feet(rng, n, far):
    r, w = far * np.sqrt((np.arange(n) + 0.5) / n), np.arange(n) * 2.39996 + rng.uniform(0, 6)
    p = np.stack([r * np.cos(w), np.full(n, -0.03), r * np.sin(w)], 1)
    return p + rng.normal(0, far * 0.08, (n, 3)) * [1, 0, 1], w


def grain(seed, n=13, high=0.92):
    f, rng = Form(seed), np.random.default_rng(seed)
    p, w = feet(rng, n, 0.26)
    for q, a in zip(p, w):
        h, var = high * rng.uniform(0.8, 1.1), rng.uniform(0.2, 0.9)
        lean = a + rng.normal(0, 0.8)
        s, d = leaf(f, "blade", q, lean, h, rng.uniform(0.06, 0.22), 0.016, 3, var)
        s = s - [0, 0.03, 0]
        spindel(f, "ear", s, s + d * rng.uniform(0.03, 0.07) + [0, rng.uniform(0.05, 0.1), 0], 0.013, var, 0.14)
        if rng.random() < 0.5:
            leaf(f, "blade", q + [0, h * 0.3, 0], lean + 2, h * 0.4, 0.9, 0.02, 2, var, 0.08)
    return f


def sowing(seed, n=16):
    f, rng = Form(seed), np.random.default_rng(seed)
    for q, a in zip(*feet(rng, n, 0.2)):
        high, falls, var = rng.uniform(0.28, 0.48), rng.uniform(0.2, 0.7), rng.uniform(0.2, 0.9)
        leaf(f, "greenblade", q, a, high, falls, 0.022, 3, var, 0.07)
    return f


def stubbles(seed, n=22):
    f, rng = Form(seed), np.random.default_rng(seed)
    for q, a in zip(*feet(rng, n, 0.36)):
        leaf(f, "blade", q, a, rng.uniform(0.12, 0.2), 0.12, 0.02, 2, rng.uniform(0.3, 1.0), 0)
    for _ in range(5):
        q = np.append(rng.uniform(-0.3, 0.3, 2), 0.05)[[0, 2, 1]]
        leaf(f, "blade", q, rng.uniform(0, 6.3), 0.06, 5.0, 0.02, 2, rng.uniform(0.4, 1.0), 0)
    return f


def cabbage(seed):
    f, rng = Form(seed), np.random.default_rng(seed)
    f.turner("cabbage", [(0.05, 0.03), (0.115, 0.09), (0.125, 0.16), (0.08, 0.225), (0.015, 0.245)], 8, var=0.75)
    for i in range(9):
        a = i * 2.39996 + rng.normal(0, 0.15)
        d, q = np.array([np.cos(a), 0, np.sin(a)]), np.array([-np.sin(a), 0, np.cos(a)])
        far, high = (0.3, 0.13) if i % 2 else (0.22, 0.22)
        far, high, wide = far * rng.uniform(0.85, 1.15), high * rng.uniform(0.8, 1.2), rng.uniform(0.11, 0.15)
        t = np.array([0.15, 0.6, 1.0])
        middle = np.outer(t * far, d) + np.outer(np.array([0.02, 0.75, 1.0]) * high, [0, 1, 0])
        half = np.array([0.35, 1.0, 0.55]) * wide
        pos = np.stack(
            [middle - np.outer(half, q) + [0, 0.03, 0], middle, middle + np.outer(half, q) + [0, 0.03, 0]], 1
        )
        tri = []
        for k in range(2):
            for j in range(2):
                e = k * 3 + j
                tri += [[e, e + 1, e + 4], [e, e + 4, e + 3]]
        nrm = np.array([[-d * 0.5 + [0, 1, 0] - q * v * 0.4 for v in (-1, 0, 1)] for _ in t]).reshape(-1, 3)
        nrm /= np.linalg.norm(nrm, axis=1, keepdims=True)
        ao = np.repeat([0.45, 0.85, 1.0], 3)
        f.mesh("cabbageleaf", pos.reshape(-1, 3), nrm, tri, var=rng.uniform(0.2, 0.8), ao=ao, mask=0.02)
    return f


def lavender(seed, n=34):
    f, rng = Form(seed), np.random.default_rng(seed)
    f.turner("greenblade", [(0.2, -0.02), (0.27, 0.1), (0.2, 0.24), (0.03, 0.3)], 8, var=0.3, ao=0.6)
    for i in range(n):
        h = 1 - 0.85 * (i + 0.5) / n
        a = i * 2.39996 + rng.normal(0, 0.2)
        d = np.array([np.sqrt(1 - h * h) * np.cos(a), h, np.sqrt(1 - h * h) * np.sin(a)])
        long, var = rng.uniform(0.42, 0.54), rng.uniform(0.1, 0.9)
        root, peak = d * [0.2, 0.2, 0.2], d * [long * 0.95, long, long * 0.95] + [0, 0.05, 0]
        m = root + (peak - root) * 0.55
        spindel(f, "greenblade", root, m, 0.007, var, 0.03)
        spindel(f, "lavenderbloom", m, peak, 0.02, var, 0.09)
    return f


def sheaf(seed):
    f, rng = Form(seed), np.random.default_rng(seed)
    ring = [(0.3, 0), (0.24, 0.22), (0.15, 0.55), (0.17, 0.75), (0.27, 1.0), (0.12, 1.12)]
    f.turner("blade", ring, 10, var=0.55, ao=0.8)
    f.turner("straw", [(0.165, 0.51), (0.172, 0.55), (0.165, 0.6)], 10, lid=False, var=0.2)
    for i in range(30):
        a, r = i * 2.39996, rng.uniform(0.05, 0.25)
        q = np.array([np.cos(a) * r, 0.88, np.sin(a) * r])
        s, d = leaf(f, "blade", q, a, rng.uniform(0.25, 0.4), rng.uniform(0.3, 0.8), 0.02, 2, rng.random(), 0.04)
        spindel(f, "ear", s - [0, 0.02, 0], s + d * 0.06 + [0, 0.03, 0], 0.015, rng.random(), 0.05)
    for i in range(16):
        a = i * 0.3927 + rng.normal(0, 0.1)
        d = np.array([np.cos(a), 0, np.sin(a)])
        leaf(f, "blade", d * 0.2 + [0, 0.35, 0], a, -0.36, -0.4, 0.03, 2, rng.random(), 0)
    return f


if __name__ == "__main__":
    for k in range(3):
        grain(20 + k).emit(f"blades_{k}")
        sowing(30 + k).emit(f"sowing_{k}")
    for k in range(2):
        stubbles(40 + k).emit(f"stubbles_{k}")
        cabbage(50 + k).emit(f"cabbagehead_{k}")
        lavender(60 + k).emit(f"lavender_{k}")
        sheaf(70 + k).emit(f"sheaf_{k}")
