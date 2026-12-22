"""Lamellen: jede ein eigenes, leicht anderes Stück mit Schnüren"""

import numpy as np

from held_form import normalen, nz
from sdf import F, V, st
from .flaeche import ring_auf
from .gewicht import teil
from .schnur import schnuere


def _lam():
    u = np.array([-1, -0.95, -0.84, -0.45, 0, 0.45, 0.84, 0.95, 1.0])
    v = np.array([0, 0.025, 0.08, 0.28, 0.52, 0.70, 0.82, 0.91, 0.965, 0.990, 1.0])
    return np.meshgrid(u, v, indexing="ij")


def verkanten(X, Y, g, n, Z):
    """leicht verkantet, einzelne stehen ab"""
    a = g.normal(0, 0.034, n)
    c, s = np.cos(a)[:, None], np.sin(a)[:, None]
    X, Y = X * c + Y * s, Y * c - X * s
    k = g.normal(0, 0.042, n) + (g.rand(n) > 0.93) * g.uniform(0.03, 0.12, n)
    c, s = np.cos(k)[:, None], np.sin(k)[:, None]
    Y, Z = Y * c + Z * s, Z * c - Y * s
    g1 = g.normal(0, 0.045, n)
    c, s = np.cos(g1)[:, None], np.sin(g1)[:, None]
    X, Z = X * c + Z * s, Z * c - X * s
    return X, Y, Z


def plattenform(C, X, Y, B, H, r, rund, t, g, n, Z, U, Vv):
    """Umriss: unten rund, oben gekappt; v = 0 oben"""
    d = np.clip((Vv - (1 - rund)) / rund, 0, 1)
    br = np.sqrt(np.clip(1 - (d * 0.94) ** 2.6, 0, 1))
    d2 = np.clip((0.07 - Vv) / 0.07, 0, 1)
    br = br * (1 - 0.10 * d2 * d2)
    x = U * br
    e = np.minimum(1 - np.abs(U), np.minimum(Vv, (1 - Vv)) * 1.6)
    fase = np.clip(e / 0.085, 0, 1) ** 0.8
    P = []
    x0 = x.ravel()[None] * B[:, None] / 2
    y0 = (0.5 - Vv.ravel()[None]) * H[:, None]
    z0 = (
        -(x0**2) / (2 * np.broadcast_to(r, n)[:, None])
        + (t * (0.15 + 0.85 * fase)).ravel()[None]
        + 0.0011 * np.exp(-((U.ravel() / 0.13) ** 2))[None] * (fase.ravel()[None])
        - 0.0012 * ((Vv.ravel() - 0.5) ** 2 * 4)[None] * g.uniform(-0.6, 1.4, n)[:, None]
    )
    P = C[:, None] + X[:, None] * x0[..., None] + Y[:, None] * y0[..., None] + Z[:, None] * z0[..., None]
    Q = P - Z[:, None] * (z0 + (x0**2) / (2 * np.broadcast_to(r, n)[:, None]) + 0.0006)[..., None]
    return x, fase, P, Q


def plattennetz(Z, nu, nv, P, Q):
    """Dreiecke von Vorderseite, Rand und Rückseite. Die Rückseite nutzt die Ecken des Rands"""
    i = np.arange((nu - 1) * nv).reshape(nu - 1, nv)[:, :-1].ravel()
    T0 = np.r_[np.stack([i, i + nv, i + nv + 1], 1), np.stack([i, i + nv + 1, i + 1], 1)]
    m = nu * nv
    # Rand und Rückseite teilen sich die Ecken mit der Vorderseite: sonst lässt sich die Platte
    # für Ferne und Strahlen nicht vereinfachen
    rand = np.r_[
        np.arange(nu) * nv,
        (nu - 1) * nv + np.arange(1, nv),
        np.arange(nu - 2, -1, -1) * nv + nv - 1,
        np.arange(nv - 2, 0, -1),
    ]
    l = len(rand)
    r2 = np.roll(rand, -1)
    un = np.arange(l) + m
    u2 = np.roll(un, -1)
    T1 = np.r_[np.stack([rand, un, u2], 1), np.stack([rand, u2, r2], 1)]
    li = np.r_[m, m + l - np.arange(1, nv - 1), m + l - (nv - 2) - 1]
    re_ = m + nu - 1 + np.arange(nv)
    T2 = np.r_[np.stack([li[:-1], li[1:], re_[1:]], 1), np.stack([li[:-1], re_[1:], re_[:-1]], 1)]
    pos = np.concatenate([P, Q[:, rand]], 1)
    k_ = pos.shape[1]
    p0 = pos[0]
    kreuz = lambda T: np.cross(p0[T[:, 1]] - p0[T[:, 0]], p0[T[:, 2]] - p0[T[:, 0]])
    T0 = T0 if (kreuz(T0) @ Z[0]).mean() > 0 else T0[:, ::-1]
    T1 = T1 if (kreuz(T1) * (p0[T1].mean(1) - P[0].mean(0))).sum() > 0 else T1[:, ::-1]
    T2 = T2 if (kreuz(T2) @ Z[0]).mean() < 0 else T2[:, ::-1]
    T = np.r_[T0, T1, T2]
    return rand, l, pos, k_, T


