"""Flughaut zwischen Fingern und Leib, Vorhaut und Finger"""

import numpy as np

import sdf as S
from skraw import Part
from .netze import bogen, kurve, rohr, tuch, vier, wirbel
from .skelett import BON, ELL, F, FING, HAND, IDX, PI, SCH, V, gl, ss

FK = [kurve(f, 90) for f in FING]
ARM = kurve(
    [
        SCH + V(0.0, -0.05, 0.25),
        SCH * 0.45 + ELL * 0.55 + V(0, 0, 0.12),
        ELL + V(0, 0, 0.16),
        (ELL + HAND) / 2 + V(0, 0, 0.10),
        HAND + V(-0.05, -0.03, 0.14),
    ],
    90,
)[0]


def auf(c, v):
    """Punkt auf der Kurve c, v = Lage 0..1"""
    i = np.clip(v * (len(c) - 1), 0, len(c) - 1.001)
    a = i.astype(int)
    f = (i - a)[..., None]
    return c[a] * (1 - f) + c[a + 1] * f


def fg(k, v):
    """Punkt auf Finger k und die Gewichte seiner drei Glieder"""
    kn = FK[k][2]
    b1, b2 = ss(kn[1] - 0.10, kn[1] + 0.10, v), ss(kn[2] - 0.10, kn[2] + 0.10, v)
    return auf(FK[k][0], v), np.stack([1 - b1, b1 * (1 - b2), b2], -1)


def zwischen_fingern(k, s, U, VV, bauch, G):
    """Haut zwischen Finger k und k + 1. Trägt die Gewichte in G ein, gibt die Punkte zurück"""
    v = VV * (1 - 0.20 * bauch**0.8 * (1 + 0.10 * np.sin(U * 17 + k))) * 0.985
    a, wa = fg(k, v)
    b, wb = fg(k + 1, v)
    P = a * (1 - U[..., None]) + b * U[..., None]
    w = bauch * ss(0.02, 0.45, VV)
    t = ss(0.25, 0.75, VV)
    for j in range(3):
        G[:, IDX[f"f{k}_{s}_{j}"]] += ((1 - U) * (1 - 0.72 * w) * wa[..., j]).ravel()
        G[:, IDX[f"f{k + 1}_{s}_{j}"]] += (U * (1 - 0.72 * w) * wb[..., j]).ravel()
    G[:, IDX[f"tuch{k}_{s}_0"]] += (0.72 * w * (1 - t)).ravel()
    G[:, IDX[f"tuch{k}_{s}_1"]] += (0.72 * w * t).ravel()
    return P


def am_leib(k, s, U, VV, bauch, G):
    """Haut zwischen Finger 4 und Leib: oben der Arm, unten die Hinterkante bis zur Hüfte"""
    la = 1 - U
    oben = auf(ARM, la)
    rand, w4 = fg(3, VV * 0.985)
    unten = FING[3][3] * la[..., None] + V(0.62, -0.02, 8.7) * U[..., None] + V(0, 0.05, -1.5) * (bauch**0.8)[..., None]
    P = oben * (1 - VV[..., None]) + unten * VV[..., None]
    P = P + (rand - P[:1]) * (la**5)[..., None]
    w = np.clip(ss(0.05, 0.45, VV) * bauch * 0.85 * (1 - 0.5 * ss(0.7, 1, U)), 0, 1)
    hin = 1 - w
    f4 = la**1.6 * ss(0, 0.3, VV)
    koe = np.maximum(ss(0.80, 1.0, U), U**2.2 * VV)
    rest = np.clip(1 - f4 - koe, 0, 1)
    te = {
        f"fl_{s}_0": ss(0.62, 0.42, la),
        f"fl_{s}_1": ss(0.42, 0.62, la) * ss(1.0, 0.93, la),
        f"fl_{s}_2": ss(0.93, 1.0, la),
    }
    su = np.maximum(sum(te.values()), 0.05)
    for n_, a_ in te.items():
        G[:, IDX[n_]] += (hin * rest * a_ / su).ravel()
    for j in range(3):
        G[:, IDX[f"f3_{s}_{j}"]] += (hin * f4 * w4[..., j]).ravel()
    wirbel(G, P[..., 2].ravel(), (hin * koe).ravel())
    t = ss(0.35, 0.8, VV)
    G[:, IDX[f"tuch3_{s}_0"]] += (w * (1 - t)).ravel()
    G[:, IDX[f"tuch3_{s}_1"]] += (w * t).ravel()
    return P


