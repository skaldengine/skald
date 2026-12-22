"""Stoffbahnen, Fellbüschel und Zufallspunkte auf einem Netz"""

import os

import numpy as np

from sdf import F, V, ln


def cloth(pos, u_n, v_n, thick, uv_size, seed, hem=None):
    """Stoffbahn als geschlossene, dünne Hülle. pos(u, v) → (N,3); hem(u) kürzt den Saum. Liefert P, N, T, uv, u, v"""
    u_n, v_n = int(u_n / DETAIL**0.7), int(v_n / DETAIL**0.7)
    u, v = np.meshgrid(np.linspace(0, 1, u_n), np.linspace(0, 1, v_n), indexing="ij")
    u = u.ravel()
    v = v.ravel()
    vv = v if hem is None else v * hem(u)
    e = 1e-3
    P = pos(u, vv)
    du = pos(u + e, vv) - pos(u - e, vv)
    dv = pos(u, vv + e) - pos(u, vv - e)
    N = np.cross(du, dv)
    N /= ln(N)[:, None].clip(1e-9)
    N = N.astype(F)
    edge = np.minimum(np.minimum(u, 1 - u) * u_n / 3, (1 - v) * v_n / 3).clip(0, 1) ** 0.5
    t = (thick * 0.5 * (0.25 + 0.75 * edge))[:, None]
    i = np.arange((u_n - 1) * v_n).reshape(u_n - 1, v_n)[:, :-1].ravel()
    q = np.stack([i, i + v_n, i + v_n + 1, i + 1], 1)
    T = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    n = len(P)
    ring = np.concatenate(
        [
            np.arange(0, u_n) * v_n + v_n - 1,
            np.arange(v_n - 2, -1, -1) + (u_n - 1) * v_n,
            np.arange(u_n - 2, -1, -1) * v_n,
            np.arange(1, v_n),
        ]
    )
    a, b = ring[:-1], ring[1:]
    S = np.concatenate([np.stack([a, b + n, b], 1), np.stack([a, a + n, b + n], 1)])
    uv = np.stack([u, vv], 1) * np.asarray(uv_size, F)
    P2 = np.concatenate([P + N * t, P - N * t])
    N2 = np.concatenate([N, -N])
    T2 = np.concatenate([T, T[:, ::-1] + n, S]).astype(np.uint32)
    c = P2[T2]
    m = len(T)
    k = (np.cross(c[:m, 1] - c[:m, 0], c[:m, 2] - c[:m, 0]) * N[T[:, 0]]).sum(1).mean() < 0
    if k:
        T2 = T2[:, ::-1]
    return P2.astype(F), N2, T2, np.concatenate([uv, uv]).astype(F), np.concatenate([u, u]), np.concatenate([vv, vv])


def fur(P, N, D, length, width, seed, segs=5, curl=0.35):
    """Fellbüschel: gebogene, spitz zulaufende dreikantige Strähnen. P Wurzel, N Fläche, D Wuchsrichtung"""
    r = np.random.RandomState(seed)
    n = len(P)
    D = D / ln(D)[:, None]
    L = length * r.uniform(0.6, 1.25, n)
    W = width * r.uniform(0.6, 1.3, n)
    s = np.cross(D, N)
    s /= ln(s)[:, None].clip(1e-6)
    b = np.cross(s, D)
    a = r.uniform(-0.5, 0.5, n)
    s, b = s * np.cos(a)[:, None] + b * np.sin(a)[:, None], b * np.cos(a)[:, None] - s * np.sin(a)[:, None]
    side = r.normal(0, curl, n)
    drop = r.uniform(0.25, 0.6, n)
    pos = []
    nr = []
    uv = []
    for k in range(segs + 1):
        t = k / segs
        c = (
            P
            + D * (L * t)[:, None]
            + s * (L * side * t * t)[:, None]
            + (V(0, -1, 0) * drop[:, None]) * (L * t * t * 0.7)[:, None]
            + N * (W * 0.3)[:, None]
        )
        w = W * (1 - t**1.6) * (0.75 + 0.5 * np.sin(t * 3.1)) + 0.0002
        for j, (x, y) in enumerate(((-1, 0), (0, 0.62), (1, 0))):
            pos.append(c + s * (x * w)[:, None] + b * (y * w)[:, None])
            q = s * x * 0.75 + b * (0.75 if j != 1 else 1)
            nr.append(q / ln(q)[:, None])
            uv.append(np.stack([x * w * 0.5 + r.rand(n) * 0 + np.arange(n) * 0.37 % 1, L * t], 1))
    pos = np.stack(pos, 1).reshape(-1, 3)
    nr = np.stack(nr, 1).reshape(-1, 3)
    uv = np.stack(uv, 1).reshape(-1, 2)
    T = []
    for k in range(segs):
        for j in (0, 1):
            a_ = k * 3 + j
            T += [(a_, a_ + 3, a_ + 4), (a_, a_ + 4, a_ + 1)]
        a_ = k * 3
        T += [(a_ + 2, a_ + 5, a_ + 3), (a_ + 2, a_ + 3, a_)]
    T = (np.array(T)[None] + np.arange(n)[:, None, None] * (segs + 1) * 3).reshape(-1, 3)
    c = pos[T]
    if (np.cross(c[:, 1] - c[:, 0], c[:, 2] - c[:, 0]) * nr[T[:, 0]]).sum() < 0:
        T = T[:, ::-1]
    t = np.tile(np.repeat(np.linspace(0, 1, segs + 1), 3), n)
    root = np.repeat(np.arange(n), (segs + 1) * 3)
    var = r.rand(n)[root]
    return (
        pos.astype(F),
        nr.astype(F),
        T.astype(np.uint32),
        uv.astype(F),
        np.stack([0.35 + 0.65 * t, 0 * t, var, t], 1).astype(F),
        root,
    )


def scatter(P, N, T, count, seed, keep=None):
    """Zufallspunkte gleichmäßig auf einem Netz"""
    r = np.random.RandomState(seed)
    a = P[T[:, 0]]
    ar = ln(np.cross(P[T[:, 1]] - a, P[T[:, 2]] - a))
    ar = ar if keep is None else ar * keep(P[T].mean(1))
    i = r.choice(len(T), count, p=(ar / ar.sum()).astype(np.float64))
    u, v = r.rand(2, count)
    m = u + v > 1
    u[m], v[m] = 1 - u[m], 1 - v[m]
    w = np.stack([1 - u - v, u, v], 1)[..., None].astype(F)
    n = (N[T[i]] * w).sum(1)
    return (P[T[i]] * w).sum(1), n / ln(n)[:, None]


# Rasterweite im Verhältnis zur Angabe im Teil. Kleiner = feiner, kostet quadratisch.
DETAIL = float(os.environ.get("DETAIL", 1.45))
