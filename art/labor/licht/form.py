"""Grundformen für die Lichthalle: Gitter, gedrehte und gezogene Körper, Mauerwerk. Nur numpy."""

import os, sys

# Ein Faden reicht. Viele Fäden bleiben hängen, wenn der Speicher knapp ist
os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")
import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
import skraw

Part = skraw.Part
ZIEL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "games", "labor", "models")


def schreibe(name, teile):
    skraw.write(os.path.abspath(os.path.join(ZIEL, name + ".skraw")), teile)


def normalen(p, t):
    n = np.zeros_like(p)
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    for k in range(3):
        np.add.at(n, t[:, k], f)
    return n / np.linalg.norm(n, axis=1)[:, None].clip(1e-9)


def farbe(n, ao=1.0, b=0.5, a=0.0):
    c = np.zeros((n, 4), np.float32)
    c[:, 0], c[:, 2], c[:, 3] = ao, b, a
    return c


def gitter(mat, p, zu=(False, False), dreh=False, weg=None, col=None, glatt=True):
    """p: (nv, nu, 3). zu: in v und u geschlossen. weg: (nv, nu) Punkte, an denen nichts sein soll"""
    nv, nu = p.shape[:2]
    i = np.arange(nv * nu).reshape(nv, nu)
    if zu[0]:
        i = np.concatenate([i, i[:1]], 0)
    if zu[1]:
        i = np.concatenate([i, i[:, :1]], 1)
    a, b, c, d = i[:-1, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, 1:].ravel(), i[1:, :-1].ravel()
    t = np.concatenate([np.stack([a, b, c], 1), np.stack([a, c, d], 1)])
    if dreh:
        t = t[:, ::-1]
    q = p.reshape(-1, 3).astype(np.float64)
    if weg is not None:
        t = t[~weg.ravel()[t].any(1)]
    n = normalen(q, t)
    c = farbe(len(q)) if col is None else col.reshape(-1, 4)
    used = np.unique(t)
    neu = np.full(len(q), -1)
    neu[used] = np.arange(len(used))
    return Part(mat, q[used], n[used], neu[t], col=c[used])


def dreh(mat, profil, n=32, lappen=None, mitte=(0, 0, 0), **k):
    """Drehkörper um y. profil: [(Radius, Höhe)], lappen: Faktor je Winkel"""
    pr = np.asarray(profil, float)
    w = np.linspace(0, 2 * np.pi, n, endpoint=False)
    f = np.ones(n) if lappen is None else lappen(w)
    r = pr[:, :1] * f[None]
    p = np.stack([r * np.cos(w), np.repeat(pr[:, 1:], n, 1), -r * np.sin(w)], -1) + np.asarray(mitte, float)
    return gitter(mat, p, zu=(False, True), **k)


def zug(mat, weg, profil, oben=(0, 1, 0), zu=False, **k):
    """Profil [(seitlich, hoch)] an einem Weg entlang ziehen"""
    w, pr = np.asarray(weg, float), np.asarray(profil, float)
    t = np.gradient(w, axis=0)
    if zu:
        t = np.roll(w, -1, 0) - np.roll(w, 1, 0)
    t /= np.linalg.norm(t, axis=1)[:, None]
    s = np.cross(t, np.broadcast_to(np.asarray(oben, float), t.shape))
    s /= np.linalg.norm(s, axis=1)[:, None].clip(1e-6)
    h = np.cross(s, t)
    p = w[:, None] + s[:, None] * pr[None, :, :1] + h[:, None] * pr[None, :, 1:]
    # Außen bleibt außen, gleich in welcher Richtung das Profil läuft
    x, y = pr.T
    links = (x * np.roll(y, -1) - y * np.roll(x, -1)).sum() > 0
    return gitter(mat, p, zu=(zu, True), dreh=bool(links), **k)


def kreis(r, n=10):
    w = np.linspace(0, 2 * np.pi, n, endpoint=False)
    return np.stack([np.cos(w) * r, np.sin(w) * r], 1)


