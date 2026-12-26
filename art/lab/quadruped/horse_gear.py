import numpy as np
import sdf as S
from base import V, mirror
from horse_form import HEAD, KR, body, head, jaw


def saddle(P):
    p = mirror(P)
    x, y, z = p.T
    U, skin = S.smin, body(P)
    seat = S.elbow(p, (0, 1.474, 0.030), (0.150, 0.052, 0.265))
    seat = U(seat, S.elbow(p, (0, 1.535, 0.245), (0.155, 0.046, 0.042), S.rot("x", 24)), 0.05)
    seat = U(seat, S.elbow(p, (0, 1.545, -0.185), (0.055, 0.055, 0.050), S.rot("x", -20)), 0.06)
    seat = S.smax(seat, 0.016 - skin, 0.006)
    leaf = np.maximum(
        np.abs(z + 0.030 - 0.10 * S.st(1.42, 1.15, y)) - 0.165 - 0.03 * S.st(1.05, 1.2, y),
        np.maximum(1.045 - y, y - 1.50),
    )
    leaf = S.smax(np.abs(skin - 0.027) - 0.0055, leaf, 0.012)
    leaf = U(
        leaf, S.smax(S.elbow(p, (0.285, 1.25, -0.175), (0.026, 0.12, 0.028), S.rot("x", 14)), 0.02 - skin, 0.004), 0.012
    )
    strap = S.smax(np.abs(skin - 0.007) - 0.0045, np.maximum(np.abs(z + 0.105) - 0.042, y - 1.20), 0.004)
    b = V(0.300, 1.36, -0.060)
    e = V(0.352, 0.835, -0.075)
    q, h = S.seg(p, b, e)
    m = b + (e - b) * h[:, None]
    thong = np.maximum(np.abs(x - m[:, 0]) - 0.0035, np.abs(z - m[:, 2]) - 0.014)
    thong = np.maximum(thong, np.maximum(y - 1.36, 0.83 - y))
    return np.minimum.reduce([U(seat, leaf, 0.012), strap, thong])


def ceiling(P):
    p = mirror(P)
    y, z = p[:, 1], p[:, 2]
    rand = S.box(np.stack([0 * y, y, z], 1), (0, 1.33, 0.045), (1, 0.300, 0.325), 0.07)
    return S.smax(np.abs(body(P) - 0.0115) - 0.0055, rand, 0.006)


def iron(P):
    p = mirror(P)
    c = V(0.352, 0.775, -0.075)
    q = p - c
    ring = (
        np.sqrt((np.sqrt((q[:, 0] / 0.95) ** 2 + (q[:, 1] / 1.05) ** 2) - 0.056) ** 2 + (q[:, 2] * 0.75) ** 2) - 0.0055
    )
    kick = S.box(p, c - V(0, 0.050, 0), (0.050, 0.006, 0.020), 0.004)
    k = (p - HEAD) @ KR
    g = k - V(0.066, -0.066, 0.455)
    teeth = np.sqrt((np.sqrt(g[:, 1] ** 2 + g[:, 2] ** 2) - 0.030) ** 2 + g[:, 0] ** 2) - 0.0038
    return np.minimum.reduce([S.smin(ring, kick, 0.006), teeth])


def bridle(P):
    p = mirror((P - HEAD) @ KR)
    x, y, z = p.T
    skin = np.minimum(head(P), jaw(P))
    band = lambda d, b=0.009: np.abs(d) - b
    nose = np.maximum(band(z - 0.325 + 0.25 * (y + 0.02)), -0.5 - y)
    forehead = np.maximum(band(z - 0.085 - 0.15 * y), 0.0 - y)
    cheek = np.maximum(band(y + 0.010 + 0.155 * (z - 0.05)), np.maximum(0.05 - z, z - 0.440))
    genick = np.maximum(band(z - 0.052 + 0.10 * y, 0.012), -0.02 - y)
    throat = np.maximum(band(z - 0.060 - 0.20 * (0.03 - y)), y - 0.0)
    every = np.minimum.reduce([nose, forehead, np.maximum(cheek, 0.02 - x), genick, throat])
    return S.smax(np.abs(skin - 0.0032) - 0.0030, every, 0.002)
