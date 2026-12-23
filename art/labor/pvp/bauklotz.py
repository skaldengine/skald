"""Bausteine für Gebäude: Kästen mit gefasten Kanten, Wände mit Öffnungen, Wellblech, Rohre. Dazu die Hülle,
an der man sich stößt. Alles sammelt sich je Stoff in einem `Bau`."""

import os

import numpy as np

import mensch  # noqa: F401  (setzt den Pfad zu art/)
import skraw
from orte import ROOT

OUT = os.path.join(ROOT, "games", "labor", "models")
F = np.float32
OBEN = np.array([3.0, 4.0])  # y, oktaedrisch, wie art/maserung.py
ECKE = np.array([[x, y, z] for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)], float)


def _kasten():
    """24 Ecken: je Würfelecke drei, eine je Fläche. Fasen und Eckdreiecke verbinden sie"""
    n = np.zeros((24, 3))
    for i, e in enumerate(ECKE):
        for a in range(3):
            n[i * 3 + a, a] = e[a]
    nr = lambda e, a: int((e[0] > 0) * 4 + (e[1] > 0) * 2 + (e[2] > 0)) * 3 + a
    q = []
    for a in range(3):
        b, c = (a + 1) % 3, (a + 2) % 3
        for s in (-1, 1):
            v = []
            for u, w in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                e = [0, 0, 0]
                e[a], e[b], e[c] = s, u, w
                v.append(nr(e, a))
            q.append(v if s > 0 else v[::-1])
        for u in (-1, 1):
            for w in (-1, 1):
                e0, e1 = [0, 0, 0], [0, 0, 0]
                e0[a], e0[b], e0[c] = -1, u, w
                e1[a], e1[b], e1[c] = 1, u, w
                v = [nr(e0, b), nr(e1, b), nr(e1, c), nr(e0, c)]
                q.append(v if u * w < 0 else v[::-1])
    t = [[a, b, c] for a, b, c, d in q] + [[a, c, d] for a, b, c, d in q]
    for i, e in enumerate(ECKE):
        v = [i * 3, i * 3 + 1, i * 3 + 2]
        t.append(v if e.prod() > 0 else v[::-1])
    t = np.array(t)
    p = np.repeat(ECKE, 3, 0) + n * 0.1
    m = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    falsch = (m * p[t].mean(1)).sum(1) < 0
    t[falsch] = t[falsch][:, ::-1]
    return n, t


KN, KT = _kasten()


