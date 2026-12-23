"""Der Wolf: Haut, Kopf, Augen, Zähne, Krallen, Fell.
LAUT=1 python art/labor/vierbeiner/wolf.py [haare]      schreibt games/labor/models/vierbeiner_wolf.skraw"""

import os
import sys

import grund as G
import numpy as np
import sdf as S
import wolf_form as W
from fell import haare
from grund import F, Part, V, noise
from stoffe import BLOSS, MAUL

st = S.st
HAUT, FELL = "vierbeiner_wolf_haut", "vierbeiner_wolf_fell"
SK = W.skelett()


def kopfort(p):
    q = W.im_kopf(p)
    q[:, 0] = np.abs(q[:, 0])
    return q


def fellart(p, n, kopf):
    """Zeichnung: 0 Creme, 0.2 Ocker, 0.4 grau gebändert, 0.6 dunkel, 0.8 schwarz"""
    x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
    r = noise(p, 7, 3, 0.55, 3)
    # Sattel dunkel, Flanken grau, Bauch und Beine hell
    a = 0.42 + 0.27 * st(0.64, 0.77, y + 0.04 * r) - 0.27 * st(0.60, 0.47, y + 0.03 * r)
    a = np.where(y < 0.47, 0.17 - 0.06 * st(0.40, 0.15, y), a)
    # Vorderseite der Vorderbeine trägt einen dunkleren Strich
    a += 0.12 * st(0.05, 0.0, np.abs(x - 0.10)) * st(-0.33, -0.36, z) * st(0.52, 0.42, y) * st(0.14, 0.2, y)
    # Brust und Kehle hell, darüber dunkle Mähne
    kehle = st(-0.30, -0.48, z) * st(0.05, 0.75, -n[:, 1] - 0.6 * n[:, 2])
    a = a * (1 - 0.75 * kehle) + 0.05 * kehle
    a += 0.10 * st(0.10, 0.02, x) * st(-0.60, -0.40, z) * st(-0.05, -0.30, z) * st(0.70, 0.78, y)
    # Schwanz oben dunkel, Spitze schwarz
    s = st(0.52, 0.60, z)
    a = a * (1 - s) + s * (0.38 + 0.16 * st(-0.2, 0.7, n[:, 2]) + 0.30 * st(0.44, 0.36, y))
    if kopf:
        q = kopfort(p)
        b = 0.42 + 0.10 * st(0.02, 0.06, q[:, 1])
        b = b - 0.40 * st(0.004, -0.022, q[:, 1]) * st(-0.02, 0.04, q[:, 2])  # Wangen und Lefzen weiß
        b = b - 0.12 * st(0.10, 0.16, q[:, 2])  # Fang ocker
        b = b + 0.22 * st(0.014, 0.004, q[:, 0]) * st(0.09, 0.15, q[:, 2]) * st(-0.01, 0.005, q[:, 1])
        fleck = S.ln((q - V(0.022, 0.040, 0.100)) / V(1, 1, 1.4))
        b = b - 0.20 * st(0.018, 0.006, fleck)  # heller Fleck über dem Auge
        ohr = st(0.052, 0.066, q[:, 1]) * st(0.02, 0.03, q[:, 0])
        b = b * (1 - ohr) + ohr * (0.30 + 0.22 * st(0.08, 0.11, q[:, 1]))
        w = st(-0.05, -0.01, q[:, 2])
        a = a * (1 - w) + b * w
    return (a + 0.035 * r).clip(0.01, 0.79).astype(F)


def felllaenge(p, n, kopf):
    y, z = p[:, 1], p[:, 2]
    l = 0.052 + 0.012 * st(0.70, 0.79, y) + 0.004 * st(0.55, 0.45, y)
    l = l + 0.036 * st(-0.22, -0.40, z) * st(0.50, 0.62, y)  # Halskrause
    bein = st(0.50, 0.40, y)
    l = l * (1 - bein) + bein * (0.016 + 0.022 * st(0.05, 0.4, n[:, 2]) * st(0.18, 0.34, y))
    l = np.where(y < 0.075, 0.008, l)
    s = st(0.53, 0.60, z) * st(0.30, 0.34, y)
    l = l * (1 - s) + s * 0.068
    if kopf:
        q = kopfort(p)
        b = 0.024 - 0.0175 * st(0.045, 0.125, q[:, 2])
        b = b + 0.046 * st(0.026, 0.055, q[:, 0]) * st(0.08, 0.01, q[:, 2]) * st(0.03, -0.01, q[:, 1])  # Backenbart
        b = b + 0.012 * st(-0.03, -0.05, q[:, 1]) * st(0.10, 0.02, q[:, 2])
        ohr = st(0.050, 0.064, q[:, 1]) * st(0.02, 0.03, q[:, 0])
        b = b * (1 - ohr) + ohr * 0.0085
        w = st(-0.06, 0.0, q[:, 2])
        l = l * (1 - w) + b * w
    return l.astype(F)


