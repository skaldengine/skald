"""Nadelzweige"""

import numpy as np

from lib import fbm, merge, mesh_obj, tube
from .fels import blobs


def orient(dirs, up=(0, 0, 1.0)):
    d = dirs / np.linalg.norm(dirs, axis=1)[:, None]
    a = np.cross(d, np.where(np.abs(d[:, 2:]) > 0.95, [[1.0, 0, 0]], [up]))
    a /= np.linalg.norm(a, axis=1)[:, None]
    return d, a, np.cross(d, a)


def needles(P, D, L, W, rn):
    """many thin 3 sided bent needles"""
    d, a, b = orient(D)
    n = len(P)
    st = np.array([0, 0.35, 0.75, 1.0])
    wd = np.array([0.7, 1, 0.75, 0.05])
    V = np.empty((n, 12, 3))
    sag = rn.uniform(-0.12, 0.12, n)
    for i in range(4):
        c = P + d * (L * st[i])[:, None] + b * (sag * L * st[i] ** 2)[:, None]
        for k in range(3):
            t = k * 2.0944
            V[:, i * 3 + k] = c + (a * np.cos(t) + b * np.sin(t) * 0.6) * (W * wd[i])[:, None]
    q = np.array(
        [[i * 3 + k, i * 3 + (k + 1) % 3, i * 3 + 3 + (k + 1) % 3, i * 3 + 3 + k] for i in range(3) for k in range(3)]
    )
    return V.reshape(-1, 3), [(q[None] + (np.arange(n) * 12)[:, None, None]).reshape(-1, 4)]


def sprig(name, seed, coll, mats, L=0.34, snow=0.55, dens=1.0, side=1.0):
    """conifer branch lying along +X"""
    rn = np.random.RandomState(seed)
    stems = []
    t = np.linspace(0, 1, 40)
    wob = np.cumsum(rn.normal(size=(40, 2)), 0) * 0.0016
    main = np.stack(
        [L * t, 0.03 * L * np.sin(t * 5 + seed) + wob[:, 0], 0.10 * L * t * (1 - t) * 2 + wob[:, 1] - 0.05 * L * t**2],
        1,
    )
    stems.append((main, np.linspace(0.0032, 0.0010, 40)))
    k = 0
    for q in np.arange(0.10, 0.96, 0.052):
        k += 1
        sg = 1 if k % 2 else -1
        p0 = np.array([np.interp(q, t, main[:, i]) for i in range(3)])
        l = L * side * (0.50 * (1 - q) ** 0.8 + 0.07) * rn.uniform(0.8, 1.15)
        a = np.radians(rn.uniform(42, 60))
        s = np.linspace(0, 1, 22)
        curve = p0 + np.stack(
            [
                l * (s * np.cos(a) + 0.16 * s**2),
                sg * l * (s * np.sin(a) - 0.10 * s**2),
                l * (rn.uniform(-0.05, 0.16) * s - 0.22 * s**2),
            ],
            1,
        )
        stems.append((curve, np.linspace(0.0017, 0.0007, 22)))
        for q2 in (0.35, 0.55, 0.75):
            if l > 0.06 and rn.rand() < 0.85:
                p1 = curve[int(q2 * 21)]
                l2 = l * 0.38 * rn.uniform(0.7, 1.2)
                a2 = a * sg + rn.choice([-1, 1]) * 0.75
                s2 = np.linspace(0, 1, 12)
                stems.append(
                    (
                        p1
                        + np.stack(
                            [
                                l2 * s2 * np.cos(a2),
                                l2 * s2 * np.sin(a2),
                                l2 * (rn.uniform(-0.1, 0.15) * s2 - 0.15 * s2**2),
                            ],
                            1,
                        ),
                        np.linspace(0.0011, 0.0006, 12),
                    )
                )
    parts = []
    NP = []
    ND = []
    SP = []
    for path, r in stems:
        parts.append(tube(path, r * (1 + 0.25 * rn.normal(size=len(path)) * 0.4), 7))
        seg = np.linalg.norm(np.diff(path, axis=0), axis=1)
        l = seg.sum()
        n = int(l * 1500 * dens)
        u = np.linspace(0.03, 1, max(n, 4))
        idx = u * (len(path) - 1)
        p = np.stack([np.interp(idx, np.arange(len(path)), path[:, i]) for i in range(3)], 1)
        tg = np.gradient(path, axis=0)
        tg = np.stack([np.interp(idx, np.arange(len(path)), tg[:, i]) for i in range(3)], 1)
        d, a, b = orient(tg)
        ph = np.arange(len(u)) * 2.39996 + rn.uniform(0, 6)
        el = np.radians(rn.uniform(38, 62, len(u)))
        NP.append(p)
        ND.append(
            d * np.cos(el)[:, None] + (a * np.cos(ph)[:, None] + b * np.sin(ph)[:, None] * 0.75) * np.sin(el)[:, None]
        )
        m = int(l / 0.0016)
        u = rn.uniform(0, 1, m) * (len(path) - 1)
        SP.append(np.stack([np.interp(u, np.arange(len(path)), path[:, i]) for i in range(3)], 1))
    NP = np.vstack(NP)
    ND = np.vstack(ND)
    n = len(NP)
    v, f = needles(NP, ND, rn.uniform(0.009, 0.0155, n), rn.uniform(0.00050, 0.00072, n), rn)
    a = mesh_obj(name + "_a", *merge(parts), mats[0], coll=coll)
    b = mesh_obj(name + "_b", v, f, mats[1], dict(rnd=np.repeat(rn.rand(n), 12)), coll=coll)
    SP = np.vstack(SP)
    nn = fbm(SP * 26 + seed, 3)
    m = nn > 0.30 - 0.55 * snow
    SP = SP[m]
    r = rn.uniform(0.0016, 0.0034, len(SP)) + 0.0075 * np.clip(nn[m] - 0.30 + 0.55 * snow, 0, 0.55)
    SP[:, 2] += 0.0025 + r * 0.35
    SP += rn.normal(size=SP.shape) * np.array([0.0016, 0.0016, 0.0008])
    c = blobs(SP, r, 0.0013, name + "_c", mats[2], coll, seed)
    return [a, b, c]
