"""Macht aus dem schlanken weißen Drachen ein schweres, altes Tier: neuer Leib mit Schultern, Rippen, Bauch und Keulen,
eigene Schuppenreihen, Lücken mit Narben, größerer Kopf und größere Beine, dunkler Rücken, Schmutz. Arbeitet auf dem
geholten Rohnetz (art/drache.py legt es ab).
LAUT=1 python art/drache_schwer.py [netz] [texturen]      liest cache/roh/drache_roh.skraw, schreibt
cache/art/models/drache.skraw"""

import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import leise
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from skraw import Part, write
from skraw_lesen import lies
import sdf as S

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ROH = os.path.join(W, "cache", "roh")
ART = os.path.join(W, "cache", "art")
F = np.float64
PI = np.pi
KOPF, BEIN, FAHNE = 1.5, 1.8, 1.7
ANGEL = np.array([0, 0, 0.35])
GLIED = 40.7333 / 47


def ss(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def gl(x, m, s):
    return np.exp(-(((x - m) / s) ** 2))


def rau(p, f, o=3, seed=0):
    return S.noise(np.asarray(p, np.float32), f, o, 0.5, seed)


def wink(a):
    return (a + PI) % (2 * PI) - PI


# ---------------- Der neue Leib: Halbbreite, Höhe nach oben und unten entlang der Wirbelsäule, darauf Muskeln. phi = 0
# oben, ±pi am Bauch
ZS = np.array([-1, 0, 2, 4, 6.2, 8.5, 12, 16, 19.5, 22.6, 25.5, 29, 33, 37, 40, 42])
BR = np.array([0.66, 0.66, 0.66, 0.76, 1.06, 1.12, 1.10, 1.04, 0.90, 1.02, 0.88, 0.74, 0.56, 0.37, 0.20, 0.12])
OB = np.array([0.72, 0.72, 0.74, 0.86, 1.12, 1.14, 1.06, 1.00, 0.90, 1.02, 0.90, 0.76, 0.58, 0.38, 0.21, 0.12])
UN = np.array([0.70, 0.70, 0.78, 0.98, 1.34, 1.50, 1.42, 1.24, 0.96, 1.02, 0.88, 0.72, 0.54, 0.35, 0.20, 0.12])


def leib(z, phi):
    from scipy.interpolate import PchipInterpolator as I

    w, o, u = I(ZS, BR)(z), I(ZS, OB)(z), I(ZS, UN)(z)
    s, c = np.sin(phi), np.cos(phi)
    k = np.where(c > 0, o, u)
    n = 2.25
    r = (np.abs(s / w) ** n + np.abs(c / k) ** n) ** (-1 / n)
    a = np.abs(phi)
    # Schulterblatt, Oberarm, Brustmuskel, Keule, Rippen, Rückgrat mit Furche daneben
    r = r * (
        1
        + 0.24 * gl(z, 6.4, 1.5) * gl(a, 1.15, 0.42)
        - 0.07 * gl(z, 8.6, 0.5) * gl(a, 1.25, 0.5)
        + 0.12 * gl(z, 5.6, 1.6) * gl(a, 2.2, 0.4)
        + 0.26 * gl(z, 22.4, 1.6) * gl(a, 1.25, 0.48)
        - 0.07 * gl(z, 24.9, 0.7) * gl(a, 1.3, 0.5)
        - 0.06 * gl(z, 20.2, 1.0) * gl(a, 1.7, 0.5)
    )
    rip = np.sin((z + 0.55 * a) * 2 * PI / 0.92)
    r = r * (1 + 0.020 * rip * ss(7.4, 9, z) * ss(19, 16, z) * gl(a, 1.55, 0.55))
    r = r * (1 + 0.055 * gl(a, 0, 0.16) - 0.045 * gl(a, 0.42, 0.20) * ss(0, 5, z))
    p = np.stack([z * 1.0, s * 2 + 9, c * 2], -1)
    return r * (
        1
        + 0.045 * rau(p.reshape(-1, 3), 0.55, 3, 2).reshape(np.shape(r))
        + 0.02 * rau(p.reshape(-1, 3), 1.7, 2, 5).reshape(np.shape(r))
    )


def ort(z, phi, h=0.0):
    r = leib(z, phi)
    e = 0.02
    r1, r0 = leib(z, phi + e), leib(z, phi - e)
    z1, z0 = leib(z + 0.05, phi), leib(z - 0.05, phi)
    s, c = np.sin(phi), np.cos(phi)
    er = np.stack([s, c, 0 * s], -1)
    ep = np.stack([c, -s, 0 * s], -1)
    ez = np.array([0, 0, 1.0])
    tp = er * ((r1 - r0) / (2 * e))[..., None] + ep * r[..., None]
    tz = er * ((z1 - z0) / 0.1)[..., None] + ez
    tp /= np.linalg.norm(tp, axis=-1)[..., None]
    tz /= np.linalg.norm(tz, axis=-1)[..., None]
    n = np.cross(tz, tp)
    n /= np.linalg.norm(n, axis=-1)[..., None]
    n *= np.sign((n * er).sum(-1))[..., None]
    return er * r[..., None] + ez * np.asarray(z)[..., None] + n * np.asarray(h)[..., None], n, tz, tp, r


def spine(z):
    q = np.clip(z / GLIED, 0, 46.999)
    i = np.floor(q).astype(int)
    f = q - i
    J = np.zeros((len(z), 4), np.uint8)
    G = np.zeros((len(z), 4))
    J[:, 0] = i
    J[:, 1] = i + 1
    f = ss(0, 1, f)
    G[:, 0] = 1 - f
    G[:, 1] = f
    return J, G


# ---- Narben: (z, phi, Länge, Breite, Drehung)
def narben():
    r = np.random.default_rng(7)
    L = [
        (7.6, 0.95, 2.6, 0.34, 0.5),
        (7.9, 1.25, 2.4, 0.26, 0.55),
        (8.3, 1.55, 2.0, 0.22, 0.6),
        (15.5, -1.2, 3.4, 0.5, -0.35),
        (3.1, -0.9, 1.5, 0.22, 0.9),
        (27.5, 1.0, 2.2, 0.40, 0.2),
        (12.2, 0.6, 1.4, 0.3, -0.8),
    ]
    for _ in range(26):
        L.append(
            (r.uniform(1.5, 36), r.uniform(-1.8, 1.8), r.uniform(0.3, 1.3), r.uniform(0.10, 0.30), r.uniform(-1.2, 1.2))
        )
    return L


NARBEN = narben()


def narbe(z, phi, R):
    m = np.zeros_like(z)
    for a, b, l, w, d in NARBEN:
        n = np.abs(z - a) < 3
        if not n.any():
            continue
        x, y = z[n] - a, wink(phi[n] - b) * R[n]
        u = x * np.cos(d) + y * np.sin(d)
        v = -x * np.sin(d) + y * np.cos(d) + 0.10 * np.sin(u * 3 + a)
        k = 1 - np.sqrt((u / (l / 2)) ** 2 + (v / (w / 2 + 0.05)) ** 2)
        m[n] = np.maximum(m[n], np.clip(k * 2.2, 0, 1))
    return m


def netz():
    m = lies(os.path.join(ROH, "drache_roh.skraw"))
    H = m["h"]
    P = m["P"].astype(F)
    T = m["T"]
    MA = m["M"]
    J = m["J"]
    G = m["W"].astype(F) / 255
    mats = H["materials"]
    bones = H["bones"]
    B = np.zeros((len(bones), 3))
    for i, b in enumerate(bones):
        B[i] = np.array(b["pos"]) + (B[b["parent"]] if b["parent"] >= 0 else 0)
    name = [b["name"] for b in bones]
    bein = {l: [name.index(f"leg_{l}_{k}") for k in range(3)] for l in ("fl", "fr", "hl", "hr")}
    V = len(P)
    g = coo_matrix((np.ones(len(T) * 2), (np.r_[T[:, 0], T[:, 1]], np.r_[T[:, 1], T[:, 2]])), (V, V))
    _, teil = connected_components(g, False)
    nt = teil.max() + 1
    zt = np.bincount(teil, P[:, 2], nt) / np.bincount(teil, minlength=nt)
    mt = np.zeros(nt, int)
    mt[teil[T[:, 0]]] = MA
    # Alte Oberfläche: Ellipse je Höhe aus dem Innenkörper
    k = np.unique(T[MA == mats.index("d_kern")])
    q = P[k]
    q = q[np.abs(q[:, 0]) < 0.62]
    z_ = np.linspace(0, 40.5, 82)
    A = np.array([np.abs(q[np.abs(q[:, 2] - z) < 0.5, 0]).max() for z in z_])
    E = np.array([np.abs(q[np.abs(q[:, 2] - z) < 0.5, 1]).max() for z in z_])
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
    # ---- Bauchplatten und Kamm auf den neuen Leib legen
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
    # ---- Vorbild einer Schuppe: aus der Mitte der Flanke, in Länge, Breite, Höhe zerlegt
    k = MA == 0
    ids = np.unique(T[k & (w[T[:, 0]] == 0)])
    tt = np.unique(teil[ids])
    cen = np.stack([np.bincount(teil, P[:, x], nt)[tt] / np.bincount(teil, minlength=nt)[tt] for x in range(3)], 1)
    s = np.argmin(np.abs(cen[:, 2] - 10) + np.abs(cen[:, 1] - 0.05) * 4 + (cen[:, 0] < 0) * 9)
    i = np.where(teil == tt[s])[0]
    p, o = P[i], m["N"][i]
    phi = np.arctan2(p[:, 0], p[:, 1])
    r0 = 1 / np.sqrt((np.sin(phi) / A[20]) ** 2 + (np.cos(phi) / E[20]) ** 2)
    pm = (phi.min() + phi.max()) / 2
    er = np.stack([np.sin(phi), np.cos(phi), 0 * phi], 1)
    ep = np.stack([np.cos(phi), -np.sin(phi), 0 * phi], 1)
    la = p[:, 2] - p[:, 2].min()
    lb = (phi - pm) * r0
    lh = np.hypot(p[:, 0], p[:, 1]) - r0
    breit = np.ptp(lb)
    la, lb, lh = la / breit, lb / breit, (lh - lh.min()) / breit
    ln = np.stack([o[:, 2], (o * ep).sum(1), (o * er).sum(1)], 1)
    uv = m["uv"][i]
    uv0 = uv - np.floor(uv * 4) * 0.25
    uv0 = np.where(uv0 > 0.25, 0.25, uv0)
    uv0[:, 0] = uv[:, 0] - np.floor(uv[:, 0].mean() * 4) * 0.25
    uv0[:, 1] = uv[:, 1] - np.floor(uv[:, 1].mean() * 4) * 0.25
    st = T[(MA == 0) & (teil[T[:, 0]] == tt[s])]
    mp = {v: n for n, v in enumerate(i)}
    st = np.array([[mp[v] for v in t] for t in st])
    vc = col[i]
    print("Schuppe", len(i), "Ecken, Länge/Breite", la.max(), "Höhe", lh.max())
    # ---- Reihen
    r = np.random.default_rng(3)
    RZ, RP, RG, reihe = [], [], [], 0
    z = -0.35
    hz = np.linspace(-1, 42, 400)
    hp = np.linspace(-2.08, 2.08, 60)
    gur = np.array([leib(np.full(60, a), hp).mean() for a in hz]) * 4.16
    NR = 27
    while z < 40.4:
        g = np.interp(z, hz, gur) / NR
        n = np.arange(NR + reihe % 2) - (NR - 1 + reihe % 2) / 2
        ph = n * 4.16 / NR
        RZ.append(np.full(len(n), z) + r.normal(0, 0.06 * g, len(n)))
        RP.append(ph + r.normal(0, 0.035 * 4.16 / NR, len(n)))
        RG.append(np.full(len(n), g))
        z += g * 0.86
        reihe += 1
    RZ, RP, RG = map(np.concatenate, (RZ, RP, RG))
    RR = leib(RZ, RP)
    ma = narbe(RZ + RG * 0.6, RP, RR)
    weg = ma + r.uniform(-0.25, 0.25, len(RZ)) > 0.42
    weg |= r.random(len(RZ)) < 0.006
    print("Reihen", reihe, "Schuppen", len(RZ), "fehlen", weg.sum())
    RZ, RP, RG, ma = RZ[~weg], RP[~weg], RG[~weg], ma[~weg]
    n = len(RZ)
    gr = RG * 1.42 * (1 + r.normal(0, 0.06, n)) * (1 + 0.22 * gl(np.abs(RP), 0.25, 0.22))
    hoch = 1 + r.exponential(0.2, n) + 0.8 * ma
    auf = np.clip(r.normal(0.05, 0.05, n) + 0.25 * ma * r.random(n) + (r.random(n) < 0.03) * 0.18, 0, 0.5)
    dreh = r.normal(0, 0.06, n) + (r.random(n) < 0.03) * r.normal(0, 0.25, n)
    a, b, h = (
        la[None] * gr[:, None],
        lb[None] * gr[:, None],
        lh[None] * gr[:, None] * hoch[:, None] * 0.62 + a_(la, auf, gr),
    )
    cd, sd = np.cos(dreh)[:, None], np.sin(dreh)[:, None]
    a, b = a * cd - b * sd, a * sd + b * cd
    zz = (RZ[:, None] + a).ravel()
    R = leib(RZ, RP)
    ph = (RP[:, None] + b / R[:, None]).ravel()
    q, nn, tz, tp, _ = ort(zz, ph, h.ravel() - 0.012)
    L = np.tile(ln, (n, 1))
    no = tz * L[:, :1] + tp * L[:, 1:2] + nn * L[:, 2:] - tz * np.repeat(auf, len(la))[:, None]
    # Rücken dunkel, Flanken elfenbein, dazwischen in Flecken
    dun = ss(
        1.25, 0.35, np.abs(RP) + 0.55 * rau(np.stack([RZ, RP * 3, 0 * RZ], 1), 0.22, 4, 8) + 0.10 * r.normal(0, 0.5, n)
    )
    ze = np.where(r.random(n) < dun, 2 + (r.random(n) < 0.45 + 0.4 * dun), (r.random(n) < 0.55).astype(int))
    sp = r.integers(0, 4, n)
    u = np.tile(uv0, (n, 1))
    u[:, 0] += np.repeat(sp * 0.25, len(la))
    u[:, 1] += np.repeat(ze * 0.25, len(la))
    c = np.tile(vc, (n, 1))
    c[:, 2] = np.repeat(r.random(n), len(la))
    qq = q
    schm = np.clip(
        0.75 * ss(0.0, 0.5, rau(qq, 0.45, 4, 14) + 0.25 * rau(qq, 2.1, 3, 2))
        + 0.55 * ss(1.5, 2.1, np.abs(ph)) * ss(-0.3, 0.3, rau(qq, 0.8, 3, 6))
        + np.repeat(ma, len(la)) * 0.6,
        0,
        0.9,
    )
    c[:, 3] = schm * np.tile(0.35 + 0.65 * ss(0.9, 0.2, la / la.max()), n)
    jj, gg = spine(zz)
    teile.append(
        Part(
            "d_schuppe",
            q,
            no,
            (st[None] + (np.arange(n) * len(la))[:, None, None]).reshape(-1, 3),
            uv=u,
            col=c,
            joints=jj,
            weights=gg,
        )
    )
    # ---- Haut darunter, in den Narben wulstiges Fleisch
    nz, nf = 760, 112
    z = np.linspace(-0.7, 40.75, nz)
    f = np.linspace(-PI, PI, nf, endpoint=False)
    Z, FI = np.meshgrid(z, f, indexing="ij")
    Z, FI = Z.ravel(), FI.ravel()
    R = leib(Z, FI)
    k = narbe(Z, FI, R)
    tief = -np.maximum(0.075 * np.clip(R, 0, 1), 0.045) * ss(0.02, 0.15, R) + k * (
        0.055 + 0.05 * rau(np.stack([Z, FI * R * 3, 0 * Z], 1), 2.2, 3, 4)
    )
    q, no, *_ = ort(Z, FI, tief)
    i = np.arange(nz * nf).reshape(nz, nf)
    a, b, c_, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
    t = np.concatenate([np.stack([a, b, c_], -1).reshape(-1, 3), np.stack([a, c_, d], -1).reshape(-1, 3)])
    fn = np.cross(q[t[0, 1]] - q[t[0, 0]], q[t[0, 2]] - q[t[0, 0]])
    t = t if fn @ no[t[0, 0]] > 0 else t[:, ::-1]
    c = np.stack([np.where(k > 0.1, 0.8, 0.4), 0 * Z, 0.5 + 0 * Z, np.clip(k * 1.6, 0, 1)], 1)
    jj, gg = spine(Z)
    teile.append(Part("d_kern", q, no, t, uv=np.stack([Z, FI], 1), col=c, joints=jj, weights=gg))
    nb = []
    for i, b in enumerate(bones):
        nb.append(
            dict(
                name=b["name"],
                parent=b["parent"],
                pos=[float(x) for x in NB[i] - (NB[b["parent"]] if b["parent"] >= 0 else 0)],
                rot=[0, 0, 0, 1],
            )
        )
    for p in teile:
        p.nrm = p.nrm / np.linalg.norm(p.nrm, axis=1)[:, None].clip(1e-9)
    write(os.path.join(ART, "models", "drache.skraw"), teile, nb)


def a_(la, auf, gr):
    return la[None] * auf[:, None] * gr[:, None]


def texturen():
    """Schuppen und Bauch auf 2048 verkleinern und altern: Elfenbein, Rauchgrau, Schiefer statt Weiß und Hellblau. Dazu
    Schmutz."""
    from PIL import Image
    import textures as X

    X.OUT = os.path.join(ART, "textures")
    lade = lambda n: Image.open(os.path.join(ROH, n + ".png")).convert("RGB").resize((2048, 2048), Image.LANCZOS)
    lin = lambda a: np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4)
    for n in ("d_schuppe", "d_bauch"):
        for k in ("norm", "orm", "height"):
            b = Image.open(os.path.join(ROH, f"{n}_{k}.png"))
            b.resize((2048, 2048), Image.LANCZOS).save(os.path.join(X.OUT, f"{n}_{k}.png"), compress_level=1)
        a = lin(np.asarray(lade(n + "_base")).astype("f4") / 255)
        g = a.mean(-1, keepdims=True)
        v = np.linspace(0, 1, 2048)[:, None, None]
        T = X.Tile(2048, 5)
        f = T.fbm(9, 6, 0.6, 3)[..., None]
        if n == "d_schuppe":
            zeile = np.clip((v * 4).astype(int), 0, 3)
            farbe = np.array(
                [[0.43, 0.355, 0.245], [0.44, 0.415, 0.36], [0.135, 0.155, 0.17], [0.050, 0.058, 0.066]], "f4"
            )[zeile[:, 0, 0]][:, None]
            a = farbe * (g / 0.62) ** 1.35 * (1 + 0.10 * (a / g.clip(1e-3) - 1)) * (1 + 0.35 * f)
        else:
            a = np.array([0.40, 0.33, 0.235], "f4") * (g / 0.55) ** 1.45 * (1 + 0.3 * f)
        Image.fromarray((np.clip(X.srgb(a), 0, 1) * 255 + 0.5).astype("u1")).save(
            os.path.join(X.OUT, n + "_base.png"), compress_level=1
        )
    # Auge: v = 1 ist die Blickrichtung, u = 0.25 oben. Schlitzpupille, Fasern, dunkler Rand, Äderchen
    T = X.Tile(1024, 4)
    th = (1 - T.v) * np.pi
    al = 2 * np.pi * T.u
    x, y = th * np.cos(al), th * np.sin(al)
    fas = T.fbm((46, 2), 4, 0.6, 2, "ridge")
    q = th / 0.74
    pup = X.st(0.03, -0.02, np.abs(x) - 0.105 * np.sqrt(np.clip(1 - (y / 0.60) ** 2, 0, 1)))
    pup = np.where(np.abs(y) > 0.60, 0, pup)
    iris = X.st(1.02, 0.93, q)
    ader = X.st(0.62, 0.85, T.fbm((14, 5), 6, 0.6, 7, "ridge"))
    c = X.lerp((0.42, 0.36, 0.29), (0.30, 0.05, 0.03), ader * 0.7 * X.st(0.8, 1.6, th))
    ic = X.lerp((0.75, 0.82, 0.62), (0.03, 0.20, 0.30), np.clip(q * 1.05 + 0.35 * fas, 0, 1))
    ic = X.lerp(ic, (0.005, 0.01, 0.012), X.st(0.78, 0.97, q))
    c = X.lerp(c, ic, iris)
    c = X.lerp(c, (0.002, 0.002, 0.003), pup)
    X.save(
        "d_auge",
        T,
        c,
        np.clip(0.5 + 0.1 * fas * iris, 0, 1),
        0.10 + 0.1 * (1 - iris),
        size=0.4,
        depth=0.003,
        ao=0,
        mask=iris * (1 - pup) * X.st(1.0, 0.3, q) * (0.45 + 0.55 * X.rng01(fas)),
    )
    T = X.Tile(1024, 9)
    a = T.fbm(7, 7, 0.62, 1)
    b = T.fbm(40, 4, 0.6, 2, "billow")
    h = X.rng01(a + 0.5 * b)
    col = X.lerp((0.040, 0.033, 0.025), (0.150, 0.122, 0.088), h)
    nass = X.st(0.55, 0.3, h)
    X.save("d_schmutz", T, col, h, 0.80 - 0.38 * nass, size=0.8, depth=0.02)


if __name__ == "__main__":
    for n in ("d_schuppe", "d_bauch"):
        for k in ("base", "norm", "orm", "height"):
            z = os.path.join(ROH, f"{n}_{k}.png")
            if not os.path.exists(z):
                import shutil

                shutil.copy2(os.path.join(ART, "textures", f"{n}_{k}.png"), z)
    for a in sys.argv[1:] or ["texturen", "netz"]:
        globals()[a]()