def netz(f, lo, hi, h, stoff, nur=None, nicht=(), weite=0.022):
    p, n, t = S.mesh(f, lo, hi, h)
    j, w, strich = SK.haut(p, weite, nur, nicht)
    col = np.tile(np.array([1, 0, 0.5, 0], F), (len(p), 1))
    # Haut unter dem Fell liegt im Dunkeln, wird aber nicht schwarz: durch die Haare fällt Licht
    col[:, 2] = 0.5 + 0.35 * noise(p, 60, 2, 0.6, 5)
    return Part(stoff, p, n, t, None, col, j, w), strich


def kegel(a, b, r, stoff, knochen, n=10, art=0.5, krumm=(0, 0, 0)):
    """Zahn oder Kralle"""
    a, b, krumm = V(*a), V(*b), V(*krumm)
    ach = S.look(b - a)
    P, N, T = [], [], []
    ringe = 5
    for i in range(ringe):
        t = i / ringe
        c = a + (b - a) * t + krumm * t * (1 - t) * 4
        for k in range(n):
            w = 2 * np.pi * k / n
            d = ach[:, 0] * np.cos(w) + ach[:, 2] * np.sin(w)
            P.append(c + d * r * (1 - t) ** 0.7)
            N.append(d)
    P.append(b), N.append((b - a) / np.linalg.norm(b - a))
    for i in range(ringe - 1):
        for k in range(n):
            q = [i * n + k, i * n + (k + 1) % n, (i + 1) * n + (k + 1) % n, (i + 1) * n + k]
            T += [[q[0], q[2], q[1]], [q[0], q[3], q[2]]]
    T += [[(ringe - 1) * n + k, len(P) - 1, (ringe - 1) * n + (k + 1) % n] for k in range(n)]
    P = np.array(P, F)
    T = np.array(T)
    # Umlaufsinn nach außen
    m = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    aus = (m * np.array(N, F)[T].mean(1)).sum(1) < 0
    T[aus] = T[aus][:, ::-1]
    j = np.zeros((len(P), 4), np.uint8)
    j[:, 0] = SK.name.index(knochen)
    return Part(stoff, P, np.array(N, F), T, np.tile(np.array([0.6, art], F), (len(P), 1)), None, j)


def augapfel(*a):
    return augapfel_an(SK, *a)


def augapfel_an(SK, ort, r, vor, stoff, knochen):
    n, m = 40, 24
    th, al = np.meshgrid(np.linspace(0, np.pi, m), np.linspace(0, 2 * np.pi, n + 1), indexing="ij")
    R = S.look(V(*vor))
    d = np.stack([np.sin(th) * np.cos(al), np.cos(th), np.sin(th) * np.sin(al)], -1).reshape(-1, 3).astype(F) @ R.T
    # Hornhaut wölbt sich vor
    beule = 1 + 0.10 * np.exp(-((th.reshape(-1) / 0.55) ** 2))
    P = V(*ort) + d * r * beule[:, None].astype(F)
    i = np.arange((m - 1) * (n + 1)).reshape(m - 1, n + 1)[:, :-1].reshape(-1)
    T = np.concatenate([np.stack([i, i + 1, i + n + 2], 1), np.stack([i, i + n + 2, i + n + 1], 1)])
    k = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    aus = (k * d[T].mean(1)).sum(1) < 0
    T[aus] = T[aus][:, ::-1]
    uv = np.stack([al / (2 * np.pi), th / np.pi], -1).reshape(-1, 2)
    j = np.zeros((len(P), 4), np.uint8)
    j[:, 0] = SK.name.index(knochen)
    return Part(stoff, P, d, T, uv, None, j)


