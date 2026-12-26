import numpy as np
import sdf as S
from fur import unit
from base import F, Part

STAGES = np.array([0.0, 0.14, 0.32, 0.52, 0.76, 1.0], F)


def ribbons(way, normal, weight, width, art, textile, rng, wind=0.4):
    n, k = way.shape[:2]
    run = unit(np.gradient(way, axis=1).reshape(-1, 3)).reshape(n, k, 3)
    own = rng.normal(size=(n, 1, 3)).astype(F)
    across = unit(np.cross(run, normal + 0.8 * own).reshape(-1, 3)).reshape(n, k, 3)
    b = width[:, None] * np.array([0.8, 1.0, 1.0, 0.85, 0.55, 0.0], F)
    p = np.stack([way - across * b[..., None] / 2, way + across * b[..., None] / 2], 2)
    pos = np.concatenate([p[:, :5].reshape(n, 10, 3), way[:, 5:6]], 1)
    two = lambda x: np.concatenate([np.repeat(x[:, :5], 2, 1), x[:, 5:6]], 1)
    nrm = unit((normal + 0.35 * own).reshape(-1, 3)).reshape(n, k, 3)
    tr = []
    for i in range(4):
        a = 2 * i
        tr += [[a, a + 1, a + 2], [a + 2, a + 1, a + 3]]
    tr.append([8, 9, 10])
    tris = (np.array(tr)[None] + np.arange(n)[:, None, None] * 11).reshape(-1, 3)
    u = two(np.broadcast_to(STAGES, (n, 6)))
    v = np.broadcast_to((art + 0.05 * own[:, 0, 0]).clip(0.004, 0.79)[:, None], u.shape)
    col = np.zeros((n, 11, 4), F)
    col[..., 0] = (0.45 + 0.55 * np.minimum(u * 3, 1)) * (0.85 + 0.15 * own[:, :1, 1].clip(-1, 1))
    col[..., 2] = (0.5 + 0.22 * own[:, :1, 2]).clip(0, 1)
    col[..., 3] = u**1.5 * wind
    j, w = weight
    return Part(
        textile,
        pos.reshape(-1, 3),
        two(nrm).reshape(-1, 3),
        tris,
        np.stack([u, v], -1).reshape(-1, 2),
        col.reshape(-1, 4),
        two(j).reshape(-1, 4),
        two(w).reshape(-1, 4),
    )


def on_chains(SK, pose, chains, neck):
    n, m = len(pose), len(chains)
    a = np.clip(np.floor(pose).astype(int), 0, m - 1)
    b = np.minimum(a + 1, m - 1)
    q = np.clip(pose - a, 0, 1)[:, None]
    deep = STAGES * len(chains[0])
    nr = np.array([[SK.name.index(h)] + [SK.name.index(x) for x in k] for h, k in zip(neck, chains)])
    i = np.clip(np.floor(deep + 0.35).astype(int), 0, nr.shape[1] - 1)
    j = np.stack([np.broadcast_to(x, (n, 6)) for x in (nr[a][:, i], nr[b][:, i])] + [np.zeros((n, 6), int)] * 2, 2)
    w = np.stack(np.broadcast_arrays(1 - q, q, 0 * q, 0 * q), -1)
    w = np.broadcast_to(w, (n, 6, 4)).copy()
    return j.astype(np.uint8), w.astype(F)


def out(way, form, air):
    p = way.reshape(-1, 3).copy()
    air = np.broadcast_to(air, way.shape[:2]).reshape(-1)
    for _ in range(4):
        d = S.ev(form, p)
        deep = d < air
        if not deep.any():
            break
        g = S.degree(form, p[deep], 0.004)
        p[deep] += unit(g) * (air[deep] - d[deep])[:, None]
    return p.reshape(way.shape)
