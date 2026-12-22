"""Zettel, Glocken und Perlenkette"""

import numpy as np
from scipy.ndimage import gaussian_filter1d

from held_form import normalen, nz
from sdf import F, V, rot, st
from ..form import R, SB, o_
from ..grund import HANG, KOPF, KP, anker, baue, dreh, netz_uv, setzen, vorlage, zusammen
from ..ruestung import huelle
from ..werk import fest, glatt_w, quaste, seil, teil


def zettel(p, L, b, k, seed, w, richt=None):
    """Papierstreifen, hängt an p nach unten"""
    g = np.random.RandomState(seed)
    n, m = 9, 22
    u, v = np.meshgrid(np.linspace(-0.5, 0.5, n), np.linspace(0, 1, m), indexing="ij")
    u, v = u.ravel(), v.ravel()
    a = g.uniform(0, 6.28) if richt is None else richt
    tw = a + g.normal(0, 0.5) * v + 0.25 * np.sin(v * 5 + a)
    roll = g.uniform(-0.35, 0.35)
    X_ = np.stack([np.cos(tw), 0 * tw, np.sin(tw)], 1)
    Z_ = np.stack([-np.sin(tw), 0 * tw, np.cos(tw)], 1)
    P = (
        np.asarray(p)
        + X_ * (u * b)[:, None]
        + V(0, -1, 0) * (v * L)[:, None]
        + Z_
        * (
            L * (0.10 * np.sin(v * 4.2 + seed) * v + roll * v**3 * 0.35)
            + 0.10 * b * np.cos(u * 3.1 * 2) * (0.4 + v)
            + 0.004 * nz(np.c_[u * 2, v * 5, 0 * u + seed], 1, 3)
        )[:, None]
    )
    T = netz_uv(n, m)
    h = (
        0.97
        + 0.05 * nz(np.c_[u * 7 + seed, 0 * u, 0 * u], 1, 3, 0.6)
        - (0.30 * st(0.10, 0.0, np.abs(u - g.uniform(-0.3, 0.3))) if g.rand() < 0.5 else 0)
    )
    T = T[(v < h)[T].all(1)].astype(np.uint32)
    N = normalen(P, T)
    uv = np.stack([((k % 4) + 0.5 + u * 0.86) / 4, ((k // 4 % 2) + 0.02 + v * 0.96) / 2], 1)
    i, j = np.unique(T, return_inverse=True)
    return teil(
        "o_papier",
        P[i].astype(F),
        N[i],
        j.reshape(-1, 3).astype(np.uint32),
        w,
        uv[i],
        0.5 + 0.3 * nz(P[i], 20, 2, s=seed),
    )


@baue
def behang(z):
    out = []
    g = np.random.RandomState(17)
    for i, (s, k, t, L, a) in enumerate(HANG):
        if z and s < 0 and (k in (3, 4) or k == 0 and t > 0.45):
            continue
        n = "hang" + chr(97 + i)
        p = anker(s, k, t)
        w = lambda P, n=n, p=p, L=L: R.sheet_weights(n, np.zeros(len(P)), np.clip((p[1] - P[:, 1]) / L, 0, 1))
        l = L - (0.05 if "g" in a else 0.03 if "j" in a else 0)
        out.append(
            seil(
                np.stack(
                    [
                        p[0] + 0.0015 * np.sin(np.linspace(0, 9, 40)),
                        p[1] - np.linspace(-0.004, l, 40),
                        np.full(40, p[2]),
                    ],
                    1,
                ),
                0.0019,
                w,
                litzen=2,
            )
        )
        if "g" in a:
            out += setzen(vorlage("glocke"), rot("y", g.uniform(0, 90)), p - V(0, l, 0), 1.05, w)
        if "j" in a:
            out += setzen(vorlage("scheibe"), rot("y", g.uniform(0, 180)), p - V(0, l - 0.006, 0), 1.0, w) + quaste(
                p - V(0, l + 0.036, 0), 0.07, 90, 0.0065, w, i
            )
        if "w" in a:
            out += [
                q_
                for h in (0.35, 0.47, 0.57)
                for q_ in setzen(
                    vorlage("wirbel"), dreh((0, 1, 0), (np.cos(h * 30), 0, np.sin(h * 30))), p - V(0, L * h, 0), 0.85, w
                )
            ]
        if "z" in a:
            [
                out.append(zettel(p - V(0, L * h, 0), g.uniform(0.10, 0.15), 0.034, g.randint(0, 8), i * 7 + j, w))
                for j, h in enumerate((0.12, 0.30) if len(a) > 1 else (0.05, 0.22, 0.55))
            ]
    # Schnüre zwischen den Sprossen, daran Zettel
    for i, (a, b, d) in enumerate(
        (
            ((-1, 0, 0.42), (-1, 3, 0.35), 0.07),
            ((-1, 0, 0.60), (-1, 5, 0.35), 0.05),
            ((-1, 1, 0.6), (-1, 2, 0.55), 0.06),
            ((1, 0, 0.45), (1, 1, 0.75), 0.09),
            ((1, 2, 0.7), (1, 3, 0.45), 0.06),
        )
    ):
        if z and i < 2:
            continue
        p, q = anker(*a), anker(*b)
        t = np.linspace(0, 1, 40)[:, None]
        W = p * (1 - t) + q * t - V(0, d, 0) * 4 * t * (1 - t)
        out.append(seil(W, 0.0021, KOPF, litzen=2))
        [
            out.append(
                zettel(
                    W[int(h * 39)] - V(0, 0.001, 0),
                    g.uniform(0.07, 0.115),
                    0.028,
                    g.randint(0, 8),
                    90 + i * 5 + j,
                    KOPF,
                    np.arctan2(*(q - p)[[2, 0]]) + g.normal(0, 0.3),
                )
            )
            for j, h in enumerate((0.25, 0.5, 0.74))
        ]
    return zusammen(out)


@baue
def perlen(z):
    """Kette aus Wirbeln um Hals und Brust, kleinere am linken Handgelenk"""
    S = huelle(0.022)
    [S.ell(SB * V(s, 1, 1), (0.08, 0.08, 0.09), 0.05) for s in (-1, 1)]
    S.kurve([(0, 1.44, 0.04), (0, 1.60, -0.005)], [0.080, 0.050], 0.04)
    a = np.linspace(0, 2 * np.pi, 300)
    c = (1 + np.cos(a)) / 2
    P = np.stack(
        [0.125 * np.sin(a) * (1 + 0.10 * np.sin(a * 2 + 1)), 1.502 - 0.372 * c**1.25, -0.175 * np.cos(a) + 0.03], 1
    ).astype(F)
    for _ in range(40):
        d = S(P)
        G = np.stack([S(P + e) - S(P - e) for e in np.eye(3, dtype=F) * 0.002], 1)
        G /= np.linalg.norm(G, axis=1)[:, None]
        P = P - G * (d - 0.015)[:, None] * 0.6
        P = np.stack([gaussian_filter1d(P[:, k], 2, mode="wrap") for k in range(3)], 1).astype(F)
    if z:
        k = (a > 0.55) & (a < 6.1)
        P, G = P[k], G[k]
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    n = int(L[-1] / 0.0205)
    out = [seil(P, 0.0022, glatt_w(["chest", "spine", "neck", "clav"], 0.05), litzen=2)]
    g = np.random.RandomState(1)
    w = glatt_w(["chest", "spine"], 0.05)
    for i in range(n):
        k = np.searchsorted(L, (i + 0.5) * L[-1] / n).clip(1, len(P) - 2)
        out += setzen(
            vorlage("wirbel"),
            dreh(P[k + 1] - P[k - 1], G[k] + g.normal(0, 0.16, 3)),
            P[k],
            (0.86 + 0.24 * np.sin(np.pi * i / n) ** 0.5) * g.uniform(0.92, 1.08),
            w,
        )
    p = KP
    w = lambda q: R.sheet_weights("kette", np.zeros(len(q)), np.clip((p[1] - q[:, 1]) / 0.30, 0, 1))
    t = np.linspace(0, 1, 60)
    x = 0.016 * np.sin(np.pi * np.minimum(t * 1.05, 1))
    W_ = np.r_[
        np.stack([p[0] + x, p[1] - 0.23 * t, 0 * t + p[2]], 1),
        np.stack([p[0] - x, p[1] - 0.23 * t, 0 * t + p[2] + 0.004], 1)[::-1],
    ]
    out += [seil(W_[:60], 0.0014, w, litzen=2), seil(W_[60:], 0.0014, w, litzen=2)]
    for i in range(34):
        m = int((i + 0.5) / 34 * 119)
        out += setzen(
            vorlage("wirbel"),
            dreh(W_[min(m + 1, 119)] - W_[max(m - 1, 0)], g.normal(0, 1, 3) + V(0, 0, 1.5)),
            W_[m],
            0.50,
            w,
        )
    q = p - V(0, 0.235, 0)
    out += setzen(vorlage("scheibe"), rot("y", 20), q + V(0, 0.006, 0), 0.9, w) + quaste(
        q - V(0, 0.032, 0), 0.075, 100, 0.0065, w, 5
    )
    u = np.linspace(0, 4 * np.pi, 90)
    m = lambda P: P * V(-1, 1, 1)
    c0 = R.W - R.d * 0.012
    Q = (
        c0
        + R.d * (0.010 * (u / 12.6) - 0.01)[:, None]
        + (o_ * np.cos(u)[:, None] + V(0, 0, 1) * np.sin(u)[:, None]) * 0.0275
    )
    f = lambda P: fest(P, fore_l=1.0)
    out.append(seil(m(Q), 0.0014, f, litzen=2))
    [
        out.extend(
            setzen(vorlage("wirbel"), dreh(m(Q[min(k + 1, 89)] - Q[max(k - 1, 0)]), m(Q[k] - c0)), m(Q[k]), 0.5, f)
        )
        for k in range(1, 90, 3)
    ]
    return zusammen(out)
