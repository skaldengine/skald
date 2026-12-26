import numpy as np
from scipy.spatial import cKDTree

from chart import noise
from head import arc, soft


def forehead(rng, deep):
    out = []
    for k, y in enumerate((6.95, 7.55, 8.2, 8.9, 9.6)):
        x = np.linspace(-5.3 + rng.uniform(0, 1.3), 5.3 - rng.uniform(0, 1.3), 9)
        b = y + 0.20 * np.cos(x * 0.75 + rng.uniform(-0.4, 0.4)) - 0.035 * (x * 0.62) ** 2 + rng.normal(0, 0.06, 9)
        out.append((np.c_[x, b], deep * (1.0, 1.15, 1, 0.75, 0.5)[k], 0.055))
        if k < 4:
            for _ in range(5):
                a = rng.uniform(-4.6, 3.6)
                q = np.linspace(a, a + rng.uniform(0.8, 1.9), 4)
                out.append(
                    (
                        np.c_[q, y + rng.uniform(0.18, 0.48) + rng.normal(0, 0.05, 4) - 0.02 * q**2 * 0.6],
                        deep * 0.45,
                        0.035,
                    )
                )
    return out


def both(listing, rng, litter=0.05):
    out = []
    for p, t, b in listing:
        for s in (1, -1):
            q = np.array(p, float) * [s, 1]
            q[1:] += rng.normal(0, litter, q[1:].shape)
            out.append((q, t * rng.uniform(0.75, 1.2), b))
    return out


def crows(rng, deep, n=9):
    out = []
    for k in range(n):
        w = np.radians(np.linspace(38, -52, n)[k] + rng.normal(0, 4))
        a, l = rng.uniform(0.45, 0.85), rng.uniform(1.3, 2.3) * (1 if 0 < k < n - 1 else 0.7)
        t = np.linspace(a, l, 5)
        crooked = -0.10 * np.sign(np.sin(w)) * (t - a) ** 2
        out.append((np.c_[4.55 + np.cos(w) * t, 3.35 + np.sin(w) * t + crooked], deep * rng.uniform(0.6, 1.1), 0.034))
    return both(out, rng, 0.03)


def lowerlid(rng, deep):
    out = []
    for k in range(4):
        x = np.linspace(1.9 + 0.15 * k, 4.5 + 0.1 * k, 7)
        y = 2.95 - 0.2 * k - np.sin((x - 1.9) / 2.7 * np.pi).clip(0, 1) * (0.28 + 0.10 * k)
        out.append((np.c_[x, y], deep * (0.8, 0.6, 0.6, 0.9)[k], 0.03))
    return both(out, rng, 0.03)


def cheek(rng, deep):
    out = [([(1.55, 0.1), (2.05, -0.9), (2.75, -2.0), (3.2, -3.2), (3.3, -4.2)], deep * 1.3, 0.09)]
    for k, x in enumerate((3.75, 4.35, 5.0)):
        out.append(([(x - 0.3, -0.7), (x + 0.1, -1.7), (x + 0.15, -2.8), (x, -3.7)], deep * (0.8, 0.6, 0.4)[k], 0.06))
    return both(out, rng)


def chin(rng, deep):
    out = [
        (
            np.c_[np.linspace(-1.7, 1.7, 7), -5.35 + rng.normal(0, 0.05, 7) - 0.05 * np.linspace(-1.7, 1.7, 7) ** 2],
            deep,
            0.09,
        )
    ]
    out += both([([(2.75, -4.1), (3.0, -5.0), (2.9, -6.0)], deep * 0.9, 0.08)], rng)
    for _ in range(26):
        c, w = rng.uniform([-1.5, -7.0], [1.5, -5.6]), rng.uniform(0, 3.1)
        d = np.array([np.cos(w), np.sin(w)]) * rng.uniform(0.12, 0.26)
        out.append((np.array([c - d, c + rng.normal(0, 0.03, 2), c + d]), deep * 0.5, 0.05))
    return out


