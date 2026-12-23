"""Das Pferd: Haarkleid, Hufe, Augen, Mähne, Schweif, dazu Sattel und Zaum.
LAUT=1 python art/labor/vierbeiner/pferd.py [bilder]      schreibt vierbeiner_pferd und vierbeiner_pferd_sattel (.skraw)"""

import os
import sys

import grund as G
import numpy as np
import pferd_form as W
import sdf as S
from fell import einheit, haare
from grund import F, Part, V, noise
from langhaar import STUFEN, an_ketten, baender, heraus
from wolf import augapfel_an

st = S.st
FELL, HAAR = "vierbeiner_pferd_fell", "vierbeiner_pferd_haar"
SK = W.skelett()


def kopfort(p):
    q = (p - W.KOPF) @ W.KR
    q[:, 0] = np.abs(q[:, 0])
    return q


def strich_uv(p, j, w):
    """u läuft mit dem Strich des Haars, v quer dazu: gibt dem Glanz seine Richtung. Eine Kachel = 12 cm"""
    a, s = np.zeros((len(SK.name), 3), F), np.tile(V(0, 0, 1), (len(SK.name), 1))
    for g in reversed(SK.glieder):
        a[g[0]], s[g[0]] = g[1], g[5]
    q = einheit(np.cross(s, V(1, 0, 0)) + 1e-4)
    d = p[:, None] - a[j]
    u, v = ((d * s[j]).sum(-1) * w).sum(1), ((d * q[j]).sum(-1) * w).sum(1)
    return np.stack([u, v + 0.7 * p[:, 0]], 1) / 0.12


def netz(f, lo, hi, h, stoff, nur=None, nicht=(), weite=0.03):
    p, n, t = S.mesh(f, lo, hi, h)
    j, w, strich = SK.haut(p, weite, nur, nicht)
    col = np.tile(np.array([1, 0, 0.5, 0], F), (len(p), 1))
    col[:, 2] = 0.5 + 0.30 * noise(p, 9, 3, 0.6, 5)
    return Part(stoff, p, n, t, strich_uv(p, j, w), col, j, w), strich


def schwarz(p, kopf):
    """Abzeichen des Braunen: Beine, Maul, Ohrränder schwarz. 0..1"""
    y = p[:, 1] + 0.05 * noise(p, 6, 3, 0.6, 9)
    m = st(0.74, 0.50, y)
    if kopf:
        q = kopfort(p)
        m = st(0.40, 0.56, q[:, 2] + 0.03 * noise(p, 14, 2, 0.6, 4))
        m = np.maximum(m, st(0.115, 0.165, S.ln(q - V(0.044, 0.06, 0.012))) * (q[:, 1] > 0.06))
        aug = S.ln((q - W.AUGE) / V(1, 1, 1.3))
        m = np.maximum(m, 0.8 * st(0.036, 0.024, aug))
    return m.astype(F)


def sticken(t, kopf):
    t.col[:, 3] = schwarz(t.pos, kopf)
    return t


