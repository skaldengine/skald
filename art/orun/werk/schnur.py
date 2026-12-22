"""Schnüre, Seile, Riemen und Troddeln"""

import numpy as np

from held_form import Form, normalen, nz
from sdf import F, V
from .gewicht import teil
from .gussteil import gussteil


def schnuere(weg, r, w, up=None, seiten=6, flach=1.0, mat="o_schnur", seed=0, spitz=False, uvs=0.02, belag=None):
    """Viele gleich lange Schläuche auf einmal: weg (n, k, 3), w = Gewichte je Schlauch (n,4) oder je Punkt (n·k,4)"""
    n, k = weg.shape[:2]
    t = np.gradient(weg, axis=1)
    t /= np.linalg.norm(t, axis=2)[..., None].clip(1e-9)
    u = np.broadcast_to(
        np.asarray((0, 0, 1.0) if up is None else up, float)[:, None]
        if np.ndim(up) == 2
        else np.asarray((0, 0, 1.0) if up is None else up, float),
        weg.shape,
    )
    s = np.cross(t, u)
    s /= np.linalg.norm(s, axis=2)[..., None].clip(1e-6)
    b = np.cross(s, t)
    a = np.arange(seiten + 1) / seiten * 2 * np.pi
    rr = (
        np.broadcast_to(np.asarray(r, float), (n, k))
        if np.ndim(r) != 1 or len(np.atleast_1d(r)) != k
        else np.broadcast_to(r, (n, k))
    )
    if seiten == 2:
        P = np.stack([weg - s * rr[..., None], weg + s * rr[..., None]], 2).reshape(-1, 3)
        N = np.repeat(b, 2, 1).reshape(-1, 3)
        N *= np.sign((N * np.repeat(u.reshape(-1, 3), 2, 0)).sum(1) + 1e-9)[:, None]
        i = np.arange(k - 1) * 2
        T = np.r_[np.stack([i, i + 1, i + 3], 1), np.stack([i, i + 3, i + 2], 1)]
        uv = np.stack(
            [
                np.tile([0.2, 0.8], n * k),
                np.repeat(np.tile(np.linspace(0, 1, k), n) + np.repeat(np.random.RandomState(seed).rand(n), k), 2)
                * 0.3,
            ],
            1,
        )
        J, W = w
        f = k * 2 if len(J) == n else 2
        return teil(
            mat,
            P.astype(F),
            N.astype(F),
            (T[None] + np.arange(n)[:, None, None] * k * 2).reshape(-1, 3).astype(np.uint32),
            (np.repeat(J, f, 0), np.repeat(W, f, 0)),
            uv.astype(F),
            np.repeat(np.random.RandomState(seed + 1).uniform(0.2, 0.7, n), k * 2),
            None if belag is None else np.repeat(np.broadcast_to(belag, (n, k)).ravel(), 2),
        )
    q = s[:, :, None] * np.cos(a)[:, None] + b[:, :, None] * np.sin(a)[:, None] * flach
    P = (weg[:, :, None] + q * rr[:, :, None, None]).reshape(-1, 3)
    N = s[:, :, None] * np.cos(a)[:, None] * flach + b[:, :, None] * np.sin(a)[:, None]
    N = (N / np.linalg.norm(N, axis=-1)[..., None].clip(1e-9)).reshape(-1, 3)
    m = seiten + 1
    i = (np.arange(k - 1)[:, None] * m + np.arange(seiten)[None]).ravel()
    T = np.r_[np.stack([i, i + m + 1, i + m], 1), np.stack([i, i + 1, i + m + 1], 1)]
    if (np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]]) * N[T[:, 0]]).sum() < 0:
        T = T[:, ::-1]
    TT = (T[None] + np.arange(n)[:, None, None] * k * m).reshape(-1, 3).astype(np.uint32)
    L = (
        np.concatenate([np.zeros((n, 1)), np.cumsum(np.linalg.norm(np.diff(weg, axis=1), axis=2), 1)], 1)
        + np.random.RandomState(seed).rand(n)[:, None]
    )
    uv = np.stack(
        [np.broadcast_to(np.arange(m) / seiten, (n, k, m)), np.broadcast_to((L / uvs * 0.16)[..., None], (n, k, m))], -1
    ).reshape(-1, 2)
    J, W = w
    f = k * m if len(J) == n else m
    return teil(
        mat,
        P.astype(F),
        N.astype(F),
        TT,
        (np.repeat(J, f, 0), np.repeat(W, f, 0)),
        uv.astype(F),
        np.repeat(np.random.RandomState(seed + 1).uniform(0.2, 0.7, n), k * m),
        None if belag is None else np.repeat(np.broadcast_to(belag, (n, k)).ravel(), m),
    )


