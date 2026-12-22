"""Fellmantel, Umhang und zerrissenes Tuch"""

import numpy as np

import skraw
from figure import cloth, fur, mirror, part, scatter
from sdf import F, V, ell, ln, mesh, noise, rot, smin, st, torus
from .gestalt import R, cape_pos, tab_pos


@part("f", "f_fur")
def mantel():
    c = lambda p: smin(
        torus(p, (0, 1.545, 0.040), 0.195, 0.042, rot("x", 12), (1.18, 0.92)),
        ell(mirror(p), (0.215, 1.560, 0.055), (0.095, 0.045, 0.110)),
        0.06,
    )
    P, N, T = mesh(c, (-0.40, 1.40, -0.28), (0.40, 1.70, 0.36), 0.006)
    r = np.random.RandomState(1)
    p, n = scatter(P, N, T, 34000, 2, lambda q: (q[:, 1] > 1.53) * 1.0 + 0.35)
    out = p - V(0, 1.545, 0.04)
    out[:, 1] *= 0.35
    out /= ln(out)[:, None]
    D = n * 0.38 + out * 0.70 + V(0, -0.50, 0) + r.normal(0, 0.18, p.shape).astype(F)
    k = ~((p[:, 2] < -0.05) & (np.abs(p[:, 0]) < 0.12))
    p, n, D = p[k], n[k], D[k]
    P, N, T, uv, C, root = fur(p, n, D, 0.088, 0.0044, 3)
    J, W = R.weights(p, ["chest", "clav"], 0.08)
    C[:, 1] = (np.random.RandomState(4).rand(len(p))[root] > 0.55) * C[:, 3] * 0.9
    C[:, 3] = 0
    return skraw.Part(None, P, N, T, uv, C, J[root], W[root])


@part("f", "f_cloth")
def umhang():
    cut = [
        (r_, w_, d_)
        for r_, w_, d_ in zip(
            np.random.RandomState(8).rand(16),
            np.random.RandomState(9).uniform(0.005, 0.02, 16),
            np.random.RandomState(10).uniform(0.05, 0.28, 16),
        )
    ]
    hem = lambda u: (
        0.93
        + 0.07 * noise(np.stack([u * 13, 0 * u, 0 * u], 1), 1, 4, 0.65, seed=2)
        - sum(d_ * np.exp(-(((u - r_) / w_) ** 2)) for r_, w_, d_ in cut)
    )
    P, N, T, uv, u, v = cloth(cape_pos, 520, 560, 0.008, (1.6, 1.2), 3, lambda u: np.clip(hem(u), 0.3, 1))
    J, W = R.sheet_weights("cape", u, v)
    C = np.stack(
        [
            0.4 + 0.6 * st(0.0, 0.25, v),
            st(0.66, 1.0, v + noise(P, 24, 3) * 0.12) * 0.95,
            0.5 + 0.45 * noise(P, 6, 3, seed=2),
            0 * u,
        ],
        1,
    )
    return skraw.Part(None, P, N, T, uv, C, J, W)


@part("f", "f_cloth")
def tuch():
    hem = lambda u: (
        0.93 - 0.10 * np.abs(u - 0.5) * 2 + 0.07 * noise(np.stack([u * 9, 0 * u, 0 * u], 1), 1, 4, 0.65, seed=5)
    )
    P, N, T, uv, u, v = cloth(tab_pos, 200, 380, 0.007, (0.25, 0.62), 3, hem)
    J, W = R.sheet_weights("tab", u, v)
    J, W = R.blend(R.weights(P, ["hips"], 0.1), (J, W), st(0, 0.12, v))
    C = np.stack(
        [0.5 + 0.5 * st(0, 0.3, v), st(0.72, 1.0, v + noise(P, 24, 3) * 0.12) * 0.9, 0.5 + 0.4 * noise(P, 7, 3), 0 * u],
        1,
    )
    return skraw.Part(None, P, N, T, uv, C, J, W)
