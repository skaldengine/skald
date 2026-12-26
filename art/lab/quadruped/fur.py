import numpy as np
import sdf as S
from base import F, Part, V


def unit(v):
    return v / S.ln(v)[:, None].clip(1e-9)


def scatter(part, density, number, rng):
    a, b, c = (part.pos[part.tris[:, k]] for k in range(3))
    fl = S.ln(np.cross(b - a, c - a)) * density[part.tris].mean(1)
    s = np.cumsum(fl.astype(np.float64))
    t = np.searchsorted(s, (np.arange(number) + rng.random(number)) / number * s[-1]).clip(0, len(fl) - 1)
    u, v = rng.random((2, number)).astype(F)
    m = u + v > 1
    u[m], v[m] = 1 - u[m], 1 - v[m]
    return t, np.stack([1 - u - v, u, v], 1)


def hairs(
    part,
    stroke,
    length,
    density,
    number,
    art,
    textile,
    thickness=0.0011,
    uplift=0.42,
    strand=0.018,
    seed=1,
    swing=0.25,
    bundle=0.55,
    wind=1.0,
    free=0.0008,
):
    rng = np.random.default_rng(seed)
    t, w = scatter(part, density, number, rng)
    e = part.tris[t]
    mix = lambda x: (x[e] * w[:, :, None]).sum(1) if x.ndim == 2 else (x[e] * w).sum(1)
    P, N, D = mix(part.pos), unit(mix(part.nrm)), mix(stroke)
    L = mix(length) * rng.uniform(0.72, 1.12, number).astype(F)
    high = mix(np.broadcast_to(np.asarray(uplift, F), len(part.pos)))
    D = unit(D - N * (D * N).sum(1, keepdims=True))
    Q = np.cross(N, D)
    from scipy.spatial import cKDTree

    core = P[rng.choice(number, max(number // 26, 1), replace=False)]
    _, shut = cKDTree(core).query(P, workers=4)
    chance = rng.normal(size=(len(core), 3)).astype(F)[shut]
    target = core[shut] - P
    target -= N * (target * N).sum(1, keepdims=True)
    target *= np.minimum(1, 0.34 * L / S.ln(target).clip(1e-6))[:, None]
    own = rng.normal(size=(number, 3)).astype(F)
    turn = (0.30 * chance[:, 0] + 0.16 * own[:, 0]) * swing * 2
    D = unit(D + Q * turn[:, None])
    onto = (high * (1 + 0.25 * chance[:, 1] + 0.30 * own[:, 1])).clip(0.06, 1.4)
    K = np.array([0.0, 0.36, 0.70, 1.0], F)
    X = []
    for k in K:
        steep = onto * k * (1 - 0.42 * k)
        X.append(
            P
            + D * (L * k * np.sqrt((1 - (0.75 * onto) ** 2).clip(0.15)))[:, None]
            + N * (L * steep)[:, None]
            + target * (bundle * k**1.4)
            + Q * (L * swing * 0.22 * chance[:, 2] * k * k)[:, None]
            - V(0, 1, 0) * (L * 0.10 * k * k)[:, None]
            + N * (free * min(1.0, k * 3))
        )
    X[0] = P - N * 0.0012
    R = unit(X[3] - X[0])
    edge = unit(np.cross(R, N + 0.75 * own))
    b = thickness * (0.75 + 0.5 * rng.random(number).astype(F)) * (L / L.mean()).clip(0.45, 1.3) ** 0.5
    pos = np.stack(
        [
            X[0] - edge * b[:, None] * 0.5,
            X[0] + edge * b[:, None] * 0.5,
            X[1] - edge * b[:, None] * 0.55,
            X[2] + edge * b[:, None] * 0.36,
            X[3],
        ],
        1,
    )
    across = unit(N - R * (N * R).sum(1, keepdims=True))
    nrm = np.stack([N, N, unit(N + 0.3 * across), unit(N + 0.5 * across), unit(N + 0.7 * across)], 1)
    u = np.array([0.0, 0.0, 0.36, 0.70, 1.0], F)
    v = (mix(art) + 0.030 * own[:, 2] + 0.022 * chance[:, 1]).clip(0.004, 0.996)
    uv = np.stack(np.broadcast_arrays(u[None], v[:, None]), -1)
    light = np.array([0.38, 0.38, 0.66, 0.90, 1.0], F)
    col = np.zeros((number, 5, 4), F)
    col[..., 0] = light * (0.90 + 0.10 * chance[:, 1:2].clip(-1, 1))
    col[..., 2] = (0.5 + 0.20 * own[:, 1:2] + 0.16 * chance[:, :1]).clip(0, 1)
    col[..., 3] = (u**1.6) * (L[:, None] / 0.10).clip(0, 1) * wind
    near = e[np.arange(number), w.argmax(1)]
    i = np.arange(number)[:, None, None] * 5
    tris = (np.array([[0, 1, 2], [2, 1, 3], [2, 3, 4]])[None] + i).reshape(-1, 3)
    f5 = lambda x: np.repeat(x[near], 5, 0)
    return Part(
        textile,
        pos.reshape(-1, 3),
        nrm.reshape(-1, 3),
        tris,
        uv.reshape(-1, 2),
        col.reshape(-1, 4),
        f5(part.joints),
        f5(part.weights),
    )
