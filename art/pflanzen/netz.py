"""Bausteine: Röhren, gewundene Wege, Blätter und Kugeln, gesammelt in einem Netz"""

import numpy as np

import skraw

F = np.float32
V = lambda *a: np.array(a, F)

nrm = lambda v: v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


class Netz:
    """sammelt gleichartige Teile und macht daraus ein Part"""

    def __init__(s, mat):
        s.mat = mat
        s.P, s.N, s.T, s.U, s.C, s.n = [], [], [], [], [], 0

    def add(s, P, N, T, C, U=None):
        s.P.append(P.astype(F))
        s.N.append(N.astype(F))
        s.T.append(T + s.n)
        s.C.append(np.broadcast_to(C, (len(P), 4)).astype(F))
        s.U.append(np.zeros((len(P), 2), F) if U is None else U.astype(F))
        s.n += len(P)

    def part(s):
        return (
            skraw.Part(
                s.mat,
                np.concatenate(s.P),
                np.concatenate(s.N),
                np.concatenate(s.T),
                np.concatenate(s.U),
                np.concatenate(s.C),
            )
            if s.n
            else None
        )


def rohr(net, Q, R, seg=5, col=(1, 0, 0.5, 0), wind=None, rauh=0.0, rng=None, uv=False):
    """Röhre entlang Q (M,3), Radien R (M)"""
    Q = np.asarray(Q, float)
    M = len(Q)
    d = nrm(np.gradient(Q, axis=0))
    ref = np.where(np.abs(d[:, 1:2]) > 0.9, np.array([[1.0, 0, 0]]), np.array([[0, 1.0, 0]]))
    ref[:] = ref[0]
    a = nrm(np.cross(d, ref))
    b = np.cross(d, a)
    w = np.linspace(0, 2 * np.pi, seg + 1)
    c, s = np.cos(w), np.sin(w)
    N = a[:, None] * c[None, :, None] + b[:, None] * s[None, :, None]
    r = np.asarray(R, float)[:, None] * np.ones(seg + 1)
    if rauh and rng is not None:
        r = r * (
            1
            + rauh * np.interp(np.arange(M)[:, None] * 3.1 + w * 2, np.arange(4 * M + 60), rng.normal(size=4 * M + 60))
        )
    P = Q[:, None] + N * r[..., None]
    i = (np.arange(M - 1)[:, None] * (seg + 1) + np.arange(seg)).ravel()
    T = np.concatenate([np.stack([i, i + 1, i + seg + 2], 1), np.stack([i, i + seg + 2, i + seg + 1], 1)])
    n = np.cross(
        P.reshape(-1, 3)[T[0, 1]] - P.reshape(-1, 3)[T[0, 0]], P.reshape(-1, 3)[T[0, 2]] - P.reshape(-1, 3)[T[0, 0]]
    )
    T = T if n @ N.reshape(-1, 3)[T[0, 0]] > 0 else T[:, ::-1]
    C = np.tile(np.array(col, F), (M * (seg + 1), 1))
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
    if wind is not None:
        C[:, 3] = np.repeat(wind, seg + 1)
    U = (
        np.stack(
            np.broadcast_arrays((w / (2 * np.pi) * max(0.35, 2 * np.pi * np.max(R)))[None], L[:, None]), -1
        ).reshape(-1, 2)
        if uv
        else None
    )
    net.add(P.reshape(-1, 3), N.reshape(-1, 3), T, C, U)


def weg(rng, p, d, L, n, krumm=0.25, zug=(0, 0, 0)):
    """gewundener Pfad ab p in Richtung d; zug = Kraft (Schwerkraft, Licht)"""
    q = [np.array(p, float)]
    d = nrm(np.array(d, float))
    w = rng.normal(size=3) * krumm
    h = L / (n - 1)
    for i in range(n - 1):
        w = 0.7 * w + rng.normal(size=3) * krumm * 0.5
        d = nrm(d + w * h / L * 3 + np.array(zug) * h / L)
        q.append(q[-1] + d * h)
    return np.array(q)


def blatt(net, p, d, up, L, W, seg=3, bogen=0.5, col=(1, 0, 0.5, 0.3), rng=None, form=None):
    """schmales Blatt als Streifen: Wurzel p, Richtung d, Flächennormale up, hängt um bogen"""
    d = nrm(np.array(d, float))
    s = nrm(np.cross(d, up))
    u = np.linspace(0, 1, seg + 1)
    Q = np.array(p) + d * L * u[:, None] + np.array([0, -1.0, 0]) * L * bogen * (u**2)[:, None]
    w = W * (np.sin(np.pi * np.clip(u * 0.92 + 0.08, 0, 1)) ** 0.7 if form is None else form(u))
    t = nrm(np.gradient(Q, axis=0))
    n = nrm(np.cross(s, t))
    n = n * np.sign((n @ np.array(up, float))[:, None] + 1e-6)
    P = np.concatenate([Q - s * w[:, None], Q + s * w[:, None]])
    N = np.concatenate([nrm(n - s * 0.35), nrm(n + s * 0.35)])
    i = np.arange(seg)
    m = seg + 1
    T = np.concatenate([np.stack([i, i + m, i + m + 1], 1), np.stack([i, i + m + 1, i + 1], 1)])
    C = np.tile(np.array(col, F), (2 * m, 1))
    C[:, 3] = col[3] * np.tile(u, 2) + 0.0
    net.add(P, N, T, C)


def kugel(net, c, r, col):
    a = np.array([[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]], float)
    f = np.array([[0, 2, 4], [2, 1, 4], [1, 3, 4], [3, 0, 4], [2, 0, 5], [1, 2, 5], [3, 1, 5], [0, 3, 5]])
    m = np.concatenate([a] + [nrm(a[f[:, i]] + a[f[:, (i + 1) % 3]]) for i in range(3)])
    k = len(f)
    q = np.arange(k)
    A, B, D = 6 + q, 6 + k + q, 6 + 2 * k + q
    T = np.concatenate(
        [
            np.stack([f[:, 0], A, D], 1),
            np.stack([A, f[:, 1], B], 1),
            np.stack([D, B, f[:, 2]], 1),
            np.stack([A, B, D], 1),
        ]
    )
    net.add(np.array(c) + m * r, m, T, col)
