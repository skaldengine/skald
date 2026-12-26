import glob
import os
import sys

import numpy as np

import gltf
import mesh
from human import ROOT, Human, listing, four
from outfit import Torso, belt, headgear, lok, frame, rigid, bag, part, vest
from textile import folds, skin
import skraw
from sdf import V, box, cyl, noise, poly, smax, smin

OUT = os.path.join(ROOT, "tests", "lab", "models")
F = np.float32


def build():
    M = Human()
    M.stand()
    K = M.bone()
    idx = {k[0]: i for i, k in enumerate(K)}
    pose = lambda n: K[idx[n]][2]
    parts = []

    def filled(w):
        W = np.zeros((len(w), len(K)))
        for i, z in enumerate(M.target):
            W[:, z] += w[:, i]
        return W

    def extra(*a, **b):
        t, r = skin(*a, **b)
        parts.append(t)
        return r

    B = M.bend(M.v, M.w)
    W = filled(M.w)
    q = M.g["body"][:, 0]
    middle = B[q].mean(1)
    n = mesh.normals(B, mesh.three(q))
    hand = W[:, [idx["hand_l"], idx["hand_r"], idx["fingers_l"], idx["fingers_r"]]].sum(1)
    arm = pose("arm_r")
    long = lambda p: (
        (p - arm * np.where(p[:, :1] > 0, [[1, 1, 1]], [[-1, 1, 1]]))
        * np.where(p[:, :1] > 0, [[1, 1, 1]], [[-1, 1, 1]])
        @ np.array([0.6, -0.8, 0])
    )
    head = W[:, idx["head"]] > 0.5

    p, w, t, g = M.dress("male_worksuit01")
    p, w = M.bend(p, w), filled(w)
    m = (p[g[:, 0]][:, :, 1].max(1) < 1.06) & (np.abs(p[g[:, 0]][:, :, 0]).max(1) < 0.3)
    g = g[m]
    hq, (hp, hw) = mesh.only(g[:, 0], p, w)
    htq, (ht,) = mesh.only(g[:, 1], t)
    for se, x in (("l", -1), ("r", 1)):
        u, o = pose("foot_" + se), pose("shin_" + se)
        t = np.clip((hp[:, 1] - u[1]) / (o[1] - u[1]), 0, 1)[:, None]
        ax = u + (o - u) * t
        v = (hp - ax) * [1, 0, 1]
        r = np.linalg.norm(v, axis=1)
        tight = 0.056 + 0.020 * np.clip((hp[:, 1] - 0.16) / 0.16, 0, 1)
        k = np.clip((0.40 - hp[:, 1]) / 0.10, 0, 1) * (hp[:, 0] * x > 0)
        target = np.where(r > tight, tight + (r - tight) * 0.18, r)
        hp += v * ((target / r.clip(1e-6) - 1) * k)[:, None]
    hose = extra("pvp_hose", hp, hq, hw, uv=ht, tq=htq, rounded=2)

    p, w, t, g = M.dress("shoes03")
    p, w = M.bend(p, w), filled(w)
    sq, (sp, sw) = mesh.only(g[:, 0], p, w)
    stq, (st,) = mesh.only(g[:, 1], t)
    extra("pvp_boot", sp, sq, sw, uv=st, tq=stq, rounded=1)

    waist = 1.05
    trunk = (middle[:, 1] > 0.90) & ~head[q].any(1) & (middle[:, 1] < 1.60)
    trunk &= ~((np.abs(middle[:, 0]) > 0.3) & (long(middle) > 0.525))
    trunk &= hand[q].max(1) < 0.75
    jq, (jp, jn, jw) = mesh.only(q[trunk], B, n, W)
    thick = 0.016 + 0.010 * np.clip((1.02 - jp[:, 1]) / 0.1, 0, 1) * (np.abs(jp[:, 0]) < 0.25)
    thick = thick - 0.006 * np.clip((long(jp) - 0.40) / 0.1, 0, 1) * (np.abs(jp[:, 0]) > 0.3)
    jp = mesh.smoothen(jp, jq, 6, 0.6) + jn * thick[:, None]
    jacket = extra("pvp_jacket", jp, jq, jw, rounded=2, do=lambda p, n: p + n * folds(p, n, arm, waist)[:, None])

    h = (hand[q].min(1) > 0.35) | ((long(middle) > 0.505) & (np.abs(middle[:, 0]) > 0.3))
    gq, (gp, gn, gw) = mesh.only(q[h], B, n, W)
    onto = 0.0022 + 0.016 * np.clip((0.555 - long(gp)) / 0.04, 0, 1)
    extra("pvp_glove", gp + gn * onto[:, None], gq, gw, rounded=2)

    P, N, UV, T = [], [], [], []
    k = B[np.unique(q)]
    k = k[W[np.unique(q), idx["head"]] > 0.9]
    KO = np.array([0, k[:, 1].max() - 0.106, k[:, 2].max() - 0.118])
    for _, _, p, n1, uv, t in gltf.lies(glob.glob(os.path.join(ROOT, "cache/pvp_sources/old_gas_mask/*.gltf"))[0]):
        P, N, UV, T = p * [-1, 1, -1] * 1.04, n1 * [-1, 1, -1], uv, t
    mw = np.zeros((len(P), len(K)))
    y = P[:, 1]
    s = np.clip((-0.20 - y) / 0.60, 0, 1)
    new = P.copy()
    new[:, 1] = np.where(y < -0.20, -0.20 - np.where(s < 1, s * 0.27, 0.27 + (-0.80 - y)), y)
    b = s * s * (3 - 2 * s)
    new[:, 0] -= 0.115 * b
    new[:, 2] += -0.055 * np.sin(np.pi * s) + 0.005 * b
    P = new + KO
    mw[:, idx["head"]] = 1 - np.clip(s * 1.3, 0, 1)
    mw[:, idx["chest"]] = np.clip(s * 1.3, 0, 1) * (1 - 0.55 * b)
    mw[:, idx["spine"]] = np.clip(s * 1.3, 0, 1) * 0.55 * b
    C = np.zeros((len(P), 4), F)
    C[:, 0], C[:, 2] = 1, 0.45
    parts.append(skraw.Part("pvp_mask", P, N, T, UV, C, *four(mw)))

    fuller = Torso(*[np.concatenate(x) for x in zip(jacket, hose)])
    L = Torso(*jacket)
    firm = lambda n: rigid(four(np.eye(len(K))[[idx[n]]]))
    f = vest(L)
    parts.append(part("pvp_vest", f, (-0.25, 1.05, -0.26), (0.25, 1.50, 0.26), 0.0046, L.weight, L.d))
    f = belt(fuller)
    parts.append(part("pvp_leather", f, (-0.26, 0.95, -0.25), (0.26, 1.06, 0.25), 0.0045, fuller.weight, fuller.d))

    def on(x, y, front, g, deep, textile="pvp_bag", d=0.0, **a):
        c, n = L.spot(x, y, front) if y > 1.03 else fuller.spot(x, y, front)
        n = n * [1, 0.35, 1]
        R = frame(n, d)
        f, lo, hi = bag(c + R[:, 2] * deep, R, g, **a)
        w = L.weight(np.array([c])) if y > 1.03 else fuller.weight(np.array([c]))
        parts.append(part(textile, f, lo, hi, 0.0036, rigid(w), fuller.d))

    for i, x in enumerate((0.115, 0.030, -0.052)):
        on(x, 1.135, -1, (0.074, 0.135, 0.034), 0.030, d=(3, -1, 2)[i])
    on(0.088, 1.315, -1, (0.070, 0.085, 0.024), 0.031, flap=0.45)
    on(0.165, 0.975, 1, (0.105, 0.125, 0.06), 0.006, flap=0.3)
    on(-0.150, 0.985, 1, (0.12, 0.11, 0.055), 0.006, flap=0.32)
    c, n = L.spot(-0.112, 1.335, -1)
    R = frame(n * [1, 0.3, 1], -6)
    c = c + R[:, 2] * 0.030
    funk = lambda p, c=c, R=R: (
        np.minimum(
            smin(
                box(lok(p, c, R), V(0, -0.005, 0.015), V(0.027, 0.055, 0.014), 0.005),
                cyl(lok(p, c, R), V(0.013, 0.045, 0.014), V(0.013, 0.066, 0.014), 0.0065, 0.001),
                0.002,
            ),
            poly(lok(p, c, R), [V(-0.013, 0.045, 0.014), V(-0.013, 0.12, 0.015), V(-0.017, 0.21, 0.024)], 0.0032),
        )
        - 0.0008 * (np.abs(((lok(p, c, R)[:, 1] * 160) % 1) - 0.5) < 0.25) * (lok(p, c, R)[:, 1] < 0.02)
    )
    parts.append(part("pvp_metal", funk, c - 0.12, c + [0.12, 0.26, 0.12], 0.0025, rigid(L.weight(np.array([c])))))

    c, n = L.spot(0, 1.27, 1)
    c = c + [0, 0, 0.025]
    fold = lambda p: 0.004 * noise(p, 13, 3, seed=6)

    def sack(p):
        q = (p - c.astype(F)) @ frame(np.array([0, 0.06, 1.0]))
        belly = 0.012 * np.clip(1 - (q[:, 1] / 0.18) ** 2, 0, 1)
        a = box(q, V(0, -0.01, 0.062), V(0.135, 0.165, 0.052), 0.035) - fold(p) - belly
        kl = box(q, V(0, 0.115, 0.068), V(0.141, 0.062, 0.062), 0.034) - fold(p) * 0.8 - belly
        a = np.minimum(a, kl)
        a = np.minimum(a, box(q, V(0, -0.075, 0.135), V(0.095, 0.070, 0.024), 0.016) - fold(p))
        for x in (-0.075, 0.075):
            g = np.maximum(np.abs(a - 0.0015) - 0.0014, np.abs(q[:, 0] - x) - 0.0125)
            a = np.minimum(a, np.maximum(g, -q[:, 2] + 0.03))
        return a

    def roller(p):
        q = p - (c + [0, 0.215, 0.075]).astype(F)
        r = np.sqrt(q[:, 1] ** 2 + q[:, 2] ** 2)
        a = r - 0.062 - 0.004 * noise(p * V(0.6, 1, 1), 22, 2, seed=7)
        for x in (-0.09, 0.09):
            a = a + 0.011 * np.exp(-(((q[:, 0] - x) / 0.016) ** 2))
        sp = np.abs(((r * 95 + np.arctan2(q[:, 1], q[:, 2]) / 6.283) % 1) - 0.5)
        e = np.abs(q[:, 0]) - 0.185 + 0.006 * (sp < 0.12)
        return smax(a, e, 0.012)

    wr = rigid(L.weight(np.array([c + [0, 0, -0.02]])))
    parts.append(part("pvp_sack", sack, c - [0.18, 0.22, 0.04], c + [0.18, 0.22, 0.20], 0.0045, wr, L.d))
    parts.append(part("pvp_team", roller, c + [-0.22, 0.13, -0.02], c + [0.22, 0.31, 0.17], 0.0045, wr, sack))

    ar = pose("arm_l")

    def bandage(p):
        l = (p - ar.astype(F)) @ np.array([-0.6, -0.8, 0], F)
        a = np.abs(L.d(p) - 0.005 - 0.0018 * noise(p, 40, 2, seed=5)) - 0.0022
        a = smax(a, np.abs(l - 0.135 - 0.006 * noise(p, 12, 2, seed=1)) - 0.047, 0.003)
        return np.maximum(a, p[:, 0] + 0.17)

    m = ar + 0.135 * np.array([-0.6, -0.8, 0])
    parts.append(part("pvp_team", bandage, m - 0.12, m + 0.12, 0.0032, L.weight, L.d))
    HL = Torso(*hose)
    for n, x in (("l", -1), ("r", 1)):
        kn = pose("shin_" + n) + [0, 0.01, 0]

        def knee(p, kn=kn):
            y, xx = p[:, 1] - kn[1], p[:, 0] - kn[0]
            d = HL.d(p)
            r = np.sqrt((xx / 0.064) ** 2 + (y / 0.088) ** 2) * 0.064 - 0.064
            s = smax(np.abs(d - 0.012 - 0.010 * np.clip(-r / 0.064, 0, 1)) - 0.005, r, 0.006)
            s = s + 0.002 * np.exp(-(((np.abs(y) - 0.03) / 0.003) ** 2))
            s = np.maximum(s, p[:, 2] - kn[2])
            g = smax(np.abs(d - 0.004) - 0.0025, np.abs(np.abs(y) - 0.045) - 0.011, 0.002)
            return np.minimum(s, np.maximum(g, np.abs(xx) - 0.13))

        wt = rigid(four(np.eye(len(K))[[idx["shin_" + n]]] * 0.6 + np.eye(len(K))[[idx["leg_" + n]]] * 0.4))
        parts.append(part("pvp_leather", knee, kn - 0.15, kn + 0.15, 0.0040, wt, HL.d))
        fu = pose("foot_" + n)

        def gaiter(p, fu=fu, x=x):
            d, y = HL.d(p), p[:, 1]
            a = np.abs(d - 0.005 - 0.0016 * noise(p, 24, 2, seed=5)) - 0.0035
            a = smax(a, np.abs(y - 0.185 - 0.02 * (p[:, 2] < fu[2]) * 0) - 0.095, 0.004)
            for h in (0.115, 0.185, 0.255):
                g = smax(np.abs(d - 0.0095) - 0.0024, np.abs(y - h) - 0.010, 0.002)
                a = np.minimum(a, g)
            return np.maximum(a, -p[:, 0] * x + 0.01)

        m = fu * [1, 0, 1] + [0, 0.185, 0]
        parts.append(
            part("pvp_leather", gaiter, m - [0.12, 0.13, 0.13], m + [0.12, 0.13, 0.13], 0.0040, HL.weight, HL.d)
        )

    hood, helm, band, lamp = headgear(KO.astype(F))
    hg = np.array([0, KO[1] - 0.13, 0])

    def wh(P):
        t = np.clip((hg[1] - P[:, 1]) / 0.07, 0, 1)
        X = np.zeros((len(P), len(K)))
        X[:, idx["head"]], X[:, idx["neck"]], X[:, idx["chest"]] = 1 - t, t * (1 - t * 0.7), t * t * 0.7
        return four(X)

    ko = KO
    parts.append(part("pvp_hood", hood, ko - [0.19, 0.30, 0.19], ko + [0.19, 0.17, 0.22], 0.0050, wh))
    parts.append(part("pvp_helm", helm, ko - [0.19, 0.12, 0.20], ko + [0.19, 0.18, 0.21], 0.0036, firm("head")))
    parts.append(part("pvp_colour", band, ko - [0.03, 0.06, 0.20], ko + [0.03, 0.18, 0.21], 0.0030, firm("head")))
    parts.append(part("pvp_metal", lamp, ko + [0.09, 0.0, -0.13], ko + [0.17, 0.10, 0.02], 0.002, firm("head")))
    return parts, K