def maehne(rng, zahl=6500):
    K = np.array(W.KAMM, F)
    t = np.sort(rng.random(zahl)).astype(F) * (len(K) - 1)
    i = np.minimum(t.astype(int), len(K) - 2)
    r = K[i] + (K[i + 1] - K[i]) * (t - i)[:, None]
    lang = (0.30 + 0.05 * np.sin(t * 1.9)) * rng.uniform(0.72, 1.1, zahl).astype(F)
    # Büschel: Nachbarn laufen zusammen
    b = np.sin(np.floor(t * 9) * 12.9) * 43758.5
    b = (b - np.floor(b) - 0.5).astype(F)
    x, luft = rng.normal(size=(2, zahl)).astype(F)
    s = STUFEN[None]
    quer = V(0, 0.55, -0.83)
    links = rng.random(zahl) < 0.06
    weg = (
        r[:, None]
        + V(1, 0, 0) * (0.012 * x[:, None] * (1 - s) + 0.13 * np.sin(s * 1.5) * np.where(links, -0.8, 1)[:, None])[..., None]
        + V(0, 1, 0) * (0.030 * np.sin(np.minimum(s * 5, np.pi)) - lang[:, None] * s**1.25)[..., None]
        + quer * ((0.040 * b[:, None] + 0.010 * x[:, None]) * np.sin(s * 2.2) - 0.05 * s)[..., None]
    ).astype(F)
    weg[:, 1:] = heraus(weg[:, 1:], W.koerper, (0.006 + 0.016 * np.abs(luft) * np.where(links, 0.4, 1)).clip(0, 0.04)[:, None])
    weg[:, 0] = heraus(weg[:, :1], W.koerper, -0.004)[:, 0]
    aus = einheit(np.stack([np.where(links, -1, 1) * np.ones(zahl), 0.6 + 0 * t, 0 * t], 1).astype(F))
    nrm = einheit((aus[:, None] * (0.3 + s)[..., None] + V(0, 1, 0) * (1 - s)[..., None]).reshape(-1, 3)).reshape(zahl, 6, 3)
    g = an_ketten(SK, (t - 0.5).clip(0, 4), [[f"mane{c}_{k}" for k in range(3)] for c in range(5)],
                  ("neck_0", "neck_1", "neck_1", "neck_2", "neck_3"))
    art = 0.10 + 0.16 * np.abs(luft) + 0.20 * (b > 0.3)
    return baender(weg, nrm.astype(F), g, 0.0026 * rng.uniform(0.7, 1.3, zahl).astype(F), art.astype(F), HAAR, rng)


def schopf(rng, zahl=900):
    a = rng.uniform(-1, 1, zahl).astype(F)
    lang = rng.uniform(0.16, 0.30, zahl).astype(F)
    s = STUFEN[None]
    x = 0.022 * a[:, None] + (0.030 * a[:, None] + 0.010 * rng.normal(size=(zahl, 1))) * np.sin(s * 2.0)
    q = np.stack(np.broadcast_arrays(x, 0.085 + 0.02 * np.sin(s * 3) - 0.02 * s, 0.005 + 0.012 * rng.random((zahl, 1)) + lang[:, None] * s), -1)
    weg = (W.KOPF + q @ W.KR.T).astype(F)
    weg[:, 1:] = heraus(weg[:, 1:], W.kopf, 0.004 + 0.014 * rng.random((zahl, 1)).astype(F))
    nrm = np.broadcast_to(einheit((W.HOCH + V(0, 0.2, 0))[None])[0], weg.shape).astype(F)
    g = an_ketten(SK, np.zeros(zahl, F), [[f"forelock_{k}" for k in range(3)]], ("head",))
    return baender(weg, nrm, g, np.full(zahl, 0.0024, F), 0.1 + 0.15 * rng.random(zahl).astype(F), HAAR, rng)


