import os

import numpy as np

import hero_fabric
from hero_armour import R
from sdf import F, st

DIR = hero_fabric.DIR


def fabric(n):
    d = np.load(os.path.join(DIR, "fabric_%s.npz" % n))
    return d["P"].astype(F)


def lap_r(y):
    v = (0.985 - y) / 0.42
    return 0.196 + 0.066 * v, 0.172 + 0.050 * v


def lap(th, y, off=0.0):
    a, b = lap_r(y)
    return np.stack(
        [np.sin(th) * (a + off), np.broadcast_to(y, np.shape(th)), -np.cos(th) * (b + off) + 0.004], -1
    ).astype(F)


CC, CR, SC, SR = 7, 6, 10, 3


def skeleton():
    from scipy.ndimage import gaussian_filter1d

    P = fabric("cloak")
    n, m = P.shape[:2]
    G = gaussian_filter1d(P, n / 9, axis=0, mode="nearest")
    g = np.stack(
        [
            [G[int(round(a * (n - 1) / (CC - 1))), int(round(b * (m - 1) / CR))] for b in range(CR + 1)]
            for a in range(CC)
        ]
    )
    R.sheet("cape", "chest", g)
    R.sheet(
        "skirt",
        "hips",
        np.stack(
            [
                [lap(np.array(a / SC * 2 * np.pi), 0.985 - 0.50 * b / SR, -0.02) for b in range(SR + 1)]
                for a in range(SC)
            ]
        ),
    )


skeleton()


def firm(P, **k):
    J = np.zeros((len(P), 4), np.uint8)
    W = np.zeros((len(P), 4), F)
    for i, (n, w) in enumerate(k.items()):
        J[:, i] = R.i[n]
        W[:, i] = w
    return J, W


def rigid(c, n, names, k=0.05):
    J, W = R.weights(np.atleast_2d(c).astype(F), names, k)
    return np.repeat(J, n, 0), np.repeat(W, n, 0)


def rock_w(P):
    P = np.atleast_2d(P)
    n = len(P)
    t = 0.88 * st(0.955, 0.74, P[:, 1])
    r = st(-0.085, 0.085, P[:, 0])
    J = np.zeros((n, 4), np.uint8)
    J[:] = [R.i["hips"], R.i["leg_l"], R.i["leg_r"], 0]
    return J, np.stack([1 - t, t * (1 - r), t * r, 0 * t], 1).astype(F)


def loincloth_w(P):
    P = np.atleast_2d(P)
    J, W = rock_w(P)
    JS, WS = R.sheet_weights("skirt", np.zeros(len(P), F), np.clip((0.985 - P[:, 1]) / 0.50, 0, 1), True)
    return R.blend((J, W), (JS, WS), 0.40 * st(0.86, 0.50, P[:, 1]))


def at(p):
    J, W = rock_w(np.asarray(p, F))
    return lambda P: (np.repeat(J, len(P), 0), np.repeat(W, len(P), 0))


def smooth_w(names, k):
    return lambda P: R.weights(P, names, k)
