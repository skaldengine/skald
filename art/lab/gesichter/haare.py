"""Bart, Brauen, Wimpern und Haarkranz als schmale Karten, die auf der Haut wachsen, fallen und Büschel bilden.
Maße wie in kopf.py. Jede Karte merkt sich die Ecke der Haut unter ihrer Wurzel: Mit ihr bewegt sie sich."""

import numpy as np
from scipy.interpolate import LinearNDInterpolator, NearestNDInterpolator
from scipy.spatial import cKDTree

from blick import normals
from karte import rausch
from kopf import MITTE, weich

rng = np.random.default_rng(21)
eins = lambda v: v / np.linalg.norm(v, axis=-1, keepdims=True).clip(1e-9)


class Haut:
    def __init__(s, k):
        q = k["quads"][..., 0]
        s.p, s.t = k["p"], np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
        s.n = normals(s.p, s.t)
        a, b, c = (s.p[s.t[:, i]] for i in range(3))
        s.mitte, s.flaeche = (a + b + c) / 3, np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2
        aussen = (s.p[:, 2] > -99) & ~(
            (np.abs(s.p[:, 0]) < 3.4) & (s.p[:, 1] < -0.6) & (s.p[:, 1] > -5.7) & (s.p[:, 2] < 8.6)
        )
        s.baum = cKDTree(s.p[aussen])
        s.nr = np.flatnonzero(aussen)

    def saat(s, dichte, je_cm2):
        """Zufällige Wurzeln, wo dichte(Orte, Normalen) groß ist"""
        w = s.flaeche * dichte(s.mitte, s.n[s.t[:, 0]])
        n = int(w.sum() * je_cm2)
        i = rng.choice(len(w), n, p=w / w.sum())
        r = rng.random((n, 2))
        r[r.sum(1) > 1] = 1 - r[r.sum(1) > 1]
        g = np.c_[1 - r.sum(1), r]
        mix = lambda a: (a[s.t[i]] * g[..., None]).sum(1)
        return mix(s.p), eins(mix(s.n)), s.t[i, g.argmax(1)]

    def hinaus(s, q, abstand):
        """Punkte, die in der Haut stecken, davor setzen"""
        d, i = s.baum.query(q)
        i = s.nr[i]
        tief = ((q - s.p[i]) * s.n[i]).sum(1)
        nah = d < 3
        return q + np.where(nah, np.maximum(abstand - tief, 0), 0)[:, None] * s.n[i]


