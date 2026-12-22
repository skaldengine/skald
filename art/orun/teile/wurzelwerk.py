"""Wurzeln, Moos und Flechten"""

import numpy as np

from held_form import nz
from sdf import F, V, st
from ..form import R, SB
from ..grund import KOPF, baue, hole
from ..leib import Riss
from ..ruestung import KASTEN_R, wurzeln
from ..werk import gussteil, schnuere, zonen

WW = lambda P: R.weights(P, ["chest", "spine", "neck", "clav_r", "arm_r", "fore_r"], 0.085)


@baue
def wurzeln_(z):
    S = wurzeln(z)
    m = {0: "o_wurzel", 3: "o_sinter", 8: "o_stein", 9: "o_moos", 7: "o_bruchholz", 4: "o_riss"}
    S = (
        Riss(S, [SB + V(0, 0.05, 0), V(0.06, 1.36, -0.12)], 0.15, seed=4, haut=(0, 7, 9), tief=0.004, f=14.0)
        if z
        else S
    )
    return gussteil(S, KASTEN_R["wurzeln"], 0.0014, 165000, m, WW)


def bewuchs(P, N, T, n, L, W, seed, w, mat, keep=None):
    """Kurze Halme und Blättchen auf bemoosten Flächen"""
    g = np.random.RandomState(seed)
    p, q = zonen(P, N, T, n, seed, keep)
    d = q + g.normal(0, 0.55, p.shape) + V(0, 0.35, 0)
    d /= np.linalg.norm(d, axis=1)[:, None]
    t = np.linspace(0, 1, 4)
    l = L * g.uniform(0.35, 1.2, n) * (1 + 1.2 * (nz(p, 30, 2, s=seed) > 0.25))
    s = g.normal(0, 0.35, p.shape)
    weg = (
        p[:, None]
        - q[:, None] * 0.0008
        + (d[:, None] * t[None, :, None] + s[:, None] * t[None, :, None] ** 2) * l[:, None, None]
    )
    return schnuere(weg, np.array([W, W * 1.15, W * 0.8, W * 0.1]), w(p.astype(F)), up=q, seiten=2, mat=mat, seed=seed)


@baue
def moos(z):
    out = [
        bewuchs(p.pos, p.nrm, p.tris, 3500 if z else 9000, 0.0062, 0.00065, 3, WW, "o_moosblatt")
        for p in hole("wurzeln_", z)
        if p.mat == "o_moos"
    ]
    G = [p for p in hole("geweih_", z) if p.mat == "o_geweih"][0]
    out.append(
        bewuchs(
            G.pos,
            G.nrm,
            G.tris,
            4500,
            0.0055,
            0.00065,
            5,
            KOPF,
            "o_moosblatt",
            lambda q: (
                (q[:, 0] > 0.02) * (st(0.0, 0.3, nz(q, 13, 3, s=6)) + 0.03) * st(0.55, 0.30, np.abs(q[:, 0])) + 1e-9
            ),
        )
    )
    # Bartflechten: hängende Büschel an der rechten Stange, einzelne links
    g = np.random.RandomState(9)
    m = G.nrm[G.tris[:, 0]][:, 1] < -0.3
    n = 800
    p, q = zonen(
        G.pos,
        G.nrm,
        G.tris[m],
        n,
        8,
        lambda q: st(0.05, 0.30, nz(q, 17, 3, s=8)) * np.where(q[:, 0] > 0, 1.0, 0.22) + 1e-6,
    )
    L = 0.02 + 0.13 * np.clip(nz(p, 9, 2, s=3) + 0.35, 0, 1) * g.rand(n) ** 0.7
    t = np.linspace(0, 1, 9)
    w_ = np.stack(
        [
            nz(np.repeat(p, 9, 0) * 24 + a * 9.0 + np.tile(t, n)[:, None] * 2.2, 1, 3, s=4 + a).reshape(n, 9)
            * 0.012
            * t**0.8
            for a in (0, 1, 2)
        ],
        -1,
    ) * V(1, 0.3, 1)
    weg = p[:, None] + V(0, -1, 0) * (L[:, None] * t)[..., None] + w_
    out.append(schnuere(weg, np.linspace(0.0007, 0.0003, 9), KOPF(p), seiten=3, mat="o_flechte", seed=6))
    return out
