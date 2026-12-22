"""Maske, Helm, Brust, Schultern, Schienen, Hände und Stiefel"""

import os
import pickle

import numpy as np

import skraw
from held_form import Form, duenner, netz
from held_maske import c, helm, maske
from held_ruestung import KASTEN, R, SB, armschiene, beinschiene, brust, hand, schulterblech, stiefel, tier
from orte import ROOT
from sdf import F, V
from .knochen import DIR, fest
from .platten import lamellen
from .schnur import band
from .stueck import beide, gussteil, trennen
from .verzeichnis import KOPF, baue


@baue
def maske_():
    S = maske()
    return gussteil(
        S,
        ((-0.125, 1.50, -0.165), (0.125, 1.80, 0.01)),
        0.00075,
        170000,
        {0: "h_maske", 1: "h_zahn", 2: "h_dunkel", 3: "h_maske", 4: "h_dunkel", 5: "h_maske"},
        KOPF,
    )


@baue
def helm_():
    S = helm()
    return gussteil(
        S,
        ((-0.15, 1.58, -0.14), (0.15, 1.90, 0.19)),
        0.0008,
        150000,
        {0: "h_eisen", 1: "h_bronze", 4: "h_dunkel"},
        KOPF,
    )


@baue
def gesicht():
    """Dunkler Kopf hinter der Maske, in den Augenhöhlen zwei schwach glimmende Augen"""
    S = Form()
    S.ell((0, 1.672, -0.004), (0.074, 0.098, 0.080))
    S.ell((0, 1.62, -0.03), (0.052, 0.07, 0.055), 0.03)
    S.kurve([(0, 1.60, 0.01), (0, 1.47, 0.025)], [0.058, 0.066], 0.03, sp=False)
    a = gussteil(
        S,
        ((-0.1, 1.42, -0.12), (0.1, 1.8, 0.12)),
        0.003,
        6000,
        {0: "h_dunkel"},
        lambda P: R.weights(P, ["head", "neck", "chest"], 0.06),
    )
    E = Form()
    E.ell(c(3.0, 0.95, 7.7), (0.0135,) * 3)
    b = gussteil(E, ((-0.06, 1.65, -0.10), (0.06, 1.70, -0.05)), 0.0009, 2500, {0: "h_auge"}, KOPF)
    for p in b:
        p.col[:, 2] = np.exp(-(((1 + p.nrm[:, 2]) / 0.055) ** 2))  # nur die Iris glimmt (glow_mask = -1)
    return a + b


@baue
def brust_():
    S = brust()
    return gussteil(
        S, KASTEN["brust"], 0.0009, 200000, {0: "h_eisen", 1: "h_bronze", 4: "h_dunkel"}, lambda P: fest(P, chest=1.0)
    )


def tiere():
    c_ = os.path.join(DIR, "tier.pkl")
    if os.path.exists(c_) and os.path.getmtime(c_) > os.path.getmtime(os.path.join(ROOT, "art", "held_ruestung.py")):
        return pickle.load(open(c_, "rb"))
    S = tier()
    P, N, T = netz(S, *KASTEN["tier"], 0.0008)
    out = []
    for z in (60000, 24000):
        p, n, t = duenner(S, P, N, T, z)
        out.append(
            trennen(S, p, n, t, {0: "h_bronze", 1: "h_zahn", 3: "h_bronze", 4: "h_dunkel"}, lambda q: fest(q, hips=1.0))
        )
    pickle.dump(out, open(c_, "wb"))
    return out


def setze(L, mitte, vorn, oben, sc, w):
    """Tierkopf mit Blickrichtung vorn an einen Ort setzen"""
    z = -np.asarray(vorn, float)
    z /= np.linalg.norm(z)
    x = np.cross(np.asarray(oben, float), z)
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    M = np.stack([x, y, z], 1)
    out = []
    for p in L:
        P = (p.pos @ M.T * sc + np.asarray(mitte)).astype(F)
        out.append(skraw.Part(p.mat, P, (p.nrm @ M.T).astype(F), p.tris, p.uv, p.col, *w(P)))
    return out


