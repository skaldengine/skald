"""Netze aus Vierecken verfeinern (Catmull-Clark), glätten, Normalen, und ein schneller Blick darauf als Bild"""

import numpy as np

F = np.float64


def kanten(q):
    """eindeutige Kanten und je Viereck ihre Nummern"""
    e = np.stack([q, np.roll(q, -1, 1)], -1).reshape(-1, 2)
    e.sort(1)
    u, inv = np.unique(e, axis=0, return_inverse=True)
    return u, inv.reshape(-1, 4)


def fein(p, q, lin=(), glatt=True):
    """Einmal verfeinern. p (N,3), q (M,4); lin: weitere Werte je Ecke, die nur gemittelt werden"""
    e, ei = kanten(q)
    n, k = len(p), len(e)
    fp = p[q].mean(1)
    mitte = p[e].mean(1)
    zahl = np.bincount(ei.ravel(), minlength=k)
    ep = mitte.copy()
    neu = p.copy()
    if glatt:
        s = np.zeros((k, 3))
        np.add.at(s, ei.ravel(), np.repeat(fp, 4, 0))
        innen = zahl == 2
        ep[innen] = (mitte[innen] * 2 + s[innen]) / 4
        # Ecken
        val = np.bincount(q.ravel(), minlength=n).astype(F)
        Q = np.zeros((n, 3))
        np.add.at(Q, q.ravel(), np.repeat(fp, 4, 0))
        R = np.zeros((n, 3))
        ne = np.zeros(n)
        for i in (0, 1):
            np.add.at(R, e[:, i], mitte)
            np.add.at(ne, e[:, i], 1)
        rand = np.zeros(n, bool)
        rand[e[zahl != 2].ravel()] = True
        m = (val > 2) & ~rand
        v = val[m, None]
        neu[m] = (Q[m] / v + 2 * R[m] / ne[m, None] + (v - 3) * p[m]) / v
        B = np.zeros((n, 3))
        nb = np.zeros(n)
        re = e[zahl == 1]
        for i in (0, 1):
            np.add.at(B, re[:, i], p[re[:, 1 - i]])
            np.add.at(nb, re[:, i], 1)
        m = nb == 2
        neu[m] = p[m] * 0.75 + B[m] / 8
    P = np.concatenate([neu, ep, fp])
    L = [np.concatenate([a, a[e].mean(1), a[q].mean(1)]) for a in lin]
    f = np.arange(len(q)) + n + k
    q2 = np.concatenate([np.stack([q[:, i], ei[:, i] + n, f, ei[:, i - 1] + n], 1) for i in range(4)])
    return P, q2, L


def fein_uv(t, tq):
    """Texturpunkte im gleichen Muster verfeinern, ohne zu glätten"""
    e, ei = kanten(tq)
    n, k = len(t), len(e)
    T = np.concatenate([t, t[e].mean(1), t[tq].mean(1)])
    f = np.arange(len(tq)) + n + k
    return T, np.concatenate([np.stack([tq[:, i], ei[:, i] + n, f, ei[:, i - 1] + n], 1) for i in range(4)])


def nur(q, *felder):
    """Unbenutzte Ecken weglassen"""
    i, j = np.unique(q, return_inverse=True)
    return j.reshape(q.shape), [f[i] for f in felder]


def drei(q):
    t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    return t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]


def normalen(p, t):
    n = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    o = np.zeros_like(p)
    for i in range(3):
        np.add.at(o, t[:, i], n)
    return o / np.linalg.norm(o, axis=1, keepdims=True).clip(1e-12)


def nachbarn(q, n):
    from scipy.sparse import coo_matrix

    e, _ = kanten(q)
    e = e[e[:, 0] != e[:, 1]]
    A = coo_matrix((np.ones(len(e) * 2), (np.r_[e[:, 0], e[:, 1]], np.r_[e[:, 1], e[:, 0]])), (n, n)).tocsr()
    from scipy.sparse import diags

    return diags(1 / np.asarray(A.sum(1)).ravel().clip(1)) @ A


def glaetten(p, q, runden, k=0.5, fest=None):
    A = nachbarn(q, len(p))
    for _ in range(runden):
        d = (A @ p - p) * k
        p = p + (d if fest is None else d * (1 - fest)[:, None])
    return p