def bau(zahl):
    leib, ls = netz(W.koerper, (-0.2, -0.01, -0.80), (0.2, 0.95, 0.75), 0.0062, HAUT, nicht=("jaw", "ear_l", "ear_r"))
    c = V(*W.am_kopf((0, 0, 0.09)))
    kopf, ks = netz(W.kopf, c - 0.22, c + 0.22, 0.0024, HAUT, ("head", "ear_l", "ear_r", "neck_2"), weite=0.012)
    kiefer, us = netz(W.kiefer, c - 0.22, c + 0.22, 0.0024, HAUT, ("jaw", "head"), weite=0.010)
    nase, _ = netz(W.nase, c - 0.22, c + 0.22, 0.0016, "vierbeiner_nase", ("head",))
    zunge, _ = netz(W.zunge, c - 0.22, c + 0.22, 0.0024, "vierbeiner_maul", ("jaw",))
    for t, kk in ((leib, False), (kopf, True), (kiefer, True)):
        a = fellart(t.pos, t.nrm, kk)
        t.uv[:] = np.stack([0.30 + 0.20 * noise(t.pos, 90, 2, 0.6, 8), a], 1)
    # Nackte Stellen: Lider, Lefzen, Ballen, Maul innen, Ohrmuschel
    q = kopfort(kopf.pos)
    aug = S.ln((q - W.AUGE) / V(1.45, 1.05, 1.1))
    nackt = st(0.0185, 0.0160, aug) * (q[:, 2] > 0.09)
    lippe = st(-0.0305, -0.0345, q[:, 1]) * st(0.075, 0.10, q[:, 2])
    gaumen = (kopf.nrm @ W.HOCH < -0.8) & (q[:, 2] > 0.07) & (q[:, 1] < -0.030) & (q[:, 0] < 0.022)
    schal = (q[:, 1] > 0.058) & (q[:, 0] > 0.02) & (kopf.nrm @ W.VOR > 0.15)
    kahl = np.maximum(nackt, lippe)
    kopf.uv[:, 1] = np.where(gaumen, MAUL, np.where(kahl > 0.5, BLOSS, np.where(schal, 0.02, kopf.uv[:, 1])))
    kopf.col[:, 0] *= np.where(schal, 0.55, 1)
    q2 = kopfort(kiefer.pos)
    innen = (kiefer.nrm @ W.HOCH > 0.6) & (q2[:, 1] > -0.048)
    rand = q2[:, 1] > -0.0425
    kiefer.uv[:, 1] = np.where(innen & (q2[:, 0] < 0.013), MAUL, np.where(innen | rand, BLOSS, 0.02))
    sohle = (leib.pos[:, 1] < 0.012) | ((leib.pos[:, 1] < 0.02) & (leib.nrm[:, 1] < -0.5))
    leib.uv[:, 1] = np.where(sohle, BLOSS, leib.uv[:, 1])
    zunge.uv[:] = (0.5, 0.97)
    teile = [leib, kopf, kiefer, nase, zunge]
    ok = lambda *o: W.am_kopf(o)
    for v in (-1, 1):
        vor = W.KR @ (V(v * 0.62, 0.10, 0.78))
        teile.append(
            augapfel(ok(v * W.AUGE[0], W.AUGE[1], W.AUGE[2]), W.AUGE_R * W.GROSS, vor, "vierbeiner_auge_wolf", "head")
        )
        z = lambda a, b, r, k, m=(0, 0, 0): teile.append(
            kegel(ok(a[0] * v, *a[1:]), ok(b[0] * v, *b[1:]), r * W.GROSS, "vierbeiner_zahn", k, krumm=m)
        )
        z((0.0155, -0.033, 0.212), (0.0158, -0.057, 0.216), 0.0042, "head")  # Fangzähne
        z((0.0135, -0.041, 0.206), (0.0142, -0.0205, 0.219), 0.0038, "jaw")
        for i in range(3):
            z(
                (0.0035 + 0.0042 * i, -0.036, 0.2285 - 0.002 * i),
                (0.0035 + 0.0044 * i, -0.0435, 0.2305 - 0.002 * i),
                0.0021,
                "head",
            )
            z(
                (0.003 + 0.0036 * i, -0.040, 0.2205 - 0.002 * i),
                (0.003 + 0.0038 * i, -0.0330, 0.2225 - 0.002 * i),
                0.0018,
                "jaw",
            )
        for i in range(5):
            t = 0.185 - 0.0185 * i
            z(
                (0.0175 + 0.0022 * i, -0.034, t),
                (0.0175 + 0.0022 * i, -0.046 - 0.0022 * (i in (3, 4)), t - 0.002),
                0.0048,
                "head",
            )
            z((0.0150 + 0.0022 * i, -0.042, t - 0.008), (0.0150 + 0.0022 * i, -0.0315, t - 0.009), 0.0044, "jaw")
        for bein, x, z0 in (("paw", 0.098, -0.350), ("hind", 0.088, 0.485)):
            for dx, l in ((-0.0245, 0.052), (-0.009, 0.068), (0.009, 0.068), (0.0245, 0.052)):
                a = (v * (x + dx * 1.05), 0.017, z0 - l - 0.008)
                b = (v * (x + dx * 1.08), 0.004, z0 - l - 0.027)
                teile.append(
                    kegel(a, b, 0.0045, "vierbeiner_kralle", bein + ("_l" if v < 0 else "_r"), 8, BLOSS, (0, 0.003, 0))
                )
    if zahl:
        teile += fell(leib, ls, kopf, ks, kiefer, us, np.maximum(kahl, gaumen), innen | rand, sohle, zahl)
    return teile