def kasten(mat, a, b, fase=0.004):
    """Kasten von Ecke a bis Ecke b mit gebrochenen Kanten"""
    a, b = np.minimum(a, b).astype(float), np.maximum(a, b).astype(float)
    m, h = (a + b) / 2, (b - a) / 2
    f = min(fase, h.min() * 0.45)
    ps, ts, k = [], [], 0
    ecken = {}
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (-1, 1):
                s = np.array([sx, sy, sz])
                for ax in range(3):
                    q = s * (h - f)
                    q[ax] = s[ax] * h[ax]
                    ecken[(sx, sy, sz, ax)] = k
                    ps.append(m + q)
                    k += 1
    e = lambda s, ax: ecken[(*s, ax)]
    vier = []
    for ax in range(3):
        u, v = (ax + 1) % 3, (ax + 2) % 3
        for sg in (-1, 1):
            r = []
            for du, dv in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                s = [0, 0, 0]
                s[ax], s[u], s[v] = sg, du, dv
                r.append(e(s, ax))
            vier.append(r)
        for su in (-1, 1):
            for sv in (-1, 1):
                s0, s1 = [0, 0, 0], [0, 0, 0]
                s0[ax], s1[ax] = -1, 1
                s0[u] = s1[u] = su
                s0[v] = s1[v] = sv
                vier.append([e(s0, u), e(s1, u), e(s1, v), e(s0, v)])
    ts = [t for q in vier for t in ([q[0], q[1], q[2]], [q[0], q[2], q[3]])]
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (-1, 1):
                ts.append([e((sx, sy, sz), i) for i in range(3)])
    p, t = np.array(ps), np.array(ts)
    # Jedes Dreieck nach außen drehen und einzeln stehen lassen: gerade Flächen mit harten Kanten
    n = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    innen = (n * (p[t].mean(1) - m)).sum(1) < 0
    t[innen] = t[innen][:, ::-1]
    n[innen] *= -1
    q = p[t].reshape(-1, 3)
    n = np.repeat(n / np.linalg.norm(n, axis=1)[:, None].clip(1e-12), 3, 0)
    return Part(mat, q, n, np.arange(len(q)).reshape(-1, 3))


def bewegt(teil, m=np.eye(3), v=(0, 0, 0)):
    """Kopie, gedreht mit m und verschoben um v"""
    return Part(
        teil.mat, teil.pos @ np.asarray(m).T + np.asarray(v), teil.nrm @ np.asarray(m).T, teil.tris, col=teil.col
    )


def drehung(y=0, x=0):
    a, b = np.radians(y), np.radians(x)
    ry = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
    rx = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
    return ry @ rx


def rauschen(u, v, seed, n=64):
    """Weiches Rauschen von -1 bis 1, gekachelt nach n"""
    g = np.random.default_rng(seed).uniform(-1, 1, (n, n))
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    a, b = u - i, v - j
    a, b = a * a * (3 - 2 * a), b * b * (3 - 2 * b)
    h = lambda x, y: g[x % n, y % n]
    return (h(i, j) * (1 - a) + h(i + 1, j) * a) * (1 - b) + (h(i, j + 1) * (1 - a) + h(i + 1, j + 1) * a) * b


def mauer(u, v, seed, hoch=0.42, lang=(0.55, 1.05)):
    """Quader in Lagen: Tiefe der Oberfläche, Verdeckung und ein Zufallswert je Stein"""
    r = np.random.default_rng(seed)
    lagen = int(np.ceil(v.max() / hoch)) + 3
    k = np.clip(np.floor(v / hoch).astype(int), 0, lagen - 1)
    fv = v / hoch - k
    tief, ao, zufall = np.zeros_like(u), np.ones_like(u), np.zeros_like(u)
    u0 = u.min()
    for i in range(lagen):
        m = k == i
        if not m.any():
            continue
        kante = np.concatenate([[-r.uniform(0, 1)], r.uniform(*lang, 90)]).cumsum() + u0
        j = np.searchsorted(kante, u[m]) - 1
        a, b = kante[j], kante[j + 1]
        d = np.minimum(np.minimum(u[m] - a, b - u[m]), np.minimum(fv[m], 1 - fv[m]) * hoch)
        fuge = np.clip(d / 0.028, 0, 1)
        fuge = fuge * fuge * (3 - 2 * fuge)
        off, kipp = r.uniform(-0.012, 0.012, 91), r.uniform(-0.02, 0.02, (91, 2))
        tief[m] = off[j] + kipp[j, 0] * (u[m] - a) + kipp[j, 1] * fv[m] * hoch - 0.022 * (1 - fuge)
        ao[m] = 0.45 + 0.55 * fuge
        zufall[m] = r.uniform(0, 1, 91)[j]
    tief += rauschen(u * 3, v * 3, seed + 1) * 0.006 + rauschen(u * 11, v * 11, seed + 2) * 0.0025
    return tief, ao, zufall
