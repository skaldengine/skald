"""Was vom alten Netz bleibt: Beine, Kopf, Fahne, Bauchplatten und Kamm"""

import numpy as np

from skraw import Part
from .gestalt import ort, spine
from .masse import ANGEL, BEIN, F, FAHNE, KOPF, gl, rau, ss


def alte_ellipsen(P, T, MA, mats):
    """Alte Oberfläche: Ellipse je Höhe aus dem Innenkörper"""
    k = np.unique(T[MA == mats.index("d_kern")])
    q = P[k]
    q = q[np.abs(q[:, 0]) < 0.62]
    z_ = np.linspace(0, 40.5, 82)
    A = np.array([np.abs(q[np.abs(q[:, 2] - z) < 0.5, 0]).max() for z in z_])
    E = np.array([np.abs(q[np.abs(q[:, 2] - z) < 0.5, 1]).max() for z in z_])
    return z_, A, E


def beine(m, P, J, G, mats, B, bein, teil, nt, zt, mt):
    """Zählt lose Teile zu Leib, Beinen, Kopf und Fahne und setzt die vergrößerten Beine an den neuen Leib"""
    fuss = {}
    NB = B.copy()
    N = m["N"].astype(F).copy()
    Q = P.copy()
    wo = np.full(nt, 0)
    for n, (l, bi) in enumerate(bein.items()):
        gew = np.where(np.isin(J, bi), G, 0).sum(1)
        wo[np.bincount(teil, gew, nt) / np.bincount(teil, minlength=nt) > 0.25] = n + 1
        alt = B[bi[0]]
        x = np.sign(alt[0])
        z = alt[2]
        phi = x * (1.95 if l[0] == "f" else 1.9)
        p, *_ = ort(np.array([z]), np.array([phi]), np.array([-0.42]))
        fuss[n + 1] = (alt, p[0])
        for i in bi:
            NB[i] = p[0] + (B[i] - alt) * BEIN
    kopf = (
        np.isin(mt, [mats.index(a) for a in ("d_kopf", "d_geweih", "d_auge", "d_zahn", "d_zunge")])
        | ((mt == mats.index("d_haar")) & (wo == 0) & (zt < 5))
        | ((mt == mats.index("d_kamm")) & (zt < -0.2))
    )
    wo[kopf] = 9
    wo[(mt == mats.index("d_haar")) & (wo == 0) & (zt > 30)] = 8
    # Lose Haare am Leib (keine Beine, nicht Kopf) fallen unter "Leib"
    w = wo[teil]
    for n, (alt, neu) in fuss.items():
        i = w == n
        Q[i] = neu + (P[i] - alt) * BEIN
    return NB, N, Q, w


def kopf_fahne(P, T, MA, mats, B, name, NB, Q, w):
    """Kopf und Schwanzfahne größer. Zunge kürzer, sie bleibt im geschlossenen Maul"""
    # Zunge kürzer, sie bleibt im geschlossenen Maul
    i = np.unique(T[MA == mats.index("d_zunge")])
    an = np.array([0, P[i][P[i, 2] > P[i, 2].max() - 0.2, 1].mean(), P[i, 2].max()])
    P[i] = an + (P[i] - an) * [0.85, 0.66, 0.62]
    kv = lambda p: ANGEL + (p - ANGEL) * KOPF
    Q[w == 9] = kv(P[w == 9])
    FP = np.array([0, 0, B[name.index("plume_0"), 2]])
    Q[w == 8] = FP + (P[w == 8] - FP) * FAHNE
    for i, n in enumerate(name):
        if n in ("head", "jaw") or n.startswith(("whisker", "mane")):
            NB[i] = kv(B[i])
        if n.startswith("plume"):
            NB[i] = FP + (B[i] - FP) * FAHNE


def behalten(m, T, MA, J, G, mats, N, Q, w):
    """Kopf, Beine und Haare bleiben, dazu Schmutz aus Rauschen und Verdeckung"""
    teile = []
    col = m["col"].astype(F) / 255

    def nimm(mat, maske, wechsel=None):
        t = T[maske]
        i, inv = np.unique(t, return_inverse=True)
        c = col[i].copy()
        if wechsel is not None:
            c[:, 3] = wechsel(Q[i], i)
        teile.append(Part(mat, Q[i], N[i], inv.reshape(-1, 3), uv=m["uv"][i], col=c, joints=J[i], weights=G[i]))

    # Schmutz an Kopf und Beinen: aus Rauschen und Verdeckung
    dreck = lambda q, i: np.clip(
        0.62 * ss(-0.05, 0.45, rau(q, 0.9, 4, 11)) + 1.3 * (1 - col[i, 0]) * 0.8 - 0.05, 0, 0.85
    )
    for n in mats:
        k = MA == mats.index(n)
        wt = w[T[:, 0]]
        if n in ("d_kopf", "d_geweih", "d_auge", "d_zahn", "d_zunge"):
            nimm(n, k, dreck if n in ("d_kopf", "d_geweih") else None)
        elif n in ("d_kralle", "d_fuss_offen", "d_fuss_griff"):
            nimm(n, k, dreck)
        elif n == "d_haar":
            nimm(n, k & (wt > 0))
        elif n in ("d_schuppe", "d_kern", "d_kamm"):
            nimm(n, k & (wt > 0), dreck if n != "d_kamm" else None)
    return teile, col


def bauch_kamm(m, P, T, MA, mats, z_, A, E, w, teile, col):
    """Bauchplatten und Kamm auf den neuen Leib legen"""
    for n, dick in (("d_bauch", 1.6), ("d_kamm", 1.45)):
        k = (MA == mats.index(n)) & (w[T[:, 0]] == 0)
        i, inv = np.unique(T[k], return_inverse=True)
        p = P[i]
        z = np.clip(p[:, 2], -0.9, 41)
        a, b = np.interp(z, z_, A), np.interp(z, z_, E)
        if n == "d_bauch":
            phi = np.arctan2(p[:, 0], p[:, 1])
            r = np.hypot(p[:, 0], p[:, 1])
            r0 = 1 / np.sqrt((np.sin(phi) / a) ** 2 + (np.cos(phi) / b) ** 2)
            q, nn, tz, tp, _ = ort(z, phi, (r - r0) * dick - 0.05)
            er = np.stack([np.sin(phi), np.cos(phi), 0 * phi], 1)
            ep = np.stack([np.cos(phi), -np.sin(phi), 0 * phi], 1)
            o = m["N"][i]
            no = nn * (o * er).sum(1)[:, None] + tp * (o * ep).sum(1)[:, None] + tz * o[:, 2:]
            mask = np.clip(
                ss(-0.1, 0.8, rau(q, 0.7, 4, 3)) * 0.55 + 0.45 * gl(np.abs(phi), 2.0, 0.25) + 0.5 * (1 - col[i, 0]),
                0,
                0.8,
            )
        else:
            q, nn, *_ = ort(z, np.zeros(len(z)), np.zeros(len(z)) - 0.04)
            q = q + np.stack([p[:, 0] * 1.7, (p[:, 1] - b) * dick, 0 * z], 1)
            no = m["N"][i]
            mask = np.zeros(len(z))
        c = col[i].copy()
        c[:, 3] = mask
        jj, gg = spine(z)
        teile.append(Part(n, q, no, inv.reshape(-1, 3), uv=m["uv"][i], col=c, joints=jj, weights=gg))
