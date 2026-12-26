import os
import pickle

import numpy as np

import skraw
from hero_form import Form, thinner, mesh
from hero_mask import c, helm, mask
from hero_armour import CASING, R, SB, vambrace, greave, chest, hand, pauldron, boot, animal
from places import ROOT
from sdf import F, V
from .bone import DIR, firm
from .slabs import slats
from .cord import band
from .piece import both, casting, separate
from .directory import HEAD, construct


@construct
def mask_():
    S = mask()
    return casting(
        S,
        ((-0.125, 1.50, -0.165), (0.125, 1.80, 0.01)),
        0.00075,
        170000,
        {0: "h_mask", 1: "h_tooth", 2: "h_dark", 3: "h_mask", 4: "h_dark", 5: "h_mask"},
        HEAD,
    )


@construct
def helm_():
    S = helm()
    return casting(
        S,
        ((-0.15, 1.58, -0.14), (0.15, 1.90, 0.19)),
        0.0008,
        150000,
        {0: "h_iron", 1: "h_bronze", 4: "h_dark"},
        HEAD,
    )


@construct
def face():
    S = Form()
    S.elbow((0, 1.672, -0.004), (0.074, 0.098, 0.080))
    S.elbow((0, 1.62, -0.03), (0.052, 0.07, 0.055), 0.03)
    S.curve([(0, 1.60, 0.01), (0, 1.47, 0.025)], [0.058, 0.066], 0.03, sp=False)
    a = casting(
        S,
        ((-0.1, 1.42, -0.12), (0.1, 1.8, 0.12)),
        0.003,
        6000,
        {0: "h_dark"},
        lambda P: R.weights(P, ["head", "neck", "chest"], 0.06),
    )
    E = Form()
    E.elbow(c(3.0, 0.95, 7.7), (0.0135,) * 3)
    b = casting(E, ((-0.06, 1.65, -0.10), (0.06, 1.70, -0.05)), 0.0009, 2500, {0: "h_eye"}, HEAD)
    for p in b:
        p.col[:, 2] = np.exp(-(((1 + p.nrm[:, 2]) / 0.055) ** 2))
    return a + b


@construct
def chest_():
    S = chest()
    return casting(
        S, CASING["chest"], 0.0009, 200000, {0: "h_iron", 1: "h_bronze", 4: "h_dark"}, lambda P: firm(P, chest=1.0)
    )


def animals():
    c_ = os.path.join(DIR, "animal.pkl")
    if os.path.exists(c_) and os.path.getmtime(c_) > os.path.getmtime(os.path.join(ROOT, "art", "hero_armour.py")):
        return pickle.load(open(c_, "rb"))
    S = animal()
    P, N, T = mesh(S, *CASING["animal"], 0.0008)
    out = []
    for z in (60000, 24000):
        p, n, t = thinner(S, P, N, T, z)
        out.append(
            separate(S, p, n, t, {0: "h_bronze", 1: "h_tooth", 3: "h_bronze", 4: "h_dark"}, lambda q: firm(q, hips=1.0))
        )
    pickle.dump(out, open(c_, "wb"))
    return out


def put(L, middle, front, upper, sc, w):
    z = -np.asarray(front, float)
    z /= np.linalg.norm(z)
    x = np.cross(np.asarray(upper, float), z)
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    M = np.stack([x, y, z], 1)
    out = []
    for p in L:
        P = (p.pos @ M.T * sc + np.asarray(middle)).astype(F)
        out.append(skraw.Part(p.mat, P, (p.nrm @ M.T).astype(F), p.tris, p.uv, p.col, *w(P)))
    return out


@construct
def shoulders():
    G, K = animals()
    w = lambda P: firm(P, clav_r=0.42, arm_r=0.58)
    v = V(0.80, 0.20, -0.60)
    v = v / np.linalg.norm(v)
    out = put(G, SB + v * 0.090 + V(0, 0.004, 0), v, (-0.26, 0.96, 0.06), 0.98, w) + casting(
        pauldron(), CASING["pauldron"], 0.0009, 42000, {0: "h_iron", 1: "h_bronze"}, w
    )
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
                    firm(P, clav_r=0.30 * (1 - i / 3), arm_r=1 - 0.30 * (1 - i / 3)) if i < 3 else firm(P, arm_r=1.0)
                )
            )
        )(i)
        out += slats(C, Xx, Y, 0.036, 0.052, rr, 20 + i, w=w, upper=i == 0)
    th = np.radians(np.linspace(-118, 118, 40))
    D = np.cos(th)[:, None] * o + np.sin(th)[:, None] * f
    out.append(band(A + ax * 0.238 + D * 0.0675, D, 0.012, 0.0035, lambda P: firm(P, arm_r=1.0), "h_leather"))
    S = Form(False)
    S.curve([A + ax * 0.03, A + ax * 0.12, A + ax * 0.232], [0.079, 0.077, 0.066])
    S.shell(0.006)
    S.plane(A - o * 0.030, -o, 0.004)
    S.plane(A + ax * 0.05, -ax, 0.003)
    S.plane(A + ax * 0.236, ax, 0.002)
    out += casting(
        S, ((0.12, 1.18, -0.10), (0.42, 1.52, 0.12)), 0.0022, 6000, {0: "h_leather"}, lambda P: firm(P, arm_r=1.0)
    )
    return both(out)


@construct
def splints():
    a = casting(
        vambrace(),
        CASING["vambrace"],
        0.0009,
        36000,
        {0: "h_iron", 1: "h_bronze", 5: "h_leather", 6: "h_cord3"},
        lambda P: firm(P, fore_r=1.0),
    )
    b = casting(
        greave(),
        CASING["greave"],
        0.001,
        40000,
        {0: "h_iron", 1: "h_bronze", 5: "h_leather"},
        lambda P: firm(P, shin_r=1.0),
    )
    k = put(
        animals()[1],
        V(0.100, 0.505, -0.052),
        (0.08, 0.10, -1),
        (0, 1, 0.10),
        0.74,
        lambda P: firm(P, shin_r=0.62, leg_r=0.38),
    )
    return both(a + b + k)


@construct
def hands():
    return both(
        casting(
            hand(),
            CASING["hand"],
            0.0007,
            46000,
            {0: "h_iron", 1: "h_bronze", 5: "h_leather"},
            lambda P: R.weights(P, ["fore_r", "hand_r", "fingers_r"], 0.026),
        )
    )


@construct
def boot_():
    return both(
        casting(
            boot(),
            CASING["boot"],
            0.0008,
            40000,
            {0: "h_iron", 1: "h_bronze", 5: "h_leather", 7: "h_sole"},
            lambda P: R.weights(P, ["shin_r", "foot_r", "toe_r"], 0.05),
        )
    )