class Bau:
    def __init__(s):
        s.t = {}
        s.f = {}

    def netz(s, stoff, p, n, t, col=None, uv=None):
        p = np.asarray(p, float)
        if col is None:
            col = np.tile(np.array([1, 0, 0.45, 0], F), (len(p), 1))
        if uv is None:
            # Ziegel liegen: `grain` im Material dreht die Textur nach dieser Richtung, hier nach oben
            uv = np.tile(OBEN if stoff == "pvp_ziegel" else np.zeros(2), (len(p), 1))
        s.t.setdefault(stoff, []).append((p, np.asarray(n, float), np.asarray(t, int), col, uv))

    def kasten(s, stoff, lo, hi, fase=0.008, R=None, um=None, var=0.45):
        """lo, hi: Ecken. R dreht um `um` (Vorgabe Mitte)"""
        lo, hi = np.asarray(lo, float), np.asarray(hi, float)
        c, h = (lo + hi) / 2, np.abs(hi - lo) / 2
        f = min(fase, h.min() * 0.45)
        p = np.repeat(ECKE, 3, 0) * (h - f) + KN * f
        n = KN
        if R is not None:
            R = np.asarray(R, float)
            m = c if um is None else np.asarray(um, float)
            p = (p + c - m) @ R.T + m
            n = n @ R.T
        else:
            p = p + c
        col = np.tile(np.array([1, 0, var, 0], F), (24, 1))
        s.netz(stoff, p, n, KT, col)

    def balken(s, stoff, a, b, breit, hoch, fase=0.004, oben=(0, 1, 0), var=0.45):
        """Kasten entlang einer Strecke"""
        a, b = np.asarray(a, float), np.asarray(b, float)
        d = b - a
        l = np.linalg.norm(d)
        x = d / l
        o = np.asarray(oben, float)
        if abs(x @ o) > 0.95:
            o = np.array([1.0, 0, 0])
        z = np.cross(x, o)
        z /= np.linalg.norm(z)
        R = np.stack([x, np.cross(z, x), z], 1)
        m = (a + b) / 2
        s.kasten(stoff, m - [l / 2, hoch / 2, breit / 2], m + [l / 2, hoch / 2, breit / 2], fase, R, var=var)

    def traeger(s, stoff, a, b, breit=0.2, hoch=0.3, dick=0.014, oben=(0, 1, 0)):
        """Doppel-T"""
        a, b = np.asarray(a, float), np.asarray(b, float)
        x = (b - a) / np.linalg.norm(b - a)
        o = np.asarray(oben, float)
        o = o - x * (o @ x)
        o /= np.linalg.norm(o)
        for k in (-1, 1):
            v = o * k * (hoch / 2 - dick / 2)
            s.balken(stoff, a + v, b + v, breit, dick, 0.003, o)
        s.balken(stoff, a, b, dick * 0.8, hoch - dick * 2, 0.002, o)

    def rohr(s, stoff, pts, r, seiten=12, schellen=0):
        pts = np.asarray(pts, float)
        d = np.gradient(pts, axis=0)
        d /= np.linalg.norm(d, axis=1, keepdims=True)
        o = np.array([0, 1.0, 0]) if abs(d[0][1]) < 0.9 else np.array([1.0, 0, 0])
        w = np.linspace(0, 2 * np.pi, seiten + 1)[:-1]
        P, N = [], []
        for p, x in zip(pts, d):
            z = np.cross(x, o)
            z /= np.linalg.norm(z)
            o = np.cross(z, x)
            n = np.cos(w)[:, None] * o + np.sin(w)[:, None] * z
            P.append(p + n * r)
            N.append(n)
        i = np.arange(len(pts) - 1)[:, None] * seiten + np.arange(seiten)
        j = np.arange(len(pts) - 1)[:, None] * seiten + (np.arange(seiten) + 1) % seiten
        q = np.stack([i, i + seiten, j + seiten, j], -1).reshape(-1, 4)
        t = np.concatenate([q[:, [0, 2, 1]], q[:, [0, 3, 2]]])
        s.netz(stoff, np.concatenate(P), np.concatenate(N), t)

    def gitter(s, stoff, o, u, v, n, zelle, offen=(), farbe=None, versatz=None):
        """Ebene mit feinem Raster ab o entlang u und v. offen: Rechtecke (u0, v0, u1, v1) in Metern.
        farbe(P, u, v) → Eckfarben, versatz(P, u, v) → Meter entlang n"""
        o, u, v, n = (np.asarray(x, float) for x in (o, u, v, n))
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        a = {0.0, lu} | {x for r in offen for x in (r[0], r[2])}
        b = {0.0, lv} | {x for r in offen for x in (r[1], r[3])}

        def linie(m, l):
            m = sorted(x for x in m if -1e-6 <= x <= l + 1e-6)
            out = [m[0]]
            for p, q in zip(m[:-1], m[1:]):
                k = max(1, int(np.ceil((q - p) / zelle)))
                out += list(np.linspace(p, q, k + 1)[1:])
            return np.array(out)

        ga, gb = linie(a, lu), linie(b, lv)
        A, B = np.meshgrid(ga, gb, indexing="ij")
        P = o + A[..., None] * u / lu + B[..., None] * v / lv
        P = P.reshape(-1, 3)
        N = np.tile(n, (len(P), 1))
        if versatz is not None:
            P = P + n * versatz(P, A.ravel(), B.ravel())[:, None]
        k = len(gb)
        i = (np.arange(len(ga) - 1)[:, None] * k + np.arange(k - 1)).ravel()
        ma, mb = (ga[:-1] + ga[1:]) / 2, (gb[:-1] + gb[1:]) / 2
        MA, MB = np.meshgrid(ma, mb, indexing="ij")
        weg = np.zeros(MA.shape, bool)
        for r in offen:
            weg |= (MA > r[0]) & (MA < r[2]) & (MB > r[1]) & (MB < r[3])
        i = i[~weg.ravel()]
        t = np.concatenate([np.stack([i, i + k, i + k + 1], 1), np.stack([i, i + k + 1, i + 1], 1)])
        if np.cross(u, v) @ n < 0:
            t = t[:, ::-1]
        col = None if farbe is None else farbe(P, A.ravel(), B.ravel())
        s.netz(stoff, P, N, t, col)

    def blech(s, stoff, o, u, v, n, welle=0.076, tief=0.018, reihen=1, var=0.45, beule=0.0, saat=0):
        """Wellblechtafel, die Wellen laufen entlang v"""
        o, u, v, n = (np.asarray(x, float) for x in (o, u, v, n))
        lu = np.linalg.norm(u)
        k = max(4, int(lu / welle * 6)) + 1
        a = np.linspace(0, lu, k)
        b = np.linspace(0, 1, reihen + 1)
        A, B = np.meshgrid(a, b, indexing="ij")
        w = np.sin(A / welle * 2 * np.pi)
        P = (o + A[..., None] * u / lu + B[..., None] * v + (w * tief / 2)[..., None] * n).reshape(-1, 3)
        if beule:
            from sdf import noise  # zieht numba nach, das lädt lange

            P = P + n * (noise((P + saat).astype(F), 1.3, 2, seed=saat % 50) * beule)[:, None]
        st = np.cos(A / welle * 2 * np.pi) * tief * np.pi / welle
        N = (n - st[..., None] * u / lu).reshape(-1, 3)
        N /= np.linalg.norm(N, axis=1, keepdims=True)
        r = reihen + 1
        i = (np.arange(k - 1)[:, None] * r + np.arange(reihen)).ravel()
        t = np.concatenate([np.stack([i, i + r, i + r + 1], 1), np.stack([i, i + r + 1, i + 1], 1)])
        if np.cross(u, v) @ n < 0:
            t = t[:, ::-1]
        # Von beiden Seiten zu sehen
        col = np.tile(np.array([1, 0, var, 0], F), (len(P), 1))
        s.netz(stoff, P, N, t, col)
        s.netz(stoff, P - n * 0.0015, -N, t[:, ::-1], col)

    # ---- Woran man sich stößt
    def fest(s, art, lo, hi, R=None, um=None):
        b = Bau()
        b.kasten("x", lo, hi, 0.0005, R, um)
        p, n, t, _, _ = b.t["x"][0]
        s.f.setdefault(art, []).append((p, n, t))

    def beides(s, stoff, art, lo, hi, fase=0.008, R=None, um=None, var=0.45):
        s.kasten(stoff, lo, hi, fase, R, um, var)
        s.fest(art, lo, hi, R, um)

    # ---- Schreiben
    def schreibe(s, name):
        teile = []
        for stoff, l in s.t.items():
            off = np.cumsum([0] + [len(x[0]) for x in l])
            teile.append(
                skraw.Part(
                    stoff, np.concatenate([x[0] for x in l]), np.concatenate([x[1] for x in l]),
                    np.concatenate([x[2] + o for x, o in zip(l, off)]), np.concatenate([x[4] for x in l]),
                    np.concatenate([x[3] for x in l]),
                )
            )  # fmt: skip
        skraw.write(os.path.join(OUT, name + ".skraw"), teile)
        for art, l in s.f.items():
            off = np.cumsum([0] + [len(x[0]) for x in l])
            t = skraw.Part(
                "pvp_fest_" + art, np.concatenate([x[0] for x in l]), np.concatenate([x[1] for x in l]),
                np.concatenate([x[2] + o for x, o in zip(l, off)]),
            )  # fmt: skip
            skraw.write(os.path.join(OUT, "%s_%s.skraw" % (name, art)), [t])


def dreh_y(grad):
    c, s = np.cos(np.radians(grad)), np.sin(np.radians(grad))
    return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
