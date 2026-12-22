"""Schuppen und alte Narben"""

import numpy as np
from scipy.spatial import cKDTree

import sdf as S
from .rumpf import radius
from .skelett import F, V, ss


# ---------------------------------------------------------------- Schuppen als Verschiebung entlang der Normalen
def schuppen(p, groesse, seed, schief=0.55):
    """groesse(p) = Schuppenbreite. Gibt Höhe 0..1, Fuge 0..1, Zufall. Die Mitten werden aus den Ecken gezogen und
    ausgedünnt"""
    r = np.random.default_rng(seed)
    g = groesse(p)
    st = V(1, 1, 0.74)
    q = p * st
    wahl = r.permutation(len(p))
    kl = np.round(np.log2(g) * 3)
    mitte = []
    gm = []
    for klasse in np.unique(kl):
        k = wahl[kl[wahl] == klasse]
        s = 2 ** (klasse / 3) * 0.80
        zelle = np.floor(q[k] / s * 1.45).astype(np.int64)
        _, e = np.unique(zelle @ np.array([1, 7919, 104729]), return_index=True)
        c = q[k[e]]
        weg = np.zeros(len(c), bool)
        for a, b in cKDTree(c).query_pairs(s * 0.62):
            weg[b] |= not weg[a]
        mitte.append(c[~weg])
        gm.append(np.full((~weg).sum(), s))
    mitte, gm = np.concatenate(mitte), np.concatenate(gm)
    d, i = cKDTree(mitte).query(q, 2, workers=6)
    s = gm[i[:, 0]]
    rand = (d[:, 1] - d[:, 0]) / s
    lage = ((q - mitte[i[:, 0]])[:, 2]) / s
    z = r.random(len(mitte))[i[:, 0]]
    h = np.sqrt(np.clip(1 - (1 - np.clip(rand / 0.55, 0, 1)) ** 2, 0, 1)) * (0.62 + schief * np.clip(lage + 0.45, 0, 1))
    return h.astype(F), ss(0.22, 0.03, rand).astype(F), z.astype(F)


def narben(p, n):
    """Alte Hiebe und Risse: Rillen mit wulstigem Rand. Gibt Tiefe, Maske"""
    r = np.random.default_rng(12)
    t = np.zeros(len(p), F)
    m = np.zeros(len(p), F)
    L = [
        (V(0.75, 0.35, 5.2), V(0.2, -0.75, 1), 1.9, 0.05),
        (V(0.85, 0.25, 5.45), V(0.2, -0.8, 1), 1.6, 0.045),
        (V(0.9, 0.1, 5.7), V(0.2, -0.8, 1), 1.4, 0.04),
        (V(-0.6, -0.4, 3.4), V(-0.1, 0.7, 0.6), 1.2, 0.045),
        (V(-0.35, 0.42, -0.75), V(0.3, 0.3, 1), 0.8, 0.022),
        (V(-0.7, 0.4, 7.4), V(0, -0.5, 1), 1.4, 0.05),
    ]
    for _ in range(34):
        z = r.uniform(0.3, 12)
        f = r.uniform(-2, 2)
        L.append(
            (
                V(np.sin(f), np.cos(f), 0) * radius(np.array([z]), np.array([f]))[0] + V(0, 0, z),
                V(*r.normal(size=3)),
                r.uniform(0.25, 0.9),
                r.uniform(0.018, 0.04),
            )
        )
    for c, d, l, b in L:
        i = np.where(((p - c) ** 2).sum(1) < l * l * 0.4)[0]
        if not len(i):
            continue
        d = d / np.linalg.norm(d)
        q = p[i] - c
        u = q @ d
        v = np.linalg.norm(q - u[:, None] * d - (q * n[i]).sum(1)[:, None] * n[i], axis=1) + 0.03 * S.noise(p[i], 5, 2)
        k = ss(l / 2, l / 2 - 0.25 * l, np.abs(u))
        w = b * (0.4 + 0.6 * k)
        t[i] += k * (-np.exp(-((v / w) ** 2)) * w * 0.9 + np.exp(-(((v - 1.7 * w) / w) ** 2)) * w * 0.45)
        m[i] = np.maximum(m[i], k * ss(3.4 * w, 1.2 * w, v))
    return t, m
