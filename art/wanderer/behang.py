"""Umhang, Fellkragen und Fell am Stiefel"""

import numpy as np

import skraw
from figure import cloth, fur, mirror, part, scatter
from sdf import F, V, ell, ln, mesh, noise, rot, smin, st, torus
from .gestalt import R, cape_pos


@part("w", "w_cloak")
def umhang():
    hem = lambda u: (
        0.955
        + 0.045 * noise(np.stack([u * 11, 0 * u, 0 * u], 1), 1, 4, 0.6, seed=2)
        - 0.05 * np.exp(-(((u - 0.32) / 0.012) ** 2))
        - 0.07 * np.exp(-(((u - 0.71) / 0.009) ** 2))
    )
    P, N, T, uv, u, v = cloth(cape_pos, 560, 620, 0.0065, (1.9, 1.15), 3, hem)
    J, W = R.sheet_weights("cape", u, v)
    rough = noise(P, 30, 3, seed=9)
    C = np.stack(
        [
            0.45 + 0.55 * st(0.0, 0.25, v),
            np.maximum(st(0.84, 1.0, v + rough * 0.07) * 0.85, 0),
            0.5 + 0.45 * noise(P, 6, 3, seed=2),
            0 * u,
        ],
        1,
    )
    return skraw.Part(None, P, N, T, uv, C, J, W)


@part("w", "w_fur")
def kragen():
    c = lambda p: smin(
        torus(p, (0, 1.462, 0.034), 0.182, 0.030, rot("x", 9), (1.12, 0.92)),
        ell(mirror(p), (0.190, 1.468, 0.02), (0.062, 0.034, 0.078)),
        0.05,
    )
    P, N, T = mesh(c, (-0.30, 1.36, -0.22), (0.30, 1.56, 0.28), 0.004)
    r = np.random.RandomState(1)
    p, n = scatter(P, N, T, 24000, 2, lambda q: (q[:, 1] > 1.44) * 1.0 + 0.3)
    out = p - V(0, 1.462, 0.034)
    out[:, 1] *= 0.4
    out /= ln(out)[:, None]
    D = n * 0.42 + out * 0.62 + V(0, -0.42, 0) + r.normal(0, 0.17, p.shape).astype(F)
    front = (p[:, 2] < -0.02) & (np.abs(p[:, 0]) < 0.125)
    p, n, D = p[~front], n[~front], D[~front]
    P, N, T, uv, C, root = fur(p, n, D, 0.054, 0.0032, 3)
    J, W = R.weights(p, ["chest", "clav", "arm"], 0.08)
    C[:, 1] = (np.random.RandomState(4).rand(len(p))[root] > 0.72) * C[:, 3] * 0.8
    C[:, 3] = 0
    return skraw.Part(None, P, N, T, uv, C, J[root], W[root])


@part("w", "w_fur")
def stiefelfell():
    out = []
    for s in (-1, 1):
        r = np.random.RandomState(9 + s)
        n = 2100
        th = r.uniform(0, 2 * np.pi, n)
        y = 0.405 + r.uniform(-0.014, 0.014, n)
        d = np.stack([np.cos(th), 0 * th, np.sin(th)], 1).astype(F)
        p = np.stack([s * R.N[0] + d[:, 0] * 0.066, y, d[:, 2] * 0.066], 1).astype(F)
        D = d * 0.75 + V(0, -0.35, 0) + r.normal(0, 0.22, p.shape).astype(F)
        P, N, T, uv, C, root = fur(p, d, D, 0.030, 0.0024, 5)
        C[:, 3] = 0
        J, W = R.weights(p, ["shin"], 0.05)
        out.append(skraw.Part(None, P, N, T, uv, C, J[root], W[root]))
    return out
