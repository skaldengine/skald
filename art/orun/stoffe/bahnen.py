"""Stola vorn und Banner rund um die Hüfte"""

import numpy as np

from held_form import normalen, nz
from sdf import F, V, st
from ..form import R
from ..grund import SR, baue, nah, netz_uv, robe, rock_w, tuch, zusammen
from ..werk import aussen, fransen, rand_glatt, stoffnetz
from .rand import loecher, saum, stoffe


def streifen(f, w, L, b, spalte, seed, z, fein=(16, 110)):
    """Schmale Stoffbahn auf einer Fläche f(x quer in m, v 0..1 längs, Abstand) → Punkte"""
    g = np.random.RandomState(seed)
    n, m = fein
    u, v = np.meshgrid(np.linspace(-0.5, 0.5, n), np.linspace(0, 1, m), indexing="ij")
    u, v = u.ravel(), v.ravel()
    a = g.uniform(0, 6.28, 4)
    x = u * b * (1 - 0.16 * v * (0.5 + 0.5 * np.sin(v * 7 + a[0]))) + 0.018 * np.sin(v * 3.3 + a[1]) * v
    o = (
        0.006
        + 0.012 * v
        + 0.010 * np.sin(u * 7.5 + a[2] + v * 2.2) * (0.25 + v)
        + 0.007 * np.sin(v * 11 + a[3] + u * 2) * v
    )
    P = f(x, v, o)
    T = netz_uv(n, m)
    h = (
        0.95
        - (g.uniform(0.1, 0.45) if z else 0)
        + 0.06 * nz(np.stack([u * 9 + seed, 0 * u, 0 * u], 1), 1, 4, 0.62, seed)
        - g.uniform(0.08, 0.35) * np.clip(1 - np.abs(u - g.uniform(-0.3, 0.3)) / 0.05, 0, 1)
    )
    r = 0.5 - np.abs(u) > 0.02 * nz(np.stack([v * 30, np.sign(u), 0 * u], 1), 1, 4, 0.6, seed)
    T = T[((v < h) & r)[T].all(1)]
    i, j = np.unique(T, return_inverse=True)
    T = j.reshape(-1, 3).astype(np.uint32)
    P, u, v = P[i].astype(F), u[i], v[i]
    P, u, v = rand_glatt(P, T, (u, v), n=4)
    N = normalen(P, T)
    N /= np.linalg.norm(N, axis=1)[:, None].clip(1e-9)
    P, N, T = aussen(P, N, T, P * V(0, 1, 0))
    uv = np.stack([(spalte + 0.5 + u * 0.96) / 4, v * min(L / 0.62, 1) * 0.98 + 0.01], 1)
    W = w(P, u * b, v)
    return stoffe(P, N, T, W, u, v, z, seed, [("o_banner", np.ones(len(T), bool), uv)], 0.62) + fransen(
        P, T, u, v, nah(P, W), "o_faden3", seed, 0.022, lambda v: v > 0.4, 500
    )


def vorn_w(u, v):
    """Stola: zwischen Hüfte und beiden Schienbeinen gespannt, so bleibt sie auch in der Hocke gerade; das
    Ende der vorderen Bahn gibt etwas Schwung"""
    v = np.clip(v, 0, 1)
    f = lambda a: np.full(len(v), R.i[a])
    c = 0.30 * st(0.10, 0.95, v)
    k = np.clip((v - 0.10) / 0.80, 0, 1) ** 1.15 * (1 - c) / 2
    return np.stack([f("hips"), f("skirt_0_%d" % (SR - 1)), f("shin_l"), f("shin_r")], 1).astype(np.uint8), np.stack(
        [1 - c - 2 * k, c, k, k], 1
    ).astype(F)


@baue
def bahnen(z):
    """Stola vorn und Banner rund um die Hüfte"""
    q = tuch("stola").copy()
    th = np.arctan2(q[..., 0], -(q[..., 2] - 0.015))
    r = np.hypot(q[..., 0], q[..., 2] - 0.015)
    g = robe(th, q[..., 1], 0.010)
    k = np.maximum(r, np.hypot(g[..., 0], g[..., 2] - 0.015)) / r
    q[..., 0] *= k
    q[..., 2] = (q[..., 2] - 0.015) * k + 0.015
    U, W_ = np.meshgrid(np.linspace(0, 1, q.shape[0]), np.linspace(0, 1, q.shape[1]), indexing="ij")
    s_ = U + 0.07 * np.sin(W_ * 3.1 + 0.6)
    fa = 0.5 + 0.5 * np.sin(s_ * 2 * np.pi * 2.2 + 0.7 + 0.5 * np.sin(W_ * 4))
    q[..., 2] -= (0.012 * fa**1.4 + 0.005 * (0.5 + 0.5 * np.sin(s_ * 2 * np.pi * 4.7 + 2 + W_ * 2))) * st(
        0.04, 0.55, W_
    )
    f = saum(z, 0.955, 0.50, 11, 5)
    P, N, T, u, v = stoffnetz(
        q, 1.6, False, (0.2, 0.9), None, None, maske=lambda u, v, P: f(u, v) & loecher(u, v, 0.70 - 0.2 * v, 3)
    )
    P, N, T = aussen(P, N, T, P * V(1, 1, 0))
    w = vorn_w(u, v)
    out = stoffe(
        P,
        N,
        T,
        w,
        u,
        v,
        z,
        1,
        [("o_banner", np.ones(len(T), bool), np.stack([(0.02 + u * 0.96) / 4 + 0.5, v * 0.98 + 0.01], 1))],
        0.66,
    ) + fransen(P, T, u, v, nah(P, w), "o_faden3", 7, 0.030, lambda v: v > 0.3, 600)
    for i, (t0, y0, L, b, sp) in enumerate(
        (
            (-17, 1.01, 0.62, 0.085, 1),
            (21, 1.0, 0.70, 0.095, 0),
            (44, 0.995, 0.46, 0.070, 3),
            (92, 1.0, 0.74, 0.10, 2),
            (128, 1.0, 0.55, 0.08, 1),
            (163, 1.0, 0.82, 0.11, 0),
            (188, 1.0, 0.60, 0.09, 3),
            (266, 1.0, 0.72, 0.09, 0),
        )
    ):

        def haengt(x, v, o, t0=t0, y0=y0, L=L):
            y = y0 - v * L
            c = robe(np.full(len(v), np.radians(t0)), y, 0.012)
            r = np.hypot(c[:, 0], c[:, 2] - 0.015)
            return robe(np.radians(t0) + x / r, y, 0.012 + o)

        out += streifen(haengt, lambda P, x, v: rock_w(P), L, b, sp, 30 + i, z)
    return zusammen(out)
