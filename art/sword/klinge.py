"""Klinge mit Hohlkehle und Scharten"""

import numpy as np
from lib import grid_faces, mesh_obj

from .gravur import TX1, TY, fuller_hw
from .werkstatt import CM, C


def zprof(yy, w, T, fhw):
    """Dicke der Klinge im Abstand yy von der Mitte: Grat, Schneide, Hohlkehle"""
    v = yy / w[:, None].clip(1e-4)
    Tn = T[:, None]
    z = np.where(
        v < 0.64,
        Tn * (1 - 0.30 * (v / 0.64) ** 1.6),
        Tn * 0.70 * (1 - (v - 0.64) / 0.36) + 0.010 * np.clip((v - 0.64) / 0.36, 0, 1),
    )
    dep = 0.15 * np.clip(fhw / 0.82, 0, 1)[:, None] * np.minimum(1, T[:, None] / 0.2)
    q = np.clip(yy / fhw[:, None], 0, 1)
    return np.minimum(z, z) - dep * (1 - q**2) ** 0.8


def klinge(stahl):
    """Klinge als Gitter aus Querschnitten"""
    L = 92.0
    nx = 1700
    x = np.concatenate([np.linspace(0, 78, 1250, endpoint=False), np.linspace(78, L, nx - 1250)])
    w = 2.75 - 0.55 * (x / 80)
    tip = np.clip((L - x) / 15.0, 0, 1)
    w = w * np.where(tip < 1, (1 - (1 - tip) ** 2.1) ** 0.62, 1)
    rn = np.random.RandomState(3)
    nick = np.zeros((2, nx))
    for k in range(26):
        c = rn.uniform(9, 84)
        nick[rn.randint(2)] += rn.uniform(0.008, 0.05) * np.exp(-(((x - c) / rn.uniform(0.04, 0.16)) ** 2))
    T = (0.30 - 0.10 * x / 80) * np.clip(w / 2.0, 0, 1) ** 0.7
    fhw = np.maximum(fuller_hw(x), 1e-3)
    fhw = np.minimum(fhw, w * 0.6)
    qa = np.linspace(0, 1, 32)
    qb = np.linspace(0, 1, 18)[1:]
    qc = np.linspace(0, 1, 22)[1:]
    halfY = np.concatenate(
        [
            fhw[:, None] * qa,
            fhw[:, None] + (0.64 * w - fhw)[:, None] * qb,
            (0.64 * w)[:, None] + (0.36 * w)[:, None] * qc,
        ],
        1,
    )

    VV = (halfY / w[:, None].clip(1e-4)) ** 22
    Zh = zprof(halfY, w, T, fhw)
    nh = halfY.shape[1]
    V = []
    F = []
    UV = []
    FU = []
    for sgz in (1, -1):
        y = np.concatenate(
            [
                -halfY[:, :0:-1] * (1 - (nick[0] / w.clip(0.2))[:, None] * VV[:, :0:-1]),
                halfY * (1 - (nick[1] / w.clip(0.2))[:, None] * VV),
            ],
            1,
        )
        z = np.concatenate([Zh[:, :0:-1], Zh], 1)
        X_ = np.broadcast_to(x[:, None], y.shape)
        F.append(grid_faces(nx, y.shape[1], off=sum(len(q) for q in V), flip=sgz < 0))
        V.append(np.stack([X_, y, z * sgz], -1).reshape(-1, 3))
        UV.append(np.stack([X_ / TX1, y / (2 * TY) + 0.5], -1).reshape(-1, 2))
        FU.append((np.abs(y) < fhw[:, None] * 0.99).astype(np.float32).ravel())
    mesh_obj(
        "Blade", np.vstack(V) * CM, [np.vstack(F)], stahl, dict(fuller=np.concatenate(FU)), uv=np.vstack(UV), coll=C
    )