def seil(P, r, w, litzen=3, gang=5.2, mat="o_schnur", n=None, seed=0):
    """Geschlagenes Seil aus Litzen entlang der Punkte"""
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    n = n or max(int(L[-1] / (r * 0.55)), 8)
    s = np.linspace(0, L[-1], n)
    q = np.stack([np.interp(s, L, np.asarray(P)[:, k]) for k in range(3)], 1)
    t = np.gradient(q, axis=0)
    t /= np.linalg.norm(t, axis=1)[:, None]
    u = np.cross(t, V(0.31, 0.9, 0.29))
    u /= np.linalg.norm(u, axis=1)[:, None]
    v = np.cross(t, u)
    weg = np.stack(
        [
            q
            + (
                u * np.cos(s / r / gang * 2 * np.pi + k * 2 * np.pi / litzen)[:, None]
                + v * np.sin(s / r / gang * 2 * np.pi + k * 2 * np.pi / litzen)[:, None]
            )
            * r
            * 0.52
            for k in range(litzen)
        ]
    )
    J, W = w(q.astype(F))
    return schnuere(
        weg,
        r * 0.54,
        (np.tile(J, (litzen, 1)), np.tile(W, (litzen, 1))),
        up=(0.2, 0.1, 0.97),
        seiten=8,
        mat=mat,
        seed=seed,
        uvs=r * 4,
    )


def band(P, N, breite, dicke, w, mat, zu=False, uvs=0.24, B=None, kanten=0.3):
    """Riemen: P Mittellinie, N Außenrichtung; Querschnitt mit gerundeten Kanten"""
    P = np.asarray(P, float)
    N = np.asarray(N, float)
    t = np.gradient(P, axis=0) if not zu else (np.roll(P, -1, 0) - np.roll(P, 1, 0))
    t /= np.linalg.norm(t, axis=1)[:, None]
    N = N - t * (N * t).sum(1)[:, None]
    N /= np.linalg.norm(N, axis=1)[:, None]
    s = np.cross(N, t)
    br = np.broadcast_to(breite, len(P))
    prof = np.array(
        [
            (-1, 0),
            (-1, 0.55),
            (-0.96, 0.88),
            (-0.88, 1.0),
            (-0.5, 1.03),
            (0, 1.05),
            (0.5, 1.03),
            (0.88, 1.0),
            (0.96, 0.88),
            (1, 0.55),
            (1, 0),
            (0, -0.02),
        ]
    )
    m = len(prof)
    n = len(P)
    Q = (
        (P[:, None] + s[:, None] * prof[None, :, :1] * br[:, None, None] / 2 + N[:, None] * prof[None, :, 1:] * dicke)
        .reshape(-1, 3)
        .astype(F)
    )
    i = np.arange(n if zu else n - 1)[:, None]
    j = np.arange(m)[None]
    a = (i * m + j).ravel()
    b = (((i + 1) % n) * m + j).ravel()
    c = (((i + 1) % n) * m + (j + 1) % m).ravel()
    d = (i * m + (j + 1) % m).ravel()
    T = np.r_[np.stack([a, b, c], 1), np.stack([a, c, d], 1)].astype(np.uint32)
    if (
        np.cross(Q[T[:, 1]] - Q[T[:, 0]], Q[T[:, 2]] - Q[T[:, 0]])
        * (Q[T[:, 0]] - np.repeat(P + N * dicke * 0.5, m, 0)[T[:, 0]])
    ).sum() < 0:
        T = T[:, ::-1]
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    uv = np.stack([np.repeat(L, m) / uvs, np.tile(prof[:, 0] * 0.5 + 0.5, n) * 0.5], 1)
    return teil(
        mat,
        Q,
        normalen(Q, T),
        T,
        w,
        uv,
        np.clip(0.42 + 0.25 * nz(Q, 14, 3, s=6) + kanten * np.tile((np.abs(prof[:, 0]) > 0.9) * 1.0, n), 0, 1),
    )


def quaste(p, L, n, r, w, seed, mat="o_quaste"):
    """Troddel: gewickelter Kopf und hängende Fäden"""
    g = np.random.RandomState(seed)
    a = g.uniform(0, 2 * np.pi, n)
    q = np.sqrt(g.rand(n)) * r * 0.7
    t = np.linspace(0, 1, 6)
    D = np.stack([np.cos(a), 0 * a, np.sin(a)], 1)
    weg = (
        p
        + D[:, None] * (q[:, None] * (0.7 + 0.75 * t[None] ** 1.2) + g.normal(0, 0.0012, (n, 1)) * t)[..., None]
        + V(0, -1, 0) * (t[None] * L * g.uniform(0.8, 1.08, (n, 1)))[..., None]
    )
    J, W = w(p[None].astype(F))
    K = Form(False)
    K.ell(p, (r * 0.95, r * 1.05, r * 0.95))
    K.ring(p - V(0, r * 0.95, 0), (0, 1, 0), r * 0.72, r * 0.22, r * 0.1)
    return [
        schnuere(
            weg, np.linspace(0.0009, 0.0005, 6), (np.repeat(J, n, 0), np.repeat(W, n, 0)), seiten=3, mat=mat, seed=seed
        )
    ] + gussteil(
        K,
        (p - r * 2.4, p + r * 2.4),
        0.0009,
        1600,
        {0: "o_bronze"},
        lambda P: (np.repeat(J, len(P), 0), np.repeat(W, len(P), 0)),
    )
