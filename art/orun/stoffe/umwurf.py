"""Umhang und Ärmel"""

import numpy as np
from scipy.ndimage import gaussian_filter1d, map_coordinates

from sdf import V, st
from ..form import R
from ..grund import aermel_netz, baue, nah, tuch, zusammen
from ..werk import aussen, fransen, spiegel, stoffnetz
from .bahnen import streifen
from .rand import loecher, saum, stoffe


@baue
def umhang_(z):
    q = tuch("umhang")
    f = saum(z, 0.955, 0.55, 21, 11)
    riss = (
        (0.13, 0.30, 0.007),
        (0.27, 0.45, 0.005),
        (0.41, 0.22, 0.009),
        (0.58, 0.38, 0.006),
        (0.72, 0.28, 0.005),
        (0.86, 0.50, 0.006),
    )

    def m(u, v, P):
        h = f(u, v) & loecher(u, v, 0.62 - 0.25 * v, 17)
        for a, t, b in riss:
            h = h & ~((v > 1 - t) & (np.abs(u - a - 0.012 * np.sin(v * 25 + a * 9)) < b * st(1 - t, 1, v)))
        return h

    P, N, T, u, v = stoffnetz(q, 1.3, False, (1.5, 1.44), None, None, maske=m)
    P, N, T = aussen(P, N, T, P * V(1, 1, 0))
    w = R.sheet_weights("cape", u, v)
    b = (0.34 + 0.42 * v) * 2
    s = (u - 0.5) * b
    r_ = b / 2 - np.abs(s)
    kante = r_[T].mean(1) < 0.060
    out = stoffe(
        P,
        N,
        T,
        w,
        u,
        v,
        z,
        9,
        [
            ("o_seide", ~kante, np.stack([s / 0.32, v * 1.44 / 0.32], 1)),
            ("o_borte", kante, np.stack([v * 1.44 / 0.24, np.clip(0.5 - 0.5 * r_ / 0.12, 0, 0.5)], 1)),
        ],
        0.64,
    ) + fransen(P, T, u, v, nah(P, w), "o_faden2", 3, 0.028, lambda v: v > 0.4, 560)
    # Bannerstreifen über dem Umhang
    G = gaussian_filter1d(q, 3, axis=0, mode="nearest")
    Nn = np.cross(np.gradient(G, axis=0), np.gradient(G, axis=1))
    Nn /= np.linalg.norm(Nn, axis=2)[..., None].clip(1e-9)
    Nn *= np.sign((Nn * (G * V(1, 0, 1))).sum(-1).mean())
    mc = lambda A, a, b_: np.stack([map_coordinates(A[..., k], [a, b_], order=1, mode="nearest") for k in range(3)], -1)
    for i, (u0, v0, v1, b, sp) in enumerate(
        (
            (0.10, 0.02, 0.74, 0.10, 0),
            (0.30, 0.03, 0.93, 0.115, 2),
            (0.52, 0.02, 0.66, 0.10, 1),
            (0.70, 0.03, 0.88, 0.11, 0),
            (0.90, 0.02, 0.62, 0.09, 3),
        )
    ):

        def lage(x, v, u0=u0, v0=v0, v1=v1):
            vv = v0 + (v1 - v0) * v
            return np.clip(u0 + x / ((0.34 + 0.42 * vv) * 2), 0, 1), vv

        def F_(x, v, o, lage=lage):
            a, c = lage(x, v)
            return (
                mc(G, a * (q.shape[0] - 1), c * (q.shape[1] - 1))
                + mc(Nn, a * (q.shape[0] - 1), c * (q.shape[1] - 1)) * (o + 0.012)[:, None]
            )

        out += streifen(
            F_,
            lambda P, x, v, lage=lage: R.sheet_weights("cape", *lage(x, v)),
            (v1 - v0) * 1.44,
            b,
            sp,
            50 + i,
            z,
            (18, 130),
        )
    return zusammen(out)


@baue
def aermel_(z):
    out = []
    AE = tuch("aermel")
    A = aermel_netz()
    tl = [(p - R.A) @ R.d for p in A[:, 2]]
    tiefe = [np.linalg.norm(A[k, 2] - (R.A + R.d * tl[k])) for k in range(3)]
    for s in (-1, 1):
        if z and s > 0:
            continue
        f = saum(z, 0.955, 0.52, 31 + s, 7) if s < 0 else saum(True, 0.8, 0.64, 33, 9)
        P, N, T, u, v = stoffnetz(
            AE,
            1.2,
            True,
            (0.8, 0.72),
            None,
            None,
            maske=lambda u, v, P: f(u, v) & loecher(u, v, 0.66 - (0.20 if s < 0 else 0.42) * v, 25 + s),
        )
        h = (P - R.A) @ R.d
        ax = R.A + h[:, None] * R.d
        P, N, T = aussen(P, N, T, ax)
        D = P - ax
        r = np.linalg.norm(D, axis=1)
        unten = (D @ R.inw) / r.clip(1e-6)
        t = np.interp(h, tl, tiefe)
        k = st(0.065, 0.115, r) * st(0.0, 0.5, unten)
        w = R.blend(
            R.weights(P, ["clav_r", "arm_r", "fore_r"], 0.075),
            R.sheet_weights("armb", np.interp(h, tl, [0, 0.5, 1]), np.clip((r / t - 0.35) / 0.65, 0, 1)),
            k,
        )
        Q = stoffe(
            P,
            N,
            T,
            w,
            u,
            v,
            z,
            12 + s,
            [("o_robe", np.ones(len(T), bool), np.stack([u * 0.80 / 0.32, v * 0.72 / 0.32], 1))],
            0.72,
        ) + fransen(P, T, u, v, nah(P, w), "o_faden2", 13 + s, 0.016, lambda v: v > 0.3, 560)
        a0, b0 = R.i["armb_0_0"], R.i["arma_0_0"]
        for p in Q:
            if s < 0:
                q = spiegel(p)
                k_ = (p.joints >= a0) & (p.joints < a0 + 6)
                q.joints[k_] = p.joints[k_] - a0 + b0
                out.append(q)
            else:
                out.append(p)
    return out