def ecken(p, n, q, t, tq, felder=()):
    """Ecken an Nähten der Textur teilen. Gibt pos, nrm, uv, tris und die Felder"""
    a = np.stack([q.ravel(), tq.ravel()], 1)
    u, inv = np.unique(a, axis=0, return_inverse=True)
    return p[u[:, 0]], n[u[:, 0]], t[u[:, 1]], drei(inv.reshape(-1, 4)), [f[u[:, 0]] for f in felder]


def blick(datei, teile, ansichten=("vorn", "seite", "hinten"), hoehe=900, mitte=None, spanne=None):
    """teile: [(pos, tris, farbe)…]. Einfaches Bild ohne Engine: Tiefe und Licht, je Ansicht ein Feld"""
    from PIL import Image

    P = np.concatenate([x[0] for x in teile])
    off = np.cumsum([0] + [len(x[0]) for x in teile])
    T = np.concatenate([x[1] + o for x, o in zip(teile, off)]).astype(int)
    C = np.concatenate([np.tile(np.array(x[2], F), (len(x[1]), 1)) for x in teile])
    N = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    N /= np.linalg.norm(N, axis=1, keepdims=True).clip(1e-12)
    c = (P.min(0) + P.max(0)) / 2 if mitte is None else np.array(mitte, F)
    sp = (P.max(0) - P.min(0)).max() * 1.05 if spanne is None else spanne
    A = dict(
        vorn=([-1, 0, 0], [0, 1, 0]), hinten=([1, 0, 0], [0, 1, 0]), seite=([0, 0, -1], [0, 1, 0]),
        links=([0, 0, 1], [0, 1, 0]), oben=([1, 0, 0], [0, 0, -1]), unten=([-1, 0, 0], [0, 0, -1]),
        schraeg=([-0.8, 0, -0.6], [0.18, 0.95, -0.25]), auge=([1, 0, 0], [0, 0.97, -0.25]),
    )  # fmt: skip
    felder = []
    for a in ansichten:
        r, o = (np.array(x, F) for x in A[a])
        o = o - r * (o @ r)
        o /= np.linalg.norm(o)
        v = np.cross(r, o)
        s = hoehe / sp
        x = (P - c) @ r * s + hoehe / 2
        y = hoehe / 2 - (P - c) @ o * s
        z = (P - c) @ v
        # Dreiecke dicht mit Punkten füllen statt zeilenweise zu zeichnen
        ec = np.stack([x, y, z], 1)[T]
        g = np.maximum(np.abs(ec[:, 1] - ec[:, 0]), np.abs(ec[:, 2] - ec[:, 0]))[:, :2].max(1)
        L = 0.25 + 0.75 * np.clip(N @ (v * 0.6 + o * 0.6 - r * 0.5), 0, 1) + 0.1 * np.clip(N @ r, 0, 1)
        L = np.where(N @ v > 0, L, 0.05)
        bild, tief = np.full((hoehe * hoehe, 3), 0.16), np.full(hoehe * hoehe, -1e9)
        for lo, hi in ((0, 2), (2, 5), (5, 12), (12, 30), (30, 80), (80, 1e9)):
            m = np.where((g >= lo) & (g < hi))[0]
            if not len(m):
                continue
            k = int(min(hi, max(g[m].max(), 1)) * 1.5) + 1
            b = np.array([(i / k, j / k) for i in range(k + 1) for j in range(k + 1 - i)])
            for teil in np.array_split(m, max(1, len(m) * len(b) // 4000000)):
                e = ec[teil]
                pt = e[:, None, 0] + b[None, :, :1] * (e[:, None, 1] - e[:, None, 0])
                pt = pt + b[None, :, 1:] * (e[:, None, 2] - e[:, None, 0])
                pt = pt.reshape(-1, 3)
                f = np.repeat(teil, len(b))
                i, j = pt[:, 0].astype(int), pt[:, 1].astype(int)
                ok = (i >= 0) & (j >= 0) & (i < hoehe) & (j < hoehe)
                ix, tz, f = (j * hoehe + i)[ok], pt[ok, 2], f[ok]
                od = np.argsort(tz, kind="stable")
                ix, tz, f = ix[od], tz[od], f[od]
                besser = tz > tief[ix]
                ix, tz, f = ix[besser], tz[besser], f[besser]
                tief[ix] = tz
                bild[ix] = C[f] * L[f, None]
        felder.append(bild.reshape(hoehe, hoehe, 3))
    Image.fromarray((np.concatenate(felder, 1).clip(0, 1) ** 0.6 * 255).astype(np.uint8)).save(datei)
