"""Bausteine der Stadt: Flächen, Kanten mit wenigen Dreiecken, Balken, Dächer, Drehkörper. Nur numpy.
Achsen wie in der Engine: y oben, vorn ist −z. UV in Metern, Farben = AO, Schnee, Variation, Maske."""

import os, sys
import numpy as np

HIER = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HIER, "..", ".."))
from skraw import Part, write

ZIEL = os.path.normpath(os.path.join(HIER, "..", "..", "..", "games", "labor"))
P = "simulation_"


class Form:
    """Sammelt Flächen je Material und schreibt ein Modell"""

    def __init__(s, seed=1):
        s.teile = {}
        s.rng = np.random.default_rng(seed)
        s.lage = np.eye(4)

    def stelle(s, x=0.0, y=0.0, z=0.0, yaw=0.0, k=1.0):
        """Alles Folgende steht dort. Gibt die alte Lage zurück"""
        alt, a = s.lage, np.radians(yaw)
        m = np.eye(4)
        m[:3, :3] = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]) * k
        m[:3, 3] = x, y, z
        s.lage = alt @ m
        return alt

    def netz(s, mat, pos, nrm, tris, uv=None, var=None, ao=1.0, maske=0.0):
        pos, nrm = np.asarray(pos, float).reshape(-1, 3), np.asarray(nrm, float).reshape(-1, 3)
        n = len(pos)
        pos = pos @ s.lage[:3, :3].T + s.lage[:3, 3]
        nrm = nrm @ s.lage[:3, :3].T
        c = np.zeros((n, 4))
        c[:, 0] = ao
        c[:, 2] = s.rng.random() if var is None else var
        c[:, 3] = maske
        uv = np.zeros((n, 2)) if uv is None else np.asarray(uv, float).reshape(-1, 2)
        l = s.teile.setdefault(P + mat, [[], [], [], [], [], 0])
        l[0].append(pos), l[1].append(nrm), l[2].append(np.asarray(tris).reshape(-1, 3) + l[5])
        l[3].append(uv), l[4].append(c)
        l[5] += n

    def flaeche(s, mat, ecken, uv=None, **kw):
        """Ebenes Vieleck, gegen den Uhrzeigersinn von außen gesehen"""
        e = np.asarray(ecken, float)
        n = np.cross(e[1] - e[0], e[2] - e[0])
        n /= max(np.linalg.norm(n), 1e-9)
        t = [[0, i, i + 1] for i in range(1, len(e) - 1)]
        s.netz(mat, e, np.tile(n, (len(e), 1)), t, uv, **kw)

    def kasten(s, mat, mitte, halb, dreh=None, ohne="", **kw):
        """Quader mit harten Kanten. ohne: Seiten weglassen, aus 'xXyYzZ' (klein = negative Seite)"""
        m, h = np.asarray(mitte, float), np.asarray(halb, float)
        R = np.eye(3) if dreh is None else dreh
        kw.setdefault("var", s.rng.random())
        pos, nrm, tri = [], [], []
        for a in range(3):
            for v, w in ((-1, "xyz"[a]), (1, "XYZ"[a])):
                if w in ohne:
                    continue
                b, c = (a + 1) % 3, (a + 2) % 3
                o = len(pos)
                for p, q in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    e = np.zeros(3)
                    e[a], e[b], e[c] = v * h[a], p * h[b], q * h[c]
                    pos.append(m + R @ e)
                    n = np.zeros(3)
                    n[a] = v
                    nrm.append(R @ n)
                tri += [[o, o + 1, o + 2], [o, o + 2, o + 3]] if v > 0 else [[o, o + 2, o + 1], [o, o + 3, o + 2]]
        s.netz(mat, pos, nrm, tri, **kw)

    def balken(s, mat, a, b, breit, tief, aussen, **kw):
        """Balken von a nach b, `aussen` zeigt aus der Wand, dorthin fehlt keine Fläche, nach innen schon"""
        a, b, n = (np.asarray(v, float) for v in (a, b, aussen))
        z = b - a
        l = np.linalg.norm(z)
        z = z / l
        x = np.cross(n, z)
        s.kasten(mat, (a + b) / 2, (breit / 2, tief / 2, l / 2), np.stack([x, n, z], 1), ohne="y", **kw)

    def dreher(s, mat, profil, seiten=12, mitte=(0, 0, 0), deckel=True, rund=360, **kw):
        """Drehkörper um y. profil: (r, y) von unten nach oben"""
        p = np.asarray(profil, float)
        w = np.radians(np.linspace(0, rund, seiten + 1))
        kw.setdefault("var", s.rng.random())
        kr = np.stack([np.sin(w), np.zeros_like(w), np.cos(w)], 1)
        for (r0, y0), (r1, y1) in zip(p[:-1], p[1:]):
            n2 = np.array([y1 - y0, r0 - r1])
            n2 = n2 / max(np.linalg.norm(n2), 1e-9)
            pos = np.concatenate([kr * r0 + [0, y0, 0], kr * r1 + [0, y1, 0]]) + mitte
            nr = np.tile(kr * n2[0] + [0, n2[1], 0], (2, 1))
            k = seiten + 1
            t = [q for i in range(seiten) for q in ([i, i + 1, i + k + 1], [i, i + k + 1, i + k])]
            um = w * max(r0, r1)
            uv = np.concatenate([np.stack([um, np.full(k, y0)], 1), np.stack([um, np.full(k, y1)], 1)])
            s.netz(mat, pos, nr, t, uv, **kw)
        if deckel and p[-1][0] > 0.01:
            s.flaeche(mat, [kr[i] * p[-1][0] + [0, p[-1][1], 0] + mitte for i in range(seiten)], **kw)

    def schreibe(s, name):
        teile = [
            Part(m, np.concatenate(l[0]), np.concatenate(l[1]), np.concatenate(l[2]), np.concatenate(l[3]),
                 np.concatenate(l[4]))
            for m, l in s.teile.items()
        ]
        write(os.path.join(ZIEL, "models", P + name + ".skraw"), teile)


def rausche(x, z, seed=0):
    """Weiches Rauschen −1 bis 1 auf Feldern"""
    ix, iz = np.floor(x).astype(np.int64), np.floor(z).astype(np.int64)
    fx, fz = x - ix, z - iz
    fx, fz = fx * fx * fx * (fx * (fx * 6 - 15) + 10), fz * fz * fz * (fz * (fz * 6 - 15) + 10)

    def h(a, b):
        v = (a * 73856093 ^ b * 83492791 ^ (seed * 2654435761 & 0xFFFFFFF)) & 0xFFFFFFFF
        v = (v ^ v >> 13) * 1274126177 & 0xFFFFFFFF
        return ((v ^ v >> 16) & 0xFFFF) / 32767.5 - 1

    a = h(ix, iz) * (1 - fx) + h(ix + 1, iz) * fx
    b = h(ix, iz + 1) * (1 - fx) + h(ix + 1, iz + 1) * fx
    return a * (1 - fz) + b * fz


def fbm(x, z, n=4, seed=0):
    return sum(rausche(x * 2.03**k + 7.7 * k, z * 2.03**k - 3.1 * k, seed + k) * 0.5**k for k in range(n))
