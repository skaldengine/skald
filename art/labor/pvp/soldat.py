"""Die Soldaten der Arena: Körper, Hose und Stiefel aus MakeHuman, Jacke und Handschuhe daraus gemacht, Gasmaske von
Poly Haven, alles andere aus Abstandsfunktionen. Schreibt pvp_soldat.skraw, die Farbe der Mannschaft
kommt mit `paint` dazu (pvp_team, pvp_farbe).
python art/labor/pvp/soldat.py [--blick]"""

import glob
import os
import sys

import numpy as np

import gltf
import mensch
import netz
from mensch import ROOT, Mensch, liste, vier
from montur import Leib, guertel, kopfzeug, lok, rahmen, starr, tasche, teil, weste
import skraw
from sdf import V, box, cyl, noise, poly, smax, smin

OUT = os.path.join(ROOT, "games", "labor", "models")
F = np.float32


def falten(p, n, arm, taille):
    """Falten der Jacke: quer zum Arm, um den Ellbogen dichter, an der Taille gestaucht"""
    f = np.zeros(len(p))
    for m in (-1, 1):
        d = mensch.ARM * [m, 1, 1]
        a = p - arm * [m, 1, 1]
        l = a @ d
        q = a - l[:, None] * d
        w = np.arctan2(q[:, 2], q @ mensch.ein([-0.8 * m, -0.6, 0]))
        k = np.clip((np.abs(p[:, 0]) - 0.17) / 0.05, 0, 1) * (p[:, 0] * m > 0)
        z = np.stack([l * 26, np.sin(w) * 0.9, np.cos(w) * 0.9 + m * 3], 1).astype(F)
        r = 1 - np.abs(noise(z, 1, 2, seed=11)) * 2.2
        ell = np.exp(-(((l - 0.27) / 0.10) ** 2)) + 0.6 * np.exp(-(((l - 0.50) / 0.07) ** 2)) + 0.25
        f += k * ell * r * 0.0055
    z = np.stack([p[:, 0] * 7, p[:, 1] * 34 + p[:, 0] * 8, p[:, 2] * 7], 1).astype(F)
    r = 1 - np.abs(noise(z, 1, 2, seed=12)) * 2.2
    k = np.clip((0.19 - np.abs(p[:, 0])) / 0.05, 0, 1)
    f += k * r * (0.0025 + 0.004 * np.exp(-(((p[:, 1] - taille) / 0.07) ** 2)))
    return f


def haut(stoff, p, q, w, mitte=None, uv=None, tq=None, runden=2, rauh=0.3, tun=None):
    """Netz aus Vierecken verfeinern und zu einem fertigen Teil machen"""
    for _ in range(runden):
        p, q, (w,) = netz.fein(p, q, (w,))
        if uv is not None:
            uv, tq = netz.fein_uv(uv, tq)
    n = netz.normalen(p, netz.drei(q))
    if tun:
        p = tun(p, n)
        n = netz.normalen(p, netz.drei(q))
    if uv is None:
        P, N, T, UV, w2 = p, n, netz.drei(q), None, w
    else:
        P, N, UV, T, (w2,) = netz.ecken(p, n, q, uv, tq, (w,))
        UV = UV * [1, -1] + [0, 1]
    C = np.zeros((len(P), 4), F)
    A = netz.nachbarn(q, len(p))
    hohl = p
    for _ in range(4):
        hohl = A @ hohl
    tief = ((hohl - p) * n).sum(1)
    if uv is not None:
        u = np.unique(np.stack([q.ravel(), tq.ravel()], 1), axis=0)
        tief = tief[u[:, 0]]
    C[:, 0] = np.clip(1 - tief * 160, 0.35, 1)
    C[:, 2] = np.clip(0.42 + rauh * noise(P.astype(F), 9, 2, seed=3) - tief * 60, 0, 1)
    return skraw.Part(stoff, P, N, T, UV, C, *vier(w2)), (p, n, w)


