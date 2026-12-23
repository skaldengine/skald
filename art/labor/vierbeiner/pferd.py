"""Das Pferd: Haarkleid, Hufe, Augen, Mähne, Schweif, dazu Sattel und Zaum.
LAUT=1 python art/labor/vierbeiner/pferd.py [bilder]      schreibt vierbeiner_pferd und vierbeiner_pferd_sattel (.skraw)
"""

import os
import sys

import grund as G
import numpy as np
import pferd_form as W
import pferd_haar as H
import pferd_zeug as Z
import sdf as S
from fell import einheit, haare
from grund import F, Part, V, noise
from wolf import augapfel_an

st = S.st
FELL, HAAR, SK = "vierbeiner_pferd_fell", H.HAAR, H.SK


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


def kurzes(leib, kopf, ls, ks):
    """Fesselhaar, Stern auf der Stirn, Haarsaum im Ohr, Tasthaare am Maul"""
    y, n = leib.pos[:, 1], leib.nrm
    d = st(0.115, 0.135, y) * st(0.215, 0.18, y) * st(0.2, 0.7, n[:, 2])
    out = [
        haare(
            leib,
            ls * 0 + V(0, -1, 0.5),
            np.full(len(y), 0.055, F),
            d,
            1400,
            np.full(len(y), 0.1, F),
            HAAR,
            0.0016,
            0.35,
            seed=5,
        )
    ]
    d = st(0.075, 0.095, y) * st(0.125, 0.105, y) * (y > 0.07)
    out.append(
        haare(
            leib,
            ls * 0 + V(0, -1, 0),
            np.full(len(y), 0.020, F),
            d,
            2200,
            np.full(len(y), 0.1, F),
            HAAR,
            0.0014,
            0.30,
            seed=6,
        )
    )
    q = kopfort(kopf.pos)
    stern = S.ln(
        np.stack([q[:, 0] / 1.0, (q[:, 2] - 0.145) / 1.7], 1) + 0.006 * noise(kopf.pos, 40, 2, 0.6, 2)[:, None]
    )
    d = st(0.026, 0.018, stern) * (kopf.nrm @ W.HOCH > 0.5)
    l = np.full(len(q), 0.012, F)
    out.append(
        haare(
            kopf,
            ks,
            l,
            d + 1e-9,
            5200,
            np.full(len(q), 0.78, F),
            HAAR,
            0.0014,
            0.12,
            seed=7,
            schwung=0.1,
            buendel=0.1,
            wind=0,
        )
    )
    ohr = (S.ln(q - V(0.05, 0.085, -0.01)) < 0.05) & (q[:, 1] > 0.075) & (kopf.nrm @ W.VOR > 0.1)
    out.append(
        haare(
            kopf,
            ks * 0 + W.HOCH + 0.3 * W.VOR,
            l * 1.2,
            ohr + 1e-9,
            420,
            np.full(len(q), 0.3, F),
            HAAR,
            0.0010,
            0.6,
            seed=8,
        )
    )
    return out


def zuegel():
    """Zwei Riemen vom Gebiss über den Hals bis vor den Sattel"""
    P = [
        np.array(W.am_kopf((0.072, -0.080, 0.45)), F),
        V(0.150, 1.50, -1.13),
        V(0.165, 1.48, -0.90),
        V(0.150, 1.56, -0.62),
        V(0.085, 1.66, -0.38),
        V(0.0, 1.655, -0.27),
    ]
    from scipy.interpolate import PchipInterpolator

    n, m = 90, 6
    k = np.linspace(0, len(P) - 1, n)
    W_ = PchipInterpolator(np.arange(len(P)), np.array(P))(k).astype(F)
    lauf = einheit(np.gradient(W_, axis=0))
    ho = einheit(np.cross(lauf, np.broadcast_to(V(1, 0, 0), lauf.shape)))
    qu = np.cross(ho, lauf)
    al = np.arange(m) * 2 * np.pi / m
    ring = (
        ho[:, None] * (0.0085 * np.cos(al))[None, :, None] + qu[:, None] * (0.0028 * np.sin(al))[None, :, None]
    ).astype(F)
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
        for s, (b, x) in enumerate(
            (("head", 1 - f), ("rein_r" if v > 0 else "rein_l", f - g), ("rein_l" if v > 0 else "rein_r", g))
        ):
            j[:, s], w[:, s] = SK.name.index(b), x
        c = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
        aus = (c * q[t].mean(1)).sum(1) < 0
        t[aus] = t[aus][:, ::-1]
        out.append(
            Part(
                "vierbeiner_leder_braun",
                p,
                q,
                t,
                np.stack([np.repeat(k, m) * 2, np.tile(al, n)], 1).astype(F),
                None,
                j,
                w,
            )
        )
    return out