def feld(teile, k, s, x):
    """Ein Feld der Flughaut mit Wölbung und Falten"""
    nu, nv = 56, 96
    U, VV = np.meshgrid(np.linspace(0, 1, nu), np.linspace(0, 1, nv), indexing="ij")
    G = np.zeros((nu * nv, len(BON)), F)
    bauch = 4 * U * (1 - U)
    P = (zwischen_fingern if k < 3 else am_leib)(k, s, U, VV, bauch, G)
    # Wölbung und Falten, die von den Gelenken ausstrahlen
    falte = np.sin(U * PI * (7 + k)) * bauch * (0.02 + 0.03 * VV) * (1 - 0.5 * VV) + 0.02 * np.sin(
        VV * 21 + U * 5
    ) * bauch * ss(0.6, 1, VV)
    P = P.copy()
    P[..., 1] += 0.16 * bauch * ss(0, 0.5, VV) * (1.4 if k == 3 else 1) + falte - 0.04
    tuch(teile, P, G, x, nu, nv)


def vorhaut(teile, s, x):
    """Vorhaut zwischen Schulter und Handgelenk"""
    nu, nv = 50, 16
    U, VV = np.meshgrid(np.linspace(0, 1, nu), np.linspace(0, 1, nv), indexing="ij")
    vo = bogen(V(0.55, 0.45, 3.35), V(3.6, 0.95, 4.2), HAND + V(0, 0.02, -0.10), 200)
    P = (auf(ARM, U) - V(0, 0, 0.12)) * (1 - VV[..., None]) + auf(vo, U) * VV[..., None]
    P[..., 1] += 0.08 * np.sin(VV * PI)
    G = np.zeros((nu * nv, len(BON)), F)
    wv = 0.8 * VV * 4 * U * (1 - U)
    b1 = ss(0.40, 0.60, U)
    s0 = ss(0.22, 0.0, U)
    for n_, a_ in ((f"fl_{s}_0", (1 - b1) * (1 - s0)), (f"fl_{s}_1", b1 * (1 - s0)), ("spine_06", s0)):
        G[:, IDX[n_]] += (a_ * (1 - wv)).ravel()
    G[:, IDX[f"vorn_{s}"]] += wv.ravel()
    tuch(teile, P, G, x, nu, nv)


def finger(teile, s, x):
    """Finger selbst, mit Knoten an den Gelenken"""
    for k in range(4):
        c, tt, kn = kurve(FING[k], 150)
        r = np.interp(tt, [0, 0.06, 0.5, 0.85, 1], [0.115, 0.092, 0.060, 0.032, 0.012]) * (
            1 + 0.55 * gl(tt, kn[1], 0.022) + 0.6 * gl(tt, kn[2], 0.02) + 0.35 * gl(tt, 0, 0.03)
        )
        q, N, T, tv, uv = rohr(c * V(x, 1, 1), r, 14)
        b1, b2 = ss(kn[1] - 0.03, kn[1] + 0.03, tv), ss(kn[2] - 0.03, kn[2] + 0.03, tv)
        G = np.zeros((len(q), len(BON)), F)
        G[:, IDX[f"f{k}_{s}_0"]] = 1 - b1
        G[:, IDX[f"f{k}_{s}_1"]] = b1 * (1 - b2)
        G[:, IDX[f"f{k}_{s}_2"]] = b2
        j, w = vier(G)
        f = S.noise(q, 9, 3)
        q = q + N * (0.006 * f)[:, None]
        teile.append(
            Part(
                "l_haut",
                q,
                N,
                T,
                col=np.stack([0.75 + 0.2 * f, 0 * tv, 0.5 + 0.5 * f, 0.25 + 0.25 * np.clip(f * 2, 0, 1)], 1),
                joints=j,
                weights=w,
            )
        )


def huelle(teile):
    for s, x in (("l", -1), ("r", 1)):
        for k in range(4):
            feld(teile, k, s, x)
        vorhaut(teile, s, x)
        finger(teile, s, x)