def anger(rng, deep):
    out = both([([(0.55, 4.9), (0.52, 5.6), (0.75, 6.4), (1.0, 7.0)], deep * 1.3, 0.08)], rng, 0.03)
    out += both([([(1.25, 5.5), (1.35, 6.1), (1.6, 6.7)], deep * 0.7, 0.06)], rng, 0.03)
    return out + [
        ([(-0.8, 4.35), (0, 4.2), (0.8, 4.35)], deep * 0.8, 0.06),
        ([(0.06, 5.2), (0.0, 6.3)], deep * 0.4, 0.05),
    ]


def nose(rng, deep):
    out = []
    for k in range(4):
        a = np.array([0.35 + 0.1 * k, 3.7 - 0.35 * k])
        out.append(([a, a + [0.45, -0.18], a + [0.85, -0.75 + 0.08 * k]], deep * rng.uniform(0.7, 1), 0.05))
    out += [([(1.55, 1.2), (1.75, 0.3), (1.8, -0.5)], deep, 0.07)]
    return both(out, rng, 0.02)


def mouth(rng, deep):
    out = []
    for x in np.linspace(-2.1, 2.1, 17) + rng.normal(0, 0.09, 17):
        l = rng.uniform(0.25, 0.9)
        out.append(
            (np.array([[x * 0.98, -3.0 + 0.08 * x * x * -1], [x * 1.05, -2.7], [x * 1.12, -2.9 + l]]), deep, 0.04)
        )
        out.append(
            (
                np.array([[x * 0.95, -4.55 + 0.1 * x * x], [x, -4.8 + 0.08 * x * x], [x * 1.05, -4.6 - l]]),
                deep * 0.7,
                0.045,
            )
        )
    return out


def neck(rng, deep):
    out = []
    for y in (-10.2, -11.6, -13.2):
        x = np.linspace(-4.6, 4.6, 9)
        out.append((np.c_[x, y + 0.045 * x**2 + rng.normal(0, 0.08, 9)], deep, 0.10))
    return out + both([([(1.0, -8.6), (1.3, -10.5), (1.2, -13)], deep * 1.1, 0.16)], rng)


class Relief:
    def __init__(s, m, f):
        s.m, s.f = m, f
        s.near = np.flatnonzero((m.p[..., 2] > 1).ravel())
        w = [noise(m.p, 1.5, 3, 200 + k) * 0.10 + noise(m.p, 7, 2, 210 + k) * 0.018 for k in range(3)]
        s.q = (m.p + np.stack(w, 2)).reshape(-1, 3)[s.near]

    def __call__(s, listing, seed=0):
        rng = np.random.default_rng(seed)
        h = np.zeros(s.m.p.shape[:2], np.float32).ravel()
        for pts, deep, wide in listing:
            c = s.f(arc(pts, 0.02))
            w = min(21, len(c) // 4 * 2 + 1)
            c[:, 2] = np.convolve(np.pad(c[:, 2], w // 2, "edge"), np.ones(w) / w, "valid")
            r = wide * 7
            box = ((s.q > c.min(0) - r) & (s.q < c.max(0) + r)).all(1)
            i = np.flatnonzero(box)
            d, k = cKDTree(c).query(s.q[i], distance_upper_bound=r, workers=8)
            on = np.isfinite(d)
            i, d, k = i[on], d[on], k[on] / len(c)
            stark = deep * soft(k * 3.5) * soft((1 - k) * 3.5)
            stark *= 1 + 0.35 * np.sin(k * rng.uniform(15, 30) + rng.uniform(0, 6))
            x = d / wide
            h[s.near[i]] += stark * (
                -0.62 * np.exp(-np.abs(x) ** 1.4)
                - 0.38 * np.exp(-((x / 2.6) ** 2))
                + 0.40 * np.exp(-(((x - 4.0) / 1.7) ** 2))
            )
        return h.reshape(s.m.p.shape[:2])
