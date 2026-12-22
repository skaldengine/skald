"""Schuppen in Reihen auf dem neuen Leib und die Haut darunter"""

import numpy as np

from skraw import Part
from .gestalt import leib, narbe, ort, spine
from .masse import PI, gl, rau, ss


def vorbild(m, P, T, MA, teil, nt, A, E, w, col):
    """Vorbild einer Schuppe: aus der Mitte der Flanke, in Länge, Breite, Höhe zerlegt"""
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
    return la, lb, lh, ln, uv0, st, vc


def schuppen(teile, la, lb, lh, ln, uv0, st, vc):
    """Reihen aus Schuppen rund um den Leib, in den Narben fehlen sie"""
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


def haut(teile):
    """Haut darunter, in den Narben wulstiges Fleisch"""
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


def a_(la, auf, gr):
    return la[None] * auf[:, None] * gr[:, None]