@baue
def schultern():
    G, K = tiere()
    w = lambda P: fest(P, clav_r=0.42, arm_r=0.58)
    v = V(0.80, 0.20, -0.60)
    v = v / np.linalg.norm(v)
    out = setze(G, SB + v * 0.090 + V(0, 0.004, 0), v, (-0.26, 0.96, 0.06), 0.98, w) + gussteil(
        schulterblech(), KASTEN["schulterblech"], 0.0009, 42000, {0: "h_eisen", 1: "h_bronze"}, w
    )
    # Kappe darunter und Lamellenreihen am Oberarm
    ax = R.d
    o = -R.inw
    f = V(0, 0, -1)
    A = R.A
    for i in range(5):
        h = 0.075 + 0.0335 * i
        rr = 0.083 - 0.0035 * i
        n = 9
        th = np.radians(np.linspace(-112, 112, n + 1) + (12.5 if i % 2 else 0) - 6)
        th = th[: n + (0 if i % 2 else 1)]
        D = np.cos(th)[:, None] * o + np.sin(th)[:, None] * f
        Xt = -np.sin(th)[:, None] * o + np.cos(th)[:, None] * f
        C = A + ax * h + D * (rr + 0.0016 * (np.arange(len(th)) % 2))[:, None]
        Y = np.broadcast_to(-ax, C.shape) * np.cos(0.13) + D * -np.sin(0.13)
        Xx = np.where((np.cross(Xt, Y) * D).sum(1)[:, None] > 0, Xt, -Xt)
        w = (
            lambda i: (
                lambda P: (
                    fest(P, clav_r=0.30 * (1 - i / 3), arm_r=1 - 0.30 * (1 - i / 3)) if i < 3 else fest(P, arm_r=1.0)
                )
            )
        )(i)
        out += lamellen(C, Xx, Y, 0.036, 0.052, rr, 20 + i, w=w, oben=i == 0)
    # Stoffpolster unter den Lamellen, Bronzekante unten
    th = np.radians(np.linspace(-118, 118, 40))
    D = np.cos(th)[:, None] * o + np.sin(th)[:, None] * f
    out.append(band(A + ax * 0.238 + D * 0.0675, D, 0.012, 0.0035, lambda P: fest(P, arm_r=1.0), "h_leder"))
    S = Form(False)
    S.kurve([A + ax * 0.03, A + ax * 0.12, A + ax * 0.232], [0.079, 0.077, 0.066])
    S.schale(0.006)
    S.ebene(A - o * 0.030, -o, 0.004)
    S.ebene(A + ax * 0.05, -ax, 0.003)
    S.ebene(A + ax * 0.236, ax, 0.002)
    out += gussteil(
        S, ((0.12, 1.18, -0.10), (0.42, 1.52, 0.12)), 0.0022, 6000, {0: "h_leder"}, lambda P: fest(P, arm_r=1.0)
    )
    return beide(out)


@baue
def schienen():
    a = gussteil(
        armschiene(),
        KASTEN["armschiene"],
        0.0009,
        36000,
        {0: "h_eisen", 1: "h_bronze", 5: "h_leder", 6: "h_schnur3"},
        lambda P: fest(P, fore_r=1.0),
    )
    b = gussteil(
        beinschiene(),
        KASTEN["beinschiene"],
        0.001,
        40000,
        {0: "h_eisen", 1: "h_bronze", 5: "h_leder"},
        lambda P: fest(P, shin_r=1.0),
    )
    k = setze(
        tiere()[1],
        V(0.100, 0.505, -0.052),
        (0.08, 0.10, -1),
        (0, 1, 0.10),
        0.74,
        lambda P: fest(P, shin_r=0.62, leg_r=0.38),
    )
    return beide(a + b + k)


@baue
def haende():
    return beide(
        gussteil(
            hand(),
            KASTEN["hand"],
            0.0007,
            46000,
            {0: "h_eisen", 1: "h_bronze", 5: "h_leder"},
            lambda P: R.weights(P, ["fore_r", "hand_r", "fingers_r"], 0.026),
        )
    )


@baue
def stiefel_():
    return beide(
        gussteil(
            stiefel(),
            KASTEN["stiefel"],
            0.0008,
            40000,
            {0: "h_eisen", 1: "h_bronze", 5: "h_leder", 7: "h_sohle"},
            lambda P: R.weights(P, ["shin_r", "foot_r", "toe_r"], 0.05),
        )
    )