def wachsen(
    h, p, n, kamm, lang, glieder=9, steif=0.75, fall=0.25, kraus=0.15, bueschel=0.6, je=14, start=0.35, dick=0.12
):
    """Linien (N, glieder+1, 3). kamm: Richtung je Wurzel, fall: Schwerkraft, je: Haarkarten je Büschel"""
    l = (lang / glieder)[:, None]
    d = eins(n * start + kamm * (1 - start))
    q, out = p.copy(), [p]
    for k in range(glieder):
        t = (k + 1) / glieder
        w = np.stack([rausch(q[None] * 0.9, 1.0, 2, 300 + a)[0] for a in range(3)], 1)
        ziel = kamm * steif + np.array([0, -1.0, 0]) * fall * (0.4 + t) + w * kraus * 2.2
        d = eins(d * 0.55 + eins(ziel) * 0.45)
        q = q + d * l
        q = h.hinaus(q, dick * (0.6 + t))
        out.append(q)
    out = np.stack(out, 1)
    # Büschel: Nachbarn laufen zur Spitze hin zusammen
    fuehrer = rng.choice(len(p), max(1, len(p) // je), replace=False)
    f = fuehrer[cKDTree(p[fuehrer]).query(p)[1]]
    t = np.linspace(0, 1, glieder + 1)[None, :, None]
    ende = out[f] + (p - p[f])[:, None] * (1 - 0.75 * t) + rng.normal(0, 0.10, (len(p), 1, 3)) * t
    return out + (ende - out) * bueschel * weich(t * 1.3)


def karten(h, linien, wurzel, n, breit, spalten=range(7), dreh=0.6, spitz=0.30, voll=None):
    """Bänder aus den Linien: Ort, Normale, UV, Farbe (Verdeckung, 0, Zufall, 0), Dreiecke, Wurzelecke"""
    N, G = linien.shape[:2]
    d = eins(np.gradient(linien, axis=1))
    aus = eins(linien - linien.mean((0, 1)) * [1, 0.6, 1])
    nr = eins(n[:, None] * 0.55 + aus * 0.45)
    seite = eins(np.cross(d, nr))
    w = rng.normal(0, dreh, N)[:, None, None]
    seite = seite * np.cos(w) + np.cross(d, seite) * np.sin(w)
    t = np.linspace(0, 1, G)
    b = (
        (np.asarray(breit) * rng.uniform(0.7, 1.25, N))[:, None]
        * (1 - (1 - spitz) * t**2)
        * (0.75 + 0.25 * weich(t * 5))
    )
    ecke = np.stack([linien - seite * b[..., None] / 2, linien + seite * b[..., None] / 2], 2)
    sp = rng.choice(list(spalten), N)
    flip = rng.random(N) < 0.5
    u = np.stack([sp + np.where(flip, 0.98, 0.02), sp + np.where(flip, 0.02, 0.98)], 1) / 8
    uv = np.stack([np.repeat(u[:, None], G, 1), np.repeat(np.repeat(t[None, :, None], N, 0), 2, 2) * 0.98 + 0.01], -1)
    nn = np.repeat(nr[:, :, None], 2, 2) + np.stack([-seite, seite], 2) * 0.25
    ao = np.clip(0.38 + 0.62 * weich(t * 2.2), 0, 1)[None] * rng.uniform(0.72, 1, N)[:, None]
    zufall = np.repeat(rng.beta(2.2, 2.0, N)[:, None], G, 1)
    col = np.stack([ao, 0 * ao, zufall, 0 * ao], -1)
    col = np.repeat(col[:, :, None], 2, 2)
    q = np.arange(G - 1)
    f = np.concatenate([np.stack([2 * q, 2 * q + 1, 2 * q + 3], 1), np.stack([2 * q, 2 * q + 3, 2 * q + 2], 1)])
    tris = (f[None] + (np.arange(N) * G * 2)[:, None, None]).reshape(-1, 3)
    return dict(
        p=ecke.reshape(-1, 3),
        n=eins(nn).reshape(-1, 3),
        uv=uv.reshape(-1, 2),
        col=col.reshape(-1, 4),
        t=tris,
        wurzel=np.repeat(wurzel, G * 2),
        lauf=np.repeat(np.repeat(t[None], N, 0).ravel(), 2),
    )


def richtung(p, x, y, z):
    s = np.sign(p[:, 0])
    return eins(
        np.stack([np.broadcast_to(a, len(p)) * (s if i == 0 else 1) for i, a in enumerate((x, y, z))], 1).astype(float)
    )


def einzelne(h, wo, je_cm2, kamm, lang):
    """Haare, die sich keinem Büschel fügen: je eines auf einer hauchdünnen Karte"""
    p, n, w = h.saat(wo, je_cm2)
    k = eins(richtung(p, *kamm) + rng.normal(0, 0.16, (len(p), 3)))
    l = wachsen(h, p, n, k, rng.uniform(*lang, len(p)), 7, 0.8, 0.4, 0.45, 0.35, 12, 0.3, 0.2)
    return karten(h, l, w, n, 0.017, [7], 1.2, 0.3)


def bart(h):
    def wo(p, n):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        # Obere Kante von den Koteletten zum Mundwinkel, unten bis an den Hals
        kante = np.interp(x, [0, 2.4, 3.2, 5.0, 6.4, 7.1, 7.6], [-4.95, -4.8, -3.3, -2.6, -0.9, 2.2, 3.4])
        a = weich((kante - y) / 0.55) * weich((y + 9.6) / 1.2) * (z > 1.9 - 0.25 * np.clip(-y - 2, 0, 9)) * (z > -0.5)
        ohr = (x > 7.3) & (z < 2.6)
        lippe = (x < 2.5) & (y > -5.0)
        return a * ~ohr * ~lippe * (0.35 + 0.65 * weich((kante - y) / 1.6))

    p, n, w = h.saat(wo, 27)
    x, y = np.abs(p[:, 0]), p[:, 1]
    vorn = np.exp(-((x / 3.0) ** 2)) * weich((-y - 3.5) / 2.5)
    lang = 2.6 + 4.0 * weich((-y - 0.5) / 4) + 8.0 * vorn
    lang *= rng.uniform(0.62, 1.15, len(p))
    kamm = richtung(p, 0.16 - 0.10 * weich(x / 5), -1.0, 0.16 + 0.10 * vorn)
    l = wachsen(h, p, n, kamm, lang, 9, 0.75, 0.42, 0.50, 0.62, 13, 0.42, 0.18)
    return zusammen([karten(h, l, w, n, 0.40), einzelne(h, wo, 5, kamm=(0.12, -1, 0.3), lang=(3, 9))])


def schnurrbart(h):
    def wo(p, n):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        oben, unten = -1.55 - 0.16 * x**1.5, -3.02 - 0.11 * x**2 + 0.12 * np.exp(-((x / 0.35) ** 2))
        return (y < oben) * (y > unten) * (x < 3.0) * (z > 8.5) * (0.55 + 0.45 * weich(x / 0.6))

    p, n, w = h.saat(wo, 105)
    x = np.abs(p[:, 0])
    kamm = richtung(p, 0.55 + 0.35 * weich(x / 1.5), -0.85, 0.22)
    lang = (2.0 + 2.6 * weich(x / 2.0)) * rng.uniform(0.7, 1.15, len(p))
    l = wachsen(h, p, n, kamm, lang, 7, 0.8, 0.30, 0.22, 0.45, 11, 0.40, 0.12)
    return zusammen([karten(h, l, w, n, 0.26), einzelne(h, wo, 20, kamm=(0.6, -0.7, 0.4), lang=(1.5, 4))])


def fliege(h):
    """Haare unter der Unterlippe"""

    def wo(p, n):
        return np.exp(-(((np.abs(p[:, 0])) / 1.3) ** 4)) * (p[:, 1] < -4.75) * (p[:, 1] > -5.6) * (p[:, 2] > 8.5)

    p, n, w = h.saat(wo, 45)
    l = wachsen(h, p, n, richtung(p, 0.1, -1, 0.35), rng.uniform(2, 4.5, len(p)), 6, 0.8, 0.3, 0.2, 0.5, 9, 0.4, 0.15)
    return karten(h, l, w, n, 0.26)


def brauen(h):
    def wo(p, n):
        x, y = np.abs(p[:, 0]), p[:, 1]
        m = np.interp(x, [0.9, 1.6, 2.6, 3.8, 4.9, 5.7], [5.35, 5.65, 5.98, 6.05, 5.65, 5.0])
        b = np.interp(x, [0.9, 1.6, 3.6, 5.7], [0.30, 0.42, 0.36, 0.16])
        return np.exp(-(((y - m) / b) ** 4)) * (x > 0.95) * (x < 5.7) * (p[:, 2] > 5)

    p, n, w = h.saat(wo, 170)
    x = np.abs(p[:, 0])
    a = np.interp(x, [0.9, 1.5, 3.4, 5.6], [1.35, 0.85, 0.25, -0.45]) + rng.normal(0, 0.28, len(p))
    kamm = richtung(p, np.cos(a), np.sin(a), 0.30)
    lang = np.interp(x, [0.9, 2, 4.4, 5.7], [0.9, 1.35, 1.7, 1.1]) * rng.uniform(0.6, 1.35, len(p))
    l = wachsen(h, p, n, kamm, lang, 6, 0.9, 0.20, 0.30, 0.35, 8, 0.42, 0.06)
    fein = einzelne(h, wo, 60, kamm=(0.8, 0.35, 0.5), lang=(0.8, 2.2))
    return zusammen([karten(h, l, w, n, 0.105, range(3, 7), 0.8), fein])


def kranz(h):
    """Haarkranz um die Glatze, hinter den Ohren und im Nacken"""

    def wo(p, n):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        winkel = np.degrees(np.arctan2(x, -(z + 0.5)))  # 0 = hinten, 90 = Seite
        oben = np.interp(winkel, [0, 50, 85, 105, 118], [7.4, 7.0, 5.9, 5.2, 4.4])
        unten = np.interp(winkel, [0, 50, 80, 95, 118], [-5.4, -5.0, 3.4, 3.8, 2.0])
        ohr = ((x > 7.55) & (y < 3.9) & (z > -2.2) & (z < 2.8)) | ((z > 0.2) & (y < 4.6))
        return weich((oben - y) / 1.3) * weich((y - unten) / 0.7) * (winkel < 118) * ~ohr

    p, n, w = h.saat(wo, 15)
    seite = weich((p[:, 2] + 4) / 5)
    kamm = richtung(p, 0.18, -1.0, -0.42 * seite - 0.12)
    lang = (4.6 + 2.8 * weich((-p[:, 2]) / 6)) * rng.uniform(0.6, 1.2, len(p))
    l = wachsen(h, p, n, kamm, lang, 8, 0.8, 0.35, 0.36, 0.60, 12, 0.32, 0.20)
    return zusammen([karten(h, l, w, n, 0.40), einzelne(h, wo, 4, kamm=(0.25, -1, -0.4), lang=(3, 7))])


def wimpern(k):
    """Einzelne Wimpern entlang der Wimpernbögen von ICT-FaceKit. wurzel zählt hier in `rest`"""
    H, r, t, uv = 14062, k["rest"], k["rest_t"], k["rest_uv"]
    out = []
    for a, b, s in ((25351 - H, 26035 - H, "l"), (26035 - H, 26719 - H, "r")):
        m = ((t >= a) & (t < b)).all(1)
        T, U = t[m] - a, uv[m]
        eltern = np.arange(b - a)
        for _ in range(60):  # Zusammenhang
            for i in range(3):
                j = T[:, (i + 1) % 3]
                lo = np.minimum(eltern[T[:, i]], eltern[j])
                np.minimum.at(eltern, T[:, i], lo)
                np.minimum.at(eltern, j, lo)
        for e in np.unique(eltern):
            i = np.unique(T[eltern[T[:, 0]] == e])
            u = np.zeros((b - a, 2))
            u[T.ravel()] = U.reshape(-1, 2)
            u, p = u[i], r[a:b][i]
            d = np.linalg.norm(p - MITTE[s], axis=1)
            u = (u - u.min(0)) / np.ptp(u, axis=0).clip(1e-6)
            c = [np.corrcoef(u[:, j], d)[0, 1] for j in (0, 1)]
            q = int(np.abs(c[1]) > np.abs(c[0]))  # Achse von der Wurzel zur Spitze
            v = np.stack([u[:, 1 - q], u[:, q] if c[q] > 0 else 1 - u[:, q]], 1)
            lin, nah = LinearNDInterpolator(v, p), NearestNDInterpolator(v, i)
            oben = p[:, 1].mean() > MITTE[s][1] - 0.15
            n = 58 if oben else 26
            x = np.sort(rng.uniform(0.02, 0.98, n))
            g = np.linspace(0.0, 1, 6)[None] * rng.uniform(0.6, 0.95, (n, 1))
            zug = x[:, None] + rng.normal(0, 0.018, (n, 1)) * g
            l = lin(np.stack([zug.clip(0.01, 0.99), g.clip(0.01, 0.99)], -1))
            ok = np.isfinite(l).all((1, 2))
            nn = np.repeat(eins(p.mean(0) - MITTE[s])[None], ok.sum(), 0)
            out.append(
                karten(None, l[ok], nah(np.stack([x, 0 * x], 1))[ok] + a, nn, 0.022 if oben else 0.016, [7], 0.3, 0.12)
            )
    return zusammen(out)


def zusammen(teile):
    off = np.cumsum([0] + [len(e["p"]) for e in teile])
    o = {k: np.concatenate([e[k] for e in teile]) for k in teile[0] if k != "t"}
    o["t"] = np.concatenate([e["t"] + a for e, a in zip(teile, off)])
    return o


def alle(k):
    h = Haut(k)
    return dict(bart=zusammen([bart(h), schnurrbart(h), fliege(h), kranz(h)]), brauen=brauen(h), wimpern=wimpern(k))


if __name__ == "__main__":
    from PIL import Image
    from blick import shot

    k = np.load("cache/gesichter/kopf.npz")
    o, h = alle(k), Haut(k)
    for n, e in o.items():
        print(n, len(e["t"]), "Dreiecke")
    alles = zusammen(list(o.values()))
    p = np.concatenate([h.p, alles["p"]])
    t = np.concatenate([h.t, alles["t"] + len(h.p)])
    c = np.concatenate(
        [
            np.full((len(h.p), 3), [0.62, 0.42, 0.33]),
            alles["col"][:, [0, 0, 0]] * 0.8 * (0.7 + 0.5 * alles["col"][:, 2:3]),
        ]
    )
    n = np.concatenate([h.n, alles["n"]])
    Image.fromarray(np.concatenate([shot(p, t, y, (640, 1000), 27, (0, -3, 0), c, n) for y in (0, 40, 90)], 1)).save(
        "cache/gesichter/haare.png"
    )
