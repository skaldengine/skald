import numpy as np
import horse_form as W
import sdf as S
from fur import unit
from base import F, V
from longhair import STAGES, on_chains, ribbons, out

st = S.st
HAIR = "quadruped_horse_hair"
SK = W.skeleton()


def mane(rng, number=6500):
    K = np.array(W.CREST, F)
    t = np.sort(rng.random(number)).astype(F) * (len(K) - 1)
    i = np.minimum(t.astype(int), len(K) - 2)
    r = K[i] + (K[i + 1] - K[i]) * (t - i)[:, None]
    long = (0.30 + 0.05 * np.sin(t * 1.9)) * rng.uniform(0.72, 1.1, number).astype(F)
    b = np.sin(np.floor(t * 9) * 12.9) * 43758.5
    b = (b - np.floor(b) - 0.5).astype(F)
    x, air = rng.normal(size=(2, number)).astype(F)
    s = STAGES[None]
    across = V(0, 0.55, -0.83)
    links = rng.random(number) < 0.06
    way = (
        r[:, None]
        + V(1, 0, 0)
        * (0.012 * x[:, None] * (1 - s) + 0.13 * np.sin(s * 1.5) * np.where(links, -0.8, 1)[:, None])[..., None]
        + V(0, 1, 0) * (0.030 * np.sin(np.minimum(s * 5, np.pi)) - long[:, None] * s**1.25)[..., None]
        + across * ((0.040 * b[:, None] + 0.010 * x[:, None]) * np.sin(s * 2.2) - 0.05 * s)[..., None]
    ).astype(F)
    way[:, 1:] = out(
        way[:, 1:], W.body, (0.006 + 0.016 * np.abs(air) * np.where(links, 0.4, 1)).clip(0, 0.04)[:, None]
    )
    way[:, 0] = out(way[:, :1], W.body, -0.004)[:, 0]
    off = unit(np.stack([np.where(links, -1, 1) * np.ones(number), 0.6 + 0 * t, 0 * t], 1).astype(F))
    nrm = unit((off[:, None] * (0.3 + s)[..., None] + V(0, 1, 0) * (1 - s)[..., None]).reshape(-1, 3)).reshape(
        number, 6, 3
    )
    g = on_chains(
        SK,
        (t - 0.5).clip(0, 4),
        [[f"mane{c}_{k}" for k in range(3)] for c in range(5)],
        ("neck_0", "neck_1", "neck_1", "neck_2", "neck_3"),
    )
    art = 0.10 + 0.16 * np.abs(air) + 0.20 * (b > 0.3)
    return ribbons(way, nrm.astype(F), g, 0.0026 * rng.uniform(0.7, 1.3, number).astype(F), art.astype(F), HAIR, rng)


def forelock(rng, number=900):
    a = rng.uniform(-1, 1, number).astype(F)
    long = rng.uniform(0.16, 0.30, number).astype(F)
    s = STAGES[None]
    x = 0.022 * a[:, None] + (0.030 * a[:, None] + 0.010 * rng.normal(size=(number, 1))) * np.sin(s * 2.0)
    q = np.stack(
        np.broadcast_arrays(
            x, 0.085 + 0.02 * np.sin(s * 3) - 0.02 * s, 0.005 + 0.012 * rng.random((number, 1)) + long[:, None] * s
        ),
        -1,
    )
    way = (W.HEAD + q @ W.KR.T).astype(F)
    way[:, 1:] = out(way[:, 1:], W.head, 0.004 + 0.014 * rng.random((number, 1)).astype(F))
    nrm = np.broadcast_to(unit((W.HIGH + V(0, 0.2, 0))[None])[0], way.shape).astype(F)
    g = on_chains(SK, np.zeros(number, F), [[f"forelock_{k}" for k in range(3)]], ("head",))
    return ribbons(way, nrm, g, np.full(number, 0.0024, F), 0.1 + 0.15 * rng.random(number).astype(F), HAIR, rng)


def horsetail(rng, number=6500):
    C = np.array(W.HORSETAIL + [(0, 0.34, 0.97)], F)
    arc = np.concatenate([[0], np.cumsum(S.ln(np.diff(C, axis=0)))])
    place = lambda l: np.stack([np.interp(l, arc, C[:, k]) for k in range(3)], -1).astype(F)
    root = (rng.random(number) ** 1.3 * 0.40).astype(F)
    al = rng.uniform(0, 2 * np.pi, number).astype(F)
    finish = (root + rng.uniform(0.62, 0.98, number)).clip(0.7, arc[-1] + 0.02).astype(F)
    r = np.sqrt(rng.random(number)).astype(F)
    s = STAGES[None]
    l = root[:, None] + (finish - root)[:, None] * s
    thick = np.interp(l, [0, 0.15, 0.4, 0.75, 1.0, 1.2], [0.030, 0.040, 0.066, 0.078, 0.055, 0.018])
    wheel = np.where(s < 0.05, np.interp(l, [0, 0.4], [0.030, 0.010]), thick * (0.35 + 0.65 * r[:, None]))
    b = np.sin(np.floor(al * 6) * 78.2) * 0.4
    w = al[:, None] + b[:, None] * s
    off = np.stack([np.cos(w), 0.0 * w, np.sin(w)], -1).astype(F)
    way = (place(l) + off * wheel[..., None]).astype(F)
    deep = (l / arc[-1] * 7).clip(0, 6.999)
    n = [SK.name.index(f"tail_{k}") for k in range(7)]
    i = np.floor(deep).astype(int)
    f = deep - i
    j = np.zeros((number, 6, 4), np.uint8)
    j[..., 0], j[..., 1] = np.array(n)[i.clip(0, 6)], np.array(n)[(i + 1).clip(0, 6)]
    ww = np.zeros((number, 6, 4), F)
    ww[..., 0], ww[..., 1] = 1 - st(0.5, 1, f), st(0.5, 1, f)
    art = (0.08 + 0.22 * rng.random(number) ** 2 + 0.12 * (root < 0.1)).astype(F)
    return ribbons(
        way,
        unit(off.reshape(-1, 3) + V(0, 0.15, 0)).reshape(off.shape),
        (j, ww),
        0.0030 * rng.uniform(0.7, 1.3, number).astype(F),
        art,
        HAIR,
        rng,
    )


def lashes(rng):
    parts = []
    for v in (-1, 1):
        n = 90
        a = rng.uniform(0.25, 2.9, n).astype(F)
        R = S.rot("y", 72) @ np.eye(3, dtype=F)
        q = np.stack([0.021 * np.cos(a), 0.0150 * np.sin(a), 0 * a + 0.0195], 1) @ R.T + W.EYE
        off = unit(np.stack([0.35 * np.cos(a), 0.30 + 0 * a, 0.9 + 0 * a], 1).astype(F) @ R.T)
        s = STAGES[None, :, None]
        k = q[:, None] + off[:, None] * 0.017 * s + V(0, 1, 0) * (0.004 * s * s - 0.003 * s)
        k = k * V(v, 1, 1)
        way = (W.HEAD + k @ W.KR.T).astype(F)
        j = np.zeros((n, 6, 4), np.uint8)
        j[..., 0] = SK.name.index("head")
        w = np.zeros((n, 6, 4), F)
        w[..., 0] = 1
        parts.append(
            ribbons(
                way,
                np.broadcast_to(W.HIGH.astype(F), way.shape),
                (j, w),
                np.full(n, 0.0010, F),
                np.full(n, 0.02, F),
                HAIR,
                rng,
                0,
            )
        )
    return parts