def schnurstege(C, X, Y, B, H, r, seed, t, schnur, oben, g, n, Z, J, W, out):
    """Je Platte zwei Paar Schnurstege, die in den Löchern verschwinden, dazu die Querschnur"""
    if schnur:
        # je Platte zwei Paar Schnurstege, die in den Löchern verschwinden, dazu die Querschnur
        wege = []
        ww = []
        for sx in (-0.52, 0.52):
            for y1, y2 in ((0.10, 0.24), (0.62, 0.80))[0 if oben else 1 :]:
                t_ = np.linspace(0, 1, 5)
                y = (0.5 - (y1 + (y2 - y1) * t_))[None] * H[:, None]
                xx = (sx * B / 2)[:, None] + g.normal(0, 0.0003, (n, 1))
                zz = (
                    t
                    + 0.0004
                    - xx**2 / (2 * np.broadcast_to(r, n)[:, None])
                    + np.sin(t_ * np.pi)[None] ** 0.5 * 0.0017
                    - 0.0012 * (t_ * 0 + 1) * (np.abs(t_ - 0.5) > 0.49)
                )
                wege.append(
                    C[:, None] + X[:, None] * xx[..., None] + Y[:, None] * y[..., None] + Z[:, None] * zz[..., None]
                )
                ww.append((J, W))
        weg = np.concatenate(wege)
        out.append(
            schnuere(
                weg,
                0.00135,
                (np.concatenate([a[0] for a in ww]), np.concatenate([a[1] for a in ww])),
                up=np.tile(Z, (len(wege), 1)),
                flach=0.72,
                seiten=5,
                seed=seed,
            )
        )


def lamellen(C, X, Y, B, H, r, seed, rund=0.42, t=0.0024, w=None, mat="o_lamelle", schnur=True, oben=False):
    """Platten an den Punkten C (Mitte), X Breitenrichtung, Y nach oben, B/H Maße, r Krümmungsradius der
    Unterlage. Jede Platte ist ein eigenes, leicht anderes Stück und hängt starr an ihren Knochen"""
    g = np.random.RandomState(seed)
    n = len(C)
    Z = np.cross(X, Y)
    U, Vv = _lam()
    nu, nv = U.shape
    B = np.broadcast_to(B, n) * g.uniform(0.95, 1.03, n)
    H = np.broadcast_to(H, n) * g.uniform(0.97, 1.03, n)
    X, Y, Z = verkanten(X, Y, g, n, Z)
    x, fase, P, Q = plattenform(C, X, Y, B, H, r, rund, t, g, n, Z, U, Vv)
    rand, l, pos, k_, T = plattennetz(Z, nu, nv, P, Q)
    TT = (T[None] + np.arange(n)[:, None, None] * k_).reshape(-1, 3).astype(np.uint32)
    PP = pos.reshape(-1, 3).astype(F)
    NN = normalen(PP, TT)
    z = g.randint(0, 16, n)
    sp = np.where(g.rand(n) > 0.5, 1, -1)[:, None]
    uv0 = np.stack(
        [
            (x.ravel()[None] * sp * 0.46 + 0.5 + (z % 4)[:, None]) / 4,
            (Vv.ravel()[None] * 0.92 + 0.04 + (z // 4)[:, None]) / 4,
        ],
        -1,
    )
    uv = np.concatenate([uv0, uv0[:, rand]], 1).reshape(-1, 2)
    J, W = w(C)
    JJ, WW = np.repeat(J, k_, 0), np.repeat(W, k_, 0)
    kante = np.concatenate([np.clip(1 - fase.ravel() * 1.05, 0, 1), np.ones(l) * 0.6])
    out = [
        teil(
            mat,
            PP,
            NN,
            TT,
            (JJ, WW),
            uv,
            (np.repeat(g.uniform(0.25, 0.62, n), k_) + 0.30 * np.tile(kante, n)).clip(0, 1),
            np.clip(
                0.85 * st(-0.02, 0.45, nz(PP, 21, 4, 0.6, 9) + np.repeat(g.uniform(-0.25, 0.35, n), k_))
                + 0.55 * st(0.80, 1.0, np.tile(np.concatenate([Vv.ravel(), Vv.ravel()[rand]]), n)),
                0,
                0.95,
            ),
        )
    ]
    schnurstege(C, X, Y, B, H, r, seed, t, schnur, oben, g, n, Z, J, W, out)
    return out


def reihe(f, y, off, s, B, H, seed, w, neig=0.10, **k):
    """Lamellen an den Bogenlängen s einer Fläche; neig kippt den unteren Rand über die nächste Reihe"""
    th = ring_auf(f, y, off)[0](s)
    e = 0.01
    P = f(th, np.full(len(th), y), off + 0.0016 * (np.arange(len(th)) % 2))
    X_ = f(th + e, np.full(len(th), y), off) - f(th - e, np.full(len(th), y), off)
    X_ /= np.linalg.norm(X_, axis=1)[:, None]
    Y = f(th, np.full(len(th), y + 0.01), off) - f(th, np.full(len(th), y - 0.01), off)
    Y /= np.linalg.norm(Y, axis=1)[:, None]
    Z = np.cross(X_, Y)
    aus = P * V(1, 0, 1)
    m = (Z * aus).sum(1) < 0
    X_[m] *= -1
    Z[m] *= -1
    c_, s_ = np.cos(neig), np.sin(neig)
    Y = Y * c_ - Z * s_
    return lamellen(P.astype(F), X_, Y, B, H, 0.16, seed, w=w, **k)