def fell(leib, ls, kopf, ks, kiefer, us, kahl, unten, sohle, zahl):
    out = []
    # Leib: dichter, wo das Haar kurz ist
    l = felllaenge(leib.pos, leib.nrm, False)
    q = kopfort(leib.pos)
    im_kopf = (S.ln((q - V(0, 0, 0.02)) / V(0.058, 0.056, 0.055)) < 1).astype(F)
    d = (0.045 / l).clip(0.85, 2.4) * (1 - im_kopf) * (1 - sohle)
    heb = 0.42 + 0.12 * st(0.05, 0.075, l) + 0.10 * st(0.55, 0.62, leib.pos[:, 2])
    heb = np.where(leib.pos[:, 1] < 0.45, 0.30, heb)
    out.append(haare(leib, ls, l, d, int(zahl * 0.66), leib.uv[:, 1], FELL, 0.0015, heb, seed=2))
    # Kopf: kurz und fein, Strich vom Fang nach hinten, um Auge und Ohr herum
    l = felllaenge(kopf.pos, kopf.nrm, True)
    q = kopfort(kopf.pos)
    ohr = st(0.050, 0.062, q[:, 1]) * st(0.02, 0.03, q[:, 0])
    s = (
        ks
        + 0.7
        * np.sign(kopf.pos[:, :1])
        * V(1, 0, 0)
        * (st(0.0, 0.05, q[:, 0]) * st(0.11, 0.04, q[:, 2]) * (1 - ohr))[:, None]
    )
    s = s - V(0, 1, 0) * (0.5 * st(0.01, -0.03, q[:, 1]) * (1 - ohr))[:, None]
    d = (0.018 / l).clip(0.7, 2.4) * (1 - kahl)
    heb = 0.24 + 0.26 * st(0.018, 0.045, l)
    out.append(
        haare(kopf, s, l, d, int(zahl * 0.28), kopf.uv[:, 1], FELL, 0.00080, heb, seed=3, schwung=0.18, buendel=0.35)
    )
    l = np.full(len(kiefer.pos), 0.010, F) + 0.014 * st(0.10, 0.03, kopfort(kiefer.pos)[:, 2])
    d = (1.0 - unten).astype(F)
    s = us - V(0, 0.4, 0)
    out.append(
        haare(
            kiefer, s, l, d, int(zahl * 0.06), kiefer.uv[:, 1], FELL, 0.00085, 0.26, seed=4, schwung=0.18, buendel=0.35
        )
    )
    return out


if __name__ == "__main__":
    zahl = int(sys.argv[1]) if len(sys.argv) > 1 else 115000
    teile = bau(zahl)
    G.write(os.path.join(G.ZIEL, "models", "vierbeiner_wolf.skraw"), teile, SK.knochen())
    if len(sys.argv) > 2:
        TON = {HAUT: (0.45, 0.42, 0.4), FELL: (0.75, 0.7, 0.62), "vierbeiner_zahn": (1, 1, 0.9)}
        ton = lambda t: TON.get(t.mat, (0.12, 0.1, 0.1))
        G.schau(sys.argv[2] + "/f_schraeg.png", teile, "schräg", 1100, (0, 0.5, -0.15), 1.7, ton)
        G.schau(sys.argv[2] + "/f_kopf.png", teile, "schräg", 900, W.am_kopf((0, 0, 0.1)), 0.5, ton)