def schweif(rng, zahl=6500):
    C = np.array(W.SCHWEIF + [(0, 0.34, 0.97)], F)
    bogen = np.concatenate([[0], np.cumsum(S.ln(np.diff(C, axis=0)))])
    ort = lambda l: np.stack([np.interp(l, bogen, C[:, k]) for k in range(3)], -1).astype(F)
    wurzel = (rng.random(zahl) ** 1.3 * 0.40).astype(F)
    al = rng.uniform(0, 2 * np.pi, zahl).astype(F)
    ende = (wurzel + rng.uniform(0.62, 0.98, zahl)).clip(0.7, bogen[-1] + 0.02).astype(F)
    r = np.sqrt(rng.random(zahl)).astype(F)
    s = STUFEN[None]
    l = wurzel[:, None] + (ende - wurzel)[:, None] * s
    dick = np.interp(l, [0, 0.15, 0.4, 0.75, 1.0, 1.2], [0.030, 0.040, 0.066, 0.078, 0.055, 0.018])
    rad = np.where(s < 0.05, np.interp(l, [0, 0.4], [0.030, 0.010]), dick * (0.35 + 0.65 * r[:, None]))
    b = np.sin(np.floor(al * 6) * 78.2) * 0.4
    w = al[:, None] + b[:, None] * s
    aus = np.stack([np.cos(w), 0.0 * w, np.sin(w)], -1).astype(F)
    weg = (ort(l) + aus * rad[..., None]).astype(F)
    tief = (l / bogen[-1] * 7).clip(0, 6.999)
    n = [SK.name.index(f"tail_{k}") for k in range(7)]
    i = np.floor(tief).astype(int)
    f = tief - i
    j = np.zeros((zahl, 6, 4), np.uint8)
    j[..., 0], j[..., 1] = np.array(n)[i.clip(0, 6)], np.array(n)[(i + 1).clip(0, 6)]
    ww = np.zeros((zahl, 6, 4), F)
    ww[..., 0], ww[..., 1] = 1 - st(0.5, 1, f), st(0.5, 1, f)
    art = (0.08 + 0.22 * rng.random(zahl) ** 2 + 0.12 * (wurzel < 0.1)).astype(F)
    return baender(weg, einheit(aus.reshape(-1, 3) + V(0, 0.15, 0)).reshape(aus.shape), (j, ww),
                   0.0030 * rng.uniform(0.7, 1.3, zahl).astype(F), art, HAAR, rng)


def kurzes(leib, kopf, ls, ks):
    """Fesselhaar, Stern auf der Stirn, Haarsaum im Ohr, Tasthaare am Maul"""
    y, n = leib.pos[:, 1], leib.nrm
    d = st(0.115, 0.135, y) * st(0.215, 0.18, y) * st(0.2, 0.7, n[:, 2])
    out = [haare(leib, ls * 0 + V(0, -1, 0.5), np.full(len(y), 0.055, F), d, 1400, np.full(len(y), 0.1, F), HAAR, 0.0016, 0.35, seed=5)]
    d = st(0.075, 0.095, y) * st(0.125, 0.105, y) * (y > 0.07)
    out.append(haare(leib, ls * 0 + V(0, -1, 0), np.full(len(y), 0.020, F), d, 2200, np.full(len(y), 0.1, F), HAAR, 0.0014, 0.30, seed=6))
    q = kopfort(kopf.pos)
    stern = S.ln(np.stack([q[:, 0] / 1.0, (q[:, 2] - 0.145) / 1.7], 1) + 0.006 * noise(kopf.pos, 40, 2, 0.6, 2)[:, None])
    d = st(0.026, 0.018, stern) * (kopf.nrm @ W.HOCH > 0.5)
    l = np.full(len(q), 0.012, F)
    out.append(haare(kopf, ks, l, d + 1e-9, 5200, np.full(len(q), 0.78, F), HAAR, 0.0014, 0.12, seed=7, schwung=0.1, buendel=0.1, wind=0))
    ohr = (S.ln(q - V(0.05, 0.085, -0.01)) < 0.05) & (q[:, 1] > 0.075) & (kopf.nrm @ W.VOR > 0.1)
    out.append(haare(kopf, ks * 0 + W.HOCH + 0.3 * W.VOR, l * 1.2, ohr + 1e-9, 420, np.full(len(q), 0.3, F), HAAR, 0.0010, 0.6, seed=8))
    return out


