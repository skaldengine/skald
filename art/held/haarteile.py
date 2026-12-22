"""Pelzkragen und Rosshaar"""

import numpy as np

from held_form import Form, duenner, netz, spline
from held_maske import c
from held_ruestung import R
from sdf import F, V, ln, rot, st
from .knochen import fest
from .schnur import schnuere
from .stueck import teil
from .verzeichnis import baue


def haare(p, d, n_, L, W, seed, k=5, fall=0.5, kraus=0.16, bueschel=None, spitze=0.12):
    """Strähnen: jede folgt zur Spitze hin der Mitte ihres Büschels, dünn auslaufend. Liefert Punkte (n, k+1, 3) und
    Dicken"""
    g = np.random.RandomState(seed)
    n = len(p)
    t = np.linspace(0, 1, k + 1)
    L = L * g.uniform(0.55, 1.2, n)
    d = d / ln(d)[:, None]
    s = np.cross(d, n_)
    s /= ln(s)[:, None].clip(1e-6)
    sd = g.normal(0, kraus, n)
    weg = (
        p[:, None]
        + d[:, None] * (L[:, None] * t)[..., None]
        + s[:, None] * (L[:, None] * sd[:, None] * t**1.7)[..., None]
        + V(0, -1, 0) * (L[:, None] * t**2 * fall * g.uniform(0.5, 1.4, (n, 1)))[..., None]
        - n_[:, None] * 0.0012 * (t < 0.01)[None, :, None]
    )
    if bueschel:
        from scipy.spatial import cKDTree

        m = max(n // bueschel, 1)
        z = g.choice(n, m, replace=False)
        i = z[cKDTree(p[z]).query(p)[1]]
        f = (t**1.3)[None, :, None] * g.uniform(0.35, 0.82, (n, 1, 1))
        weg = weg * (1 - f) + weg[i] * f
    weg = weg + g.normal(0, 0.0022, (n, 1, 3)) * t[None, :, None]
    return weg, W * g.uniform(0.6, 1.3, n)[:, None] * (1 - t**2.2 * (1 - spitze))[None]


def zonen(P, N, T, n, seed, keep=None):
    from figure import scatter

    return scatter(P, N, T, n, seed, keep)


@baue
def kragen():
    """Pelzkragen: Haut, dichte Unterwolle, längere Grannen in Büscheln"""
    S = Form()
    S.ring((0, 1.462, 0.034), (0, 1, 0.17), 0.150, 0.030, sp=False, sq=(1.10, 0.98))
    S.ell((0.150, 1.472, 0.030), (0.060, 0.026, 0.070), 0.04, rot("z", -14))
    S.ell((0, 1.445, 0.150), (0.13, 0.040, 0.030), 0.04)
    S.quader((0, 1.47, -0.20), (0.050, 0.10, 0.12), 0.02, 0.02, mode=1)
    P, N, T = netz(S, (-0.27, 1.37, -0.18), (0.27, 1.55, 0.24), 0.003)
    w = lambda q: R.weights(q, ["chest", "clav", "arm"], 0.07)
    out = [teil("h_fellgrund", *duenner(S, P, N, T, 6000), w)]
    m = V(0, 1.462, 0.034)
    for i, (n, L, W, b, k) in enumerate(((9000, 0.022, 0.00036, 12, 3), (9200, 0.044, 0.00037, 16, 3))):
        p, nn = zonen(P, N, T, n, 3 + i, lambda q: (q[:, 1] > 1.438) * 1.0 + 0.35 + 1.6 * st(-0.03, -0.09, q[:, 2]))
        o = (p - m) * V(1, 0.25, 1)
        o /= ln(o)[:, None]
        d = nn * 0.55 + o * 0.75 + V(0, -0.38, 0) + np.random.RandomState(i).normal(0, 0.20, p.shape).astype(F)
        weg, r = haare(p, d, nn, L * (1 - 0.50 * st(-0.045, -0.105, p[:, 2])), W, 7 + i, k, 0.45, 0.22, b)
        out.append(schnuere(weg, r, w(p), up=nn, seiten=(2, 3)[i], mat=("h_fell", "h_fell2")[i], seed=i))
    return out


@baue
def schweif():
    """Rosshaar aus der Helmtülle, lose Strähnen über dem Nacken"""
    g = np.random.RandomState(5)
    n = 900
    a = g.uniform(0, 2 * np.pi, n)
    q = np.sqrt(g.rand(n))
    o = c(0, 12.8, -8.6)
    t = np.linspace(0, 1, 13)
    L = 0.36 * g.uniform(0.45, 1.12, n)
    br = q * np.cos(a) * 0.011
    ti = q * np.sin(a) * 0.010
    s = L[:, None] * t
    bg = np.array(
        [
            [0, 0, 0],
            [0, 0.030, 0.030],
            [0, 0.022, 0.078],
            [0, -0.045, 0.112],
            [0, -0.15, 0.128],
            [0, -0.27, 0.140],
            [0, -0.40, 0.150],
        ]
    )
    l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(bg, axis=0), axis=1))]
    B = spline(bg, 80)
    l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(B, axis=0), axis=1))]
    weg = o + np.stack([np.interp(s, l, B[:, k]) for k in range(3)], -1)
    br2 = 1 + 2.6 * st(0.05, 0.30, s)
    welle = np.sin(s * 22 + a[:, None] * 0.6) * 0.004 * st(0.08, 0.3, s)
    weg[..., 0] += br[:, None] * br2 + welle + (g.normal(0, 0.020, n)[:, None] * t**2)
    weg[..., 2] += ti[:, None] * (1 + 0.9 * st(0, 0.2, s)) + (g.normal(0, 0.010, n)[:, None] * t**2)
    z = g.choice(n, 45, replace=False)
    from scipy.spatial import cKDTree

    i = z[cKDTree(np.c_[br, ti][z]).query(np.c_[br, ti])[1]]
    f = (0.15 + 0.6 * t)[None, :, None] * g.uniform(0.4, 0.95, (n, 1, 1))
    weg = weg * (1 - f) + weg[i] * f
    P = weg.reshape(-1, 3).astype(F)
    k = st(1.66, 1.42, P[:, 1]) * st(0.10, 0.16, P[:, 2])
    J, W = R.blend(fest(P, head=1.0), R.weights(P, ["neck", "chest"], 0.08), k * 0.75)
    return [schnuere(weg, 0.00052 * (1 - t**2.5 * 0.8), (J, W), seiten=3, mat="h_rosshaar", seed=4)]