def bau():
    M = Mensch()
    M.stand()
    K = M.knochen()
    idx = {k[0]: i for i, k in enumerate(K)}
    lage = lambda n: K[idx[n]][2]
    teile = []

    def voll(w):
        """Gewichte je Knochen von Skald, alle Spalten"""
        W = np.zeros((len(w), len(K)))
        for i, z in enumerate(M.ziel):
            W[:, z] += w[:, i]
        return W

    def dazu(*a, **b):
        t, r = haut(*a, **b)
        teile.append(t)
        return r

    # ---- Haut als Grundlage
    B = M.biege(M.v, M.w)
    W = voll(M.w)
    q = M.g["body"][:, 0]
    mitte = B[q].mean(1)
    n = netz.normalen(B, netz.drei(q))
    hand = W[:, [idx["hand_l"], idx["hand_r"], idx["fingers_l"], idx["fingers_r"]]].sum(1)
    arm = lage("arm_r")
    lang = lambda p: (p - arm * np.where(p[:, :1] > 0, [[1, 1, 1]], [[-1, 1, 1]])) * np.where(
        p[:, :1] > 0, [[1, 1, 1]], [[-1, 1, 1]]
    ) @ np.array([0.6, -0.8, 0])
    kopf = W[:, idx["head"]] > 0.5

    # Hose: MakeHumans Latzhose bis zum Gürtel
    p, w, t, g = M.kleid("male_worksuit01")
    p, w = M.biege(p, w), voll(w)
    m = (p[g[:, 0]][:, :, 1].max(1) < 1.06) & (np.abs(p[g[:, 0]][:, :, 0]).max(1) < 0.3)
    g = g[m]
    hq, (hp, hw) = netz.nur(g[:, 0], p, w)
    htq, (ht,) = netz.nur(g[:, 1], t)
    # Unten in Gamaschen gesteckt
    for se, x in (("l", -1), ("r", 1)):
        u, o = lage("foot_" + se), lage("shin_" + se)
        t = np.clip((hp[:, 1] - u[1]) / (o[1] - u[1]), 0, 1)[:, None]
        ax = u + (o - u) * t
        v = (hp - ax) * [1, 0, 1]
        r = np.linalg.norm(v, axis=1)
        eng = 0.056 + 0.020 * np.clip((hp[:, 1] - 0.16) / 0.16, 0, 1)
        k = np.clip((0.40 - hp[:, 1]) / 0.10, 0, 1) * (hp[:, 0] * x > 0)
        ziel = np.where(r > eng, eng + (r - eng) * 0.18, r)
        hp += v * ((ziel / r.clip(1e-6) - 1) * k)[:, None]
    hose = dazu("pvp_hose", hp, hq, hw, uv=ht, tq=htq, runden=2)

    # Stiefel: Schuhe, darüber ein Schaft bis über die Hosenbeine
    p, w, t, g = M.kleid("shoes03")
    p, w = M.biege(p, w), voll(w)
    sq, (sp, sw) = netz.nur(g[:, 0], p, w)
    stq, (st,) = netz.nur(g[:, 1], t)
    dazu("pvp_stiefel", sp, sq, sw, uv=st, tq=stq, runden=1)

    # Jacke: Rumpf und Arme der Haut, aufgedickt und in Falten gelegt
    taille = 1.05
    rumpf = (mitte[:, 1] > 0.90) & ~kopf[q].any(1) & (mitte[:, 1] < 1.60)
    rumpf &= ~((np.abs(mitte[:, 0]) > 0.3) & (lang(mitte) > 0.525))
    # keine Hände und keine Beine
    rumpf &= hand[q].max(1) < 0.75
    jq, (jp, jn, jw) = netz.nur(q[rumpf], B, n, W)
    dick = 0.016 + 0.010 * np.clip((1.02 - jp[:, 1]) / 0.1, 0, 1) * (np.abs(jp[:, 0]) < 0.25)
    dick = dick - 0.006 * np.clip((lang(jp) - 0.40) / 0.1, 0, 1) * (np.abs(jp[:, 0]) > 0.3)
    jp = netz.glaetten(jp, jq, 6, 0.6) + jn * dick[:, None]
    jacke = dazu("pvp_jacke", jp, jq, jw, runden=2, tun=lambda p, n: p + n * falten(p, n, arm, taille)[:, None])

    # Handschuhe
    h = (hand[q].min(1) > 0.35) | ((lang(mitte) > 0.505) & (np.abs(mitte[:, 0]) > 0.3))
    gq, (gp, gn, gw) = netz.nur(q[h], B, n, W)
    auf = 0.0022 + 0.016 * np.clip((0.555 - lang(gp)) / 0.04, 0, 1)
    dazu("pvp_handschuh", gp + gn * auf[:, None], gq, gw, runden=2)

    # ---- Gasmaske mit Schlauch und Filter
    P, N, UV, T = [], [], [], []
    k = B[np.unique(q)]
    k = k[W[np.unique(q), idx["head"]] > 0.9]
    KO = np.array([0, k[:, 1].max() - 0.106, k[:, 2].max() - 0.118])
    for _, _, p, n1, uv, t in gltf.lies(glob.glob(os.path.join(ROOT, "cache/pvp_quellen/old_gas_mask/*.gltf"))[0]):
        P, N, UV, T = p * [-1, 1, -1] * 1.04, n1 * [-1, 1, -1], uv, t
    mw = np.zeros((len(P), len(K)))
    y = P[:, 1]
    s = np.clip((-0.20 - y) / 0.60, 0, 1)
    # Der Schlauch wird kürzer und biegt sich zum Filter an der linken Seite
    neu = P.copy()
    neu[:, 1] = np.where(y < -0.20, -0.20 - np.where(s < 1, s * 0.27, 0.27 + (-0.80 - y)), y)
    b = s * s * (3 - 2 * s)
    neu[:, 0] -= 0.115 * b
    neu[:, 2] += -0.055 * np.sin(np.pi * s) + 0.005 * b
    P = neu + KO
    mw[:, idx["head"]] = 1 - np.clip(s * 1.3, 0, 1)
    mw[:, idx["chest"]] = np.clip(s * 1.3, 0, 1) * (1 - 0.55 * b)
    mw[:, idx["spine"]] = np.clip(s * 1.3, 0, 1) * 0.55 * b
    C = np.zeros((len(P), 4), F)
    C[:, 0], C[:, 2] = 1, 0.45
    teile.append(skraw.Part("pvp_maske", P, N, T, UV, C, *vier(mw)))

    # ---- Ausrüstung
    voller = Leib(*[np.concatenate(x) for x in zip(jacke, hose)])
    L = Leib(*jacke)
    fest = lambda n: starr(vier(np.eye(len(K))[[idx[n]]]))
    f = weste(L)
    teile.append(teil("pvp_weste", f, (-0.25, 1.05, -0.26), (0.25, 1.50, 0.26), 0.0046, L.gewicht, L.d))
    f = guertel(voller)
    teile.append(teil("pvp_leder", f, (-0.26, 0.95, -0.25), (0.26, 1.06, 0.25), 0.0045, voller.gewicht, voller.d))

    def an(x, y, vorn, g, tief, stoff="pvp_tasche", d=0.0, **a):
        c, n = L.stelle(x, y, vorn) if y > 1.03 else voller.stelle(x, y, vorn)
        n = n * [1, 0.35, 1]
        R = rahmen(n, d)
        f, lo, hi = tasche(c + R[:, 2] * tief, R, g, **a)
        w = L.gewicht(np.array([c])) if y > 1.03 else voller.gewicht(np.array([c]))
        teile.append(teil(stoff, f, lo, hi, 0.0036, starr(w), voller.d))

    for i, x in enumerate((0.115, 0.030, -0.052)):
        an(x, 1.135, -1, (0.074, 0.135, 0.034), 0.030, d=(3, -1, 2)[i])
    an(0.088, 1.315, -1, (0.070, 0.085, 0.024), 0.031, klappe=0.45)
    an(0.165, 0.975, 1, (0.105, 0.125, 0.06), 0.006, klappe=0.3)
    an(-0.150, 0.985, 1, (0.12, 0.11, 0.055), 0.006, klappe=0.32)
    # Funkgerät mit Antenne auf der linken Brust
    c, n = L.stelle(-0.112, 1.335, -1)
    R = rahmen(n * [1, 0.3, 1], -6)
    c = c + R[:, 2] * 0.030
    funk = lambda p, c=c, R=R: np.minimum(
        smin(
            box(lok(p, c, R), V(0, -0.005, 0.015), V(0.027, 0.055, 0.014), 0.005),
            cyl(lok(p, c, R), V(0.013, 0.045, 0.014), V(0.013, 0.066, 0.014), 0.0065, 0.001),
            0.002,
        ),
        poly(lok(p, c, R), [V(-0.013, 0.045, 0.014), V(-0.013, 0.12, 0.015), V(-0.017, 0.21, 0.024)], 0.0032),
    ) - 0.0008 * (np.abs(((lok(p, c, R)[:, 1] * 160) % 1) - 0.5) < 0.25) * (lok(p, c, R)[:, 1] < 0.02)
    teile.append(teil("pvp_blech", funk, c - 0.12, c + [0.12, 0.26, 0.12], 0.0025, starr(L.gewicht(np.array([c])))))

    # Rucksack mit Deckenrolle
    c, n = L.stelle(0, 1.27, 1)
    c = c + [0, 0, 0.025]
    fal = lambda p: 0.004 * noise(p, 13, 3, seed=6)

    def sack(p):
        q = (p - c.astype(F)) @ rahmen(np.array([0, 0.06, 1.0]))
        bauch = 0.012 * np.clip(1 - (q[:, 1] / 0.18) ** 2, 0, 1)
        a = box(q, V(0, -0.01, 0.062), V(0.135, 0.165, 0.052), 0.035) - fal(p) - bauch
        kl = box(q, V(0, 0.115, 0.068), V(0.141, 0.062, 0.062), 0.034) - fal(p) * 0.8 - bauch
        a = np.minimum(a, kl)
        a = np.minimum(a, box(q, V(0, -0.075, 0.135), V(0.095, 0.070, 0.024), 0.016) - fal(p))
        for x in (-0.075, 0.075):
            g = np.maximum(np.abs(a - 0.0015) - 0.0014, np.abs(q[:, 0] - x) - 0.0125)
            a = np.minimum(a, np.maximum(g, -q[:, 2] + 0.03))
        return a

    def rolle(p):
        q = p - (c + [0, 0.215, 0.075]).astype(F)
        r = np.sqrt(q[:, 1] ** 2 + q[:, 2] ** 2)
        a = r - 0.062 - 0.004 * noise(p * V(0.6, 1, 1), 22, 2, seed=7)
        for x in (-0.09, 0.09):
            a = a + 0.011 * np.exp(-(((q[:, 0] - x) / 0.016) ** 2))
        # aufgerollt: Spirale an den Enden
        sp = np.abs(((r * 95 + np.arctan2(q[:, 1], q[:, 2]) / 6.283) % 1) - 0.5)
        e = np.abs(q[:, 0]) - 0.185 + 0.006 * (sp < 0.12)
        return smax(a, e, 0.012)

    wr = starr(L.gewicht(np.array([c + [0, 0, -0.02]])))
    teile.append(teil("pvp_sack", sack, c - [0.18, 0.22, 0.04], c + [0.18, 0.22, 0.20], 0.0045, wr, L.d))
    teile.append(teil("pvp_team", rolle, c + [-0.22, 0.13, -0.02], c + [0.22, 0.31, 0.17], 0.0045, wr, sack))

    # Binde am linken Oberarm, Knieschützer
    ar = lage("arm_l")

    def binde(p):
        l = (p - ar.astype(F)) @ np.array([-0.6, -0.8, 0], F)
        a = np.abs(L.d(p) - 0.005 - 0.0018 * noise(p, 40, 2, seed=5)) - 0.0022
        a = smax(a, np.abs(l - 0.135 - 0.006 * noise(p, 12, 2, seed=1)) - 0.047, 0.003)
        return np.maximum(a, p[:, 0] + 0.17)

    m = ar + 0.135 * np.array([-0.6, -0.8, 0])
    teile.append(teil("pvp_team", binde, m - 0.12, m + 0.12, 0.0032, L.gewicht, L.d))
    HL = Leib(*hose)
    for n, x in (("l", -1), ("r", 1)):
        kn = lage("shin_" + n) + [0, 0.01, 0]

        def knie(p, kn=kn):
            y, xx = p[:, 1] - kn[1], p[:, 0] - kn[0]
            d = HL.d(p)
            r = np.sqrt((xx / 0.064) ** 2 + (y / 0.088) ** 2) * 0.064 - 0.064
            s = smax(np.abs(d - 0.012 - 0.010 * np.clip(-r / 0.064, 0, 1)) - 0.005, r, 0.006)
            s = s + 0.002 * np.exp(-(((np.abs(y) - 0.03) / 0.003) ** 2))
            s = np.maximum(s, p[:, 2] - kn[2])
            g = smax(np.abs(d - 0.004) - 0.0025, np.abs(np.abs(y) - 0.045) - 0.011, 0.002)
            return np.minimum(s, np.maximum(g, np.abs(xx) - 0.13))

        wt = starr(vier(np.eye(len(K))[[idx["shin_" + n]]] * 0.6 + np.eye(len(K))[[idx["leg_" + n]]] * 0.4))
        teile.append(teil("pvp_leder", knie, kn - 0.15, kn + 0.15, 0.0040, wt, HL.d))
        fu = lage("foot_" + n)

        def gamasche(p, fu=fu, x=x):
            d, y = HL.d(p), p[:, 1]
            a = np.abs(d - 0.005 - 0.0016 * noise(p, 24, 2, seed=5)) - 0.0035
            a = smax(a, np.abs(y - 0.185 - 0.02 * (p[:, 2] < fu[2]) * 0) - 0.095, 0.004)
            for h in (0.115, 0.185, 0.255):
                g = smax(np.abs(d - 0.0095) - 0.0024, np.abs(y - h) - 0.010, 0.002)
                a = np.minimum(a, g)
            return np.maximum(a, -p[:, 0] * x + 0.01)

        m = fu * [1, 0, 1] + [0, 0.185, 0]
        teile.append(teil("pvp_leder", gamasche, m - [0.12, 0.13, 0.13], m + [0.12, 0.13, 0.13], 0.0040, HL.gewicht, HL.d))

    # Kopf
    haube, helm, band, lampe = kopfzeug(KO.astype(F))
    hg = np.array([0, KO[1] - 0.13, 0])

    def wh(P):
        t = np.clip((hg[1] - P[:, 1]) / 0.07, 0, 1)
        X = np.zeros((len(P), len(K)))
        X[:, idx["head"]], X[:, idx["neck"]], X[:, idx["chest"]] = 1 - t, t * (1 - t * 0.7), t * t * 0.7
        return vier(X)

    ko = KO
    teile.append(teil("pvp_haube", haube, ko - [0.19, 0.30, 0.19], ko + [0.19, 0.17, 0.22], 0.0050, wh))
    teile.append(teil("pvp_helm", helm, ko - [0.19, 0.12, 0.20], ko + [0.19, 0.18, 0.21], 0.0036, fest("head")))
    teile.append(teil("pvp_farbe", band, ko - [0.03, 0.06, 0.20], ko + [0.03, 0.18, 0.21], 0.0030, fest("head")))
    teile.append(teil("pvp_blech", lampe, ko + [0.09, 0.0, -0.13], ko + [0.17, 0.10, 0.02], 0.002, fest("head")))
    return teile, K