def wimpern(rng):
    """Obere Lidkante, an beiden Augen"""
    teile = []
    for v in (-1, 1):
        n = 90
        a = rng.uniform(0.25, 2.9, n).astype(F)
        R = S.rot("y", 72) @ np.eye(3, dtype=F)
        q = np.stack([0.021 * np.cos(a), 0.0150 * np.sin(a), 0 * a + 0.0195], 1) @ R.T + W.AUGE
        aus = einheit(np.stack([0.35 * np.cos(a), 0.30 + 0 * a, 0.9 + 0 * a], 1).astype(F) @ R.T)
        s = STUFEN[None, :, None]
        k = q[:, None] + aus[:, None] * 0.017 * s + V(0, 1, 0) * (0.004 * s * s - 0.003 * s)
        k = k * V(v, 1, 1)
        weg = (W.KOPF + k @ W.KR.T).astype(F)
        j = np.zeros((n, 6, 4), np.uint8)
        j[..., 0] = SK.name.index("head")
        w = np.zeros((n, 6, 4), F)
        w[..., 0] = 1
        teile.append(baender(weg, np.broadcast_to(W.HOCH.astype(F), weg.shape), (j, w), np.full(n, 0.0010, F), np.full(n, 0.02, F), HAAR, rng, 0))
    return teile


def zuegel():
    """Zwei Riemen vom Gebiss über den Hals bis vor den Sattel"""
    P = [np.array(W.am_kopf((0.072, -0.080, 0.45)), F), V(0.150, 1.50, -1.13), V(0.165, 1.48, -0.90), V(0.150, 1.56, -0.62), V(0.085, 1.66, -0.38), V(0.0, 1.655, -0.27)]
    from scipy.interpolate import PchipInterpolator

    n, m = 90, 6
    k = np.linspace(0, len(P) - 1, n)
    W_ = PchipInterpolator(np.arange(len(P)), np.array(P))(k).astype(F)
    lauf = einheit(np.gradient(W_, axis=0))
    ho = einheit(np.cross(lauf, np.broadcast_to(V(1, 0, 0), lauf.shape)))
    qu = np.cross(ho, lauf)
    al = np.arange(m) * 2 * np.pi / m
    ring = (ho[:, None] * (0.0085 * np.cos(al))[None, :, None] + qu[:, None] * (0.0028 * np.sin(al))[None, :, None]).astype(F)
    pos, nrm = (W_[:, None] + ring).reshape(-1, 3), einheit(ring.reshape(-1, 3) * 1.0)
    T = [[i * m + a, i * m + (a + 1) % m, (i + 1) * m + a] for i in range(n - 1) for a in range(m)]
    T += [[i * m + (a + 1) % m, (i + 1) * m + (a + 1) % m, (i + 1) * m + a] for i in range(n - 1) for a in range(m)]
    # Vom Gebiss gleitend zur Hand des Reiters, das letzte Stück hängt zwischen beiden Händen
    weit = np.concatenate([[0], np.cumsum(S.ln(np.diff(W_, axis=0)))])
    hand = weit / np.interp(4, k, weit)
    f = np.repeat(np.minimum(hand, 1), m)
    g = np.repeat(np.clip((hand - 1) / (hand[-1] - 1), 0, 1) * 0.5, m)
    out = []
    for v in (1, -1):
        t = np.array(T)
        p, q = pos * V(v, 1, 1), nrm * V(v, 1, 1)
        j, w = np.zeros((len(pos), 4), np.uint8), np.zeros((len(pos), 4), F)
        for s, (b, x) in enumerate((("head", 1 - f), ("rein_r" if v > 0 else "rein_l", f - g), ("rein_l" if v > 0 else "rein_r", g))):
            j[:, s], w[:, s] = SK.name.index(b), x
        c = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
        aus = (c * q[t].mean(1)).sum(1) < 0
        t[aus] = t[aus][:, ::-1]
        out.append(Part("vierbeiner_leder_braun", p, q, t, np.stack([np.repeat(k, m) * 2, np.tile(al, n)], 1).astype(F), None, j, w))
    return out


