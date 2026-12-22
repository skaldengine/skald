"""Kiefern: Stamm und Äste als Schläuche, Nadeln als Büschel"""

import numpy as np

import skraw
from figure import fur
from sdf import F, V, ln, noise, st


def tube(P, R_, n, u0=0.0):
    """Schlauch entlang von Punkten P (M,3) mit Radien"""
    d = np.gradient(P, axis=0)
    d /= ln(d)[:, None]
    s = np.cross(d, V(0.3, 0.1, 1.0))
    s /= ln(s)[:, None]
    b = np.cross(d, s)
    a = np.linspace(0, 2 * np.pi, n + 1)
    c = np.cos(a), np.sin(a)
    N = s[:, None] * c[0][None, :, None] + b[:, None] * c[1][None, :, None]
    pos = P[:, None] + N * R_[:, None, None]
    L = np.concatenate([[0], np.cumsum(ln(np.diff(P, axis=0)))])
    uv = np.stack(np.broadcast_arrays((a / (2 * np.pi) * max(0.35, 2 * np.pi * R_.max()))[None], L[:, None] + u0), -1)
    i = np.arange((len(P) - 1) * (n + 1)).reshape(-1, n + 1)[:, :-1].ravel()
    w = n + 1
    T = np.concatenate([np.stack([i, i + w, i + w + 1], 1), np.stack([i, i + w + 1, i + 1], 1)])
    q = pos.reshape(-1, 3)
    m = N.reshape(-1, 3)
    k = np.cross(q[T[:, 1]] - q[T[:, 0]], q[T[:, 2]] - q[T[:, 0]])
    T = T if (k * m[T[:, 0]]).sum() > 0 else T[:, ::-1]
    return q.astype(F), m.astype(F), T, uv.reshape(-1, 2).astype(F)


def kiefer(seed, H, lush):
    r = np.random.RandomState(seed)
    y = np.linspace(-0.5, H, 160)
    bend = np.stack([0.10 * np.sin(y * 0.42 + seed), y, 0.10 * np.cos(y * 0.36 + seed * 2)], 1).astype(F)
    rad = (0.030 * H * (1 - np.clip(y / H, 0, 1)) ** 0.85 + 0.012) * (1 + 0.6 * np.exp(-np.clip(y, 0, 9) * 3.2))
    q, m, T, uv = tube(bend, rad, 56)
    h = noise(np.stack([uv[:, 0] * 6, uv[:, 1] * 1.2, 0 * uv[:, 0]], 1), 1, 3) * 0.012
    q = q + m * h[:, None]
    col = np.stack(
        [
            0.75 + 0 * h,
            0.7
            * st(
                0.55,
                0.95,
                m[:, 0] * 0.6 + 0.8 * noise(np.stack([m[:, 0] * 2.2, q[:, 1] * 1.7, m[:, 2] * 2.2], 1), 1, 3),
            ),
            0.5 + 0 * h,
            0 * h,
        ],
        1,
    )
    parts = [skraw.Part("log", q, m, T, uv, col)]
    BP, BR, ND = [], [], []
    k = 0
    yy = H * 0.13
    while yy < H * 0.985:
        t = yy / H
        n = r.randint(5, 8)
        ln_ = (1 - t) ** 0.72 * H * 0.27 * lush + 0.18
        for j in range(n):
            if r.rand() < 0.10 + 0.25 * (t < 0.22):
                continue
            a = k * 0.9 + j * 2 * np.pi / n + r.normal(0, 0.18)
            L = ln_ * r.uniform(0.70, 1.12)
            s = np.linspace(0, 1, 12)
            c = np.array([np.interp(yy, y, bend[:, 0]), yy + r.normal(0, 0.05), np.interp(yy, y, bend[:, 2])])
            up = 0.22 * t - 0.05
            sag = 0.34 + 0.12 * r.rand()
            P = np.stack(
                [c[0] + np.cos(a) * L * s, c[1] + L * (up * s - sag * s**1.8 + 0.20 * s**5), c[2] + np.sin(a) * L * s],
                1,
            ).astype(F)
            BP.append((P, 0.012 + 0.013 * L * (1 - s) ** 0.8))
            # Seitenzweige mit Nadeln
            m_ = int(7 + L * 13)
            for i in range(m_):
                u = 0.14 + 0.86 * (i + r.rand() * 0.6) / m_
                b = np.array([np.interp(u, s, P[:, d]) for d in range(3)])
                side = 1 if i % 2 else -1
                an = a + side * (1.05 - 0.55 * u) + r.normal(0, 0.12)
                l = (L * 0.34 * (1 - u) ** 0.6 + 0.13) * r.uniform(0.7, 1.15)
                e = np.stack(
                    [b + np.array([np.cos(an), -0.16 - 0.30 * g, np.sin(an)]) * l * g for g in np.linspace(0, 1, 5)]
                ).astype(F)
                ND.append((e, l, u))
            ND.append((P[7:], L * 0.4, 1.0))
        yy += (0.22 + 0.20 * (1 - t)) * H / 9 * r.uniform(0.8, 1.2)
        k += 1
    out = [tube(P, R_, 7) for P, R_ in BP]
    o = np.cumsum([0] + [len(x[0]) for x in out])
    parts.append(
        skraw.Part(
            "log",
            np.concatenate([x[0] for x in out]),
            np.concatenate([x[1] for x in out]),
            np.concatenate([x[2] + k for x, k in zip(out, o)]),
            np.concatenate([x[3] for x in out]),
            None,
        )
    )
    p, d, nn, ph = [], [], [], []
    for e, l, u in ND:
        c = max(4, int(l * 50))
        g = np.linspace(0.04, 1, c)
        q = np.stack([np.interp(g, np.linspace(0, 1, len(e)), e[:, i]) for i in range(3)], 1)
        ax = e[-1] - e[0]
        ax = ax / np.linalg.norm(ax)
        for z in range(4):
            n_ = r.normal(0, 1, (c, 3))
            n_[:, 1] *= 0.55
            n_ -= (n_ @ ax)[:, None] * ax
            n_ /= ln(n_)[:, None]
            p.append(q)
            nn.append(n_)
            d.append(n_ * 0.75 + ax * 0.85)
            ph.append(np.full(c, l))
    p, d, nn = [np.concatenate(x).astype(F) for x in (p, d, nn)]
    P, N, T, uv, C, root = fur(p, nn, d, 0.112, 0.0072, seed, segs=1, curl=0.12)
    N = N * 0.45 + nn[root] * 0.4 + V(0, 0.55, 0)
    N /= ln(N)[:, None]
    dist = np.sqrt((p[:, [0, 2]] ** 2).sum(1))
    inner = st(0, 1, dist / ((1 - np.clip(p[:, 1] / H, 0, 1)) ** 0.72 * H * 0.27 + 0.2))
    C[:, 0] = 0.35 + 0.65 * inner[root]
    C[:, 1] = st(0.15, 0.75, noise(p, 2.2, 3, seed=3) + nn[:, 1] * 0.55 + 0.25)[root] * 0.95
    C[:, 3] = (0.02 + 0.10 * inner)[root]
    parts.append(skraw.Part("needles", P, N, T, uv, C))
    return parts


def busch(s, H, l):
    def g():
        return kiefer(s, H, l)

    g.__name__ = "baum"
    return g