COLOUR = dict(pvp_hose=(0.35, 0.36, 0.30), pvp_jacket=(0.45, 0.42, 0.34), pvp_team=(0.8, 0.45, 0.1),
             pvp_colour=(0.9, 0.5, 0.1), pvp_vest=(0.3, 0.3, 0.27), pvp_helm=(0.35, 0.4, 0.35),
             pvp_mask=(0.25, 0.25, 0.25), pvp_hood=(0.4, 0.38, 0.33), pvp_sack=(0.4, 0.33, 0.24))  # fmt: skip

if __name__ == "__main__":
    from time import time

    clock = time()
    parts, K = build()
    print("built in %.0f s" % (time() - clock))
    for t in parts:
        print("  %-14s %7d" % (t.mat, len(t.tris)))
    if "--gaze" in sys.argv:
        b = [(np.asarray(t.pos, float), t.tris, COLOUR.get(t.mat, (0.25, 0.22, 0.2))) for t in parts]
        mesh.gaze(os.path.join(ROOT, "cache", "pvp_gaze.png"), b, ("front", "side", "behind", "slanted"), 1000)
        c = [0, 1.45, 0]
        mesh.gaze(os.path.join(ROOT, "cache", "pvp_gaze2.png"), b, ("front", "side", "slanted"), 1000, c, 0.85)
    skraw.write(os.path.join(OUT, "pvp_soldier.skraw"), parts, listing(K))