def bau():
    rng = np.random.default_rng(3)
    leib, ls = netz(W.koerper, (-0.36, 0.035, -1.15), (0.36, 2.05, 1.15), 0.0085, FELL, nicht=("jaw", "ear_l", "ear_r"))
    c = V(*W.am_kopf((0, 0, 0.27)))
    kopf, ks = netz(W.kopf, c - 0.42, c + 0.42, 0.0038, FELL, ("head", "ear_l", "ear_r", "neck_3"), weite=0.015)
    kiefer, _ = netz(W.kiefer, c - 0.42, c + 0.42, 0.0045, FELL, ("jaw", "head"), weite=0.012)
    hufe, _ = netz(W.hufe, (-0.25, -0.01, -0.6), (0.25, 0.1, 0.75), 0.0038, "vierbeiner_huf", ("hoof_l", "hoof_r", "hoofh_l", "hoofh_r"))
    sticken(leib, False), sticken(kopf, True)
    kiefer.col[:, 3] = st(0.38, 0.52, kopfort(kiefer.pos)[:, 2])
    q = kopfort(kopf.pos)
    # Tief in den Nüstern und im Ohr ist es dunkel
    kopf.col[:, 0] *= 1 - 0.85 * st(0.020, 0.008, S.ln(q - V(0.055, -0.004, 0.564)))
    teile = [leib, kopf, kiefer, hufe]
    for v in (-1, 1):
        a = W.am_kopf(W.AUGE * V(v, 1, 1))
        teile.append(augapfel_an(SK, a, W.AUGE_R, W.KR @ V(v * 0.93, 0.12, 0.34), "vierbeiner_auge_pferd", "head"))
    teile += [maehne(rng), schopf(rng), schweif(rng), *kurzes(leib, kopf, ls, ks), *wimpern(rng)]
    rumpf = ("back", "ribs")
    lo, hi = (-0.42, 0.70, -0.40), (0.42, 1.66, 0.42)
    zeug = [
        netz(W.sattel, lo, hi, 0.0072, "vierbeiner_leder_braun", rumpf, weite=0.1)[0],
        netz(W.decke, lo, hi, 0.0095, "vierbeiner_filz", rumpf, weite=0.1)[0],
        netz(W.eisen, lo, hi, 0.0046, "vierbeiner_eisen", rumpf, weite=0.1)[0],
        netz(W.eisen, c - 0.42, c + 0.42, 0.0030, "vierbeiner_eisen", ("head",))[0],
        netz(W.zaum, c - 0.42, c + 0.42, 0.0034, "vierbeiner_leder_braun", ("head", "jaw"), weite=0.012)[0],
        *zuegel(),
    ]
    for t in zeug:
        t.col[:, 3] = 0
    return teile, zeug


if __name__ == "__main__":
    teile, zeug = bau()
    ziel = lambda n: os.path.join(G.ZIEL, "models", n + ".skraw")
    G.write(ziel("vierbeiner_pferd"), teile, SK.knochen())
    G.write(ziel("vierbeiner_pferd_sattel"), teile + zeug, SK.knochen())
    if len(sys.argv) > 1:
        TON = {FELL: (0.55, 0.33, 0.2), HAAR: (0.14, 0.11, 0.1), "vierbeiner_leder_braun": (0.45, 0.25, 0.13), "vierbeiner_filz": (0.5, 0.12, 0.1)}
        ton = lambda t: TON.get(t.mat, (0.3, 0.3, 0.3))
        G.schau(sys.argv[1] + "/p1.png", teile + zeug, "seite", 1200, (0, 1.0, -0.1), 2.6, ton)
        G.schau(sys.argv[1] + "/p2.png", teile + zeug, "schräg", 1200, (0, 1.0, -0.1), 2.6, ton)
        G.schau(sys.argv[1] + "/p3.png", teile + zeug, "schräg", 900, tuple(W.am_kopf((0, 0, 0.27))), 0.9, ton)
        G.schau(sys.argv[1] + "/p4.png", teile, "seite", 900, tuple(W.am_kopf((0, 0, 0.27))), 0.9, ton)