def bau():
    rng = np.random.default_rng(3)
    leib, ls = netz(W.koerper, (-0.36, 0.035, -1.15), (0.36, 2.05, 1.15), 0.0085, FELL, nicht=("jaw", "ear_l", "ear_r"))
    c = V(*W.am_kopf((0, 0, 0.27)))
    kopf, ks = netz(W.kopf, c - 0.42, c + 0.42, 0.0038, FELL, ("head", "ear_l", "ear_r", "neck_3"), weite=0.015)
    kiefer, _ = netz(W.kiefer, c - 0.42, c + 0.42, 0.0045, FELL, ("jaw", "head"), weite=0.012)
    hufe, _ = netz(
        W.hufe,
        (-0.25, -0.01, -0.6),
        (0.25, 0.1, 0.75),
        0.0038,
        "vierbeiner_huf",
        ("hoof_l", "hoof_r", "hoofh_l", "hoofh_r"),
    )
    sticken(leib, False), sticken(kopf, True)
    kiefer.col[:, 3] = st(0.38, 0.52, kopfort(kiefer.pos)[:, 2])
    q = kopfort(kopf.pos)
    # Tief in den Nüstern und im Ohr ist es dunkel
    kopf.col[:, 0] *= 1 - 0.85 * st(0.020, 0.008, S.ln(q - V(0.055, -0.004, 0.564)))
    teile = [leib, kopf, kiefer, hufe]
    for v in (-1, 1):
        a = W.am_kopf(W.AUGE * V(v, 1, 1))
        teile.append(augapfel_an(SK, a, W.AUGE_R, W.KR @ V(v * 0.93, 0.12, 0.34), "vierbeiner_auge_pferd", "head"))
    teile += [H.maehne(rng), H.schopf(rng), H.schweif(rng), *kurzes(leib, kopf, ls, ks), *H.wimpern(rng)]
    rumpf = ("back", "ribs")
    lo, hi = (-0.42, 0.70, -0.40), (0.42, 1.66, 0.42)
    zeug = [
        netz(Z.sattel, lo, hi, 0.0072, "vierbeiner_leder_braun", rumpf, weite=0.1)[0],
        netz(Z.decke, lo, hi, 0.0095, "vierbeiner_filz", rumpf, weite=0.1)[0],
        netz(Z.eisen, lo, hi, 0.0046, "vierbeiner_eisen", rumpf, weite=0.1)[0],
        netz(Z.eisen, c - 0.42, c + 0.42, 0.0030, "vierbeiner_eisen", ("head",))[0],
        netz(Z.zaum, c - 0.42, c + 0.42, 0.0034, "vierbeiner_leder_braun", ("head", "jaw"), weite=0.012)[0],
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
        TON = {
            FELL: (0.55, 0.33, 0.2),
            HAAR: (0.14, 0.11, 0.1),
            "vierbeiner_leder_braun": (0.45, 0.25, 0.13),
            "vierbeiner_filz": (0.5, 0.12, 0.1),
        }
        ton = lambda t: TON.get(t.mat, (0.3, 0.3, 0.3))
        G.schau(sys.argv[1] + "/p1.png", teile + zeug, "seite", 1200, (0, 1.0, -0.1), 2.6, ton)
        G.schau(sys.argv[1] + "/p2.png", teile + zeug, "schräg", 1200, (0, 1.0, -0.1), 2.6, ton)
        G.schau(sys.argv[1] + "/p3.png", teile + zeug, "schräg", 900, tuple(W.am_kopf((0, 0, 0.27))), 0.9, ton)
        G.schau(sys.argv[1] + "/p4.png", teile, "seite", 900, tuple(W.am_kopf((0, 0, 0.27))), 0.9, ton)