FARBE = dict(pvp_hose=(0.35, 0.36, 0.30), pvp_jacke=(0.45, 0.42, 0.34), pvp_team=(0.8, 0.45, 0.1),
             pvp_farbe=(0.9, 0.5, 0.1), pvp_weste=(0.3, 0.3, 0.27), pvp_helm=(0.35, 0.4, 0.35),
             pvp_maske=(0.25, 0.25, 0.25), pvp_haube=(0.4, 0.38, 0.33), pvp_sack=(0.4, 0.33, 0.24))  # fmt: skip

if __name__ == "__main__":
    from time import time

    uhr = time()
    teile, K = bau()
    print("gebaut in %.0f s" % (time() - uhr))
    for t in teile:
        print("  %-14s %7d" % (t.mat, len(t.tris)))
    if "--blick" in sys.argv:
        b = [(np.asarray(t.pos, float), t.tris, FARBE.get(t.mat, (0.25, 0.22, 0.2))) for t in teile]
        netz.blick(os.path.join(ROOT, "cache", "pvp_blick.png"), b, ("vorn", "seite", "hinten", "schraeg"), 1000)
        c = [0, 1.45, 0]
        netz.blick(os.path.join(ROOT, "cache", "pvp_blick2.png"), b, ("vorn", "seite", "schraeg"), 1000, c, 0.85)
    skraw.write(os.path.join(OUT, "pvp_soldat.skraw"), teile, liste(K))
