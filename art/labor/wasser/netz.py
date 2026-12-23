"""Bausteine für die Wasserszenen: gerundete Quader in Mengen, Rohre, Drehkörper, Bretter und Gelände. Nur numpy."""

import os, struct, sys

HIER = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HIER, "..", ".."))
import numpy as np
from skraw import Part, write

ZIEL = os.path.join(HIER, "..", "..", "..", "games", "labor")


def schreibe(name, teile):
    write(os.path.normpath(os.path.join(ZIEL, "models", "wasser_" + name + ".skraw")), teile)


def rausche(p, seed=0):
    """Weiches Rauschen −1 bis 1 an Orten p (N,3)"""
    p = np.asarray(p, float)
    i = np.floor(p).astype(np.int64)
    f = p - i
    f = f * f * (3 - 2 * f)
    out = np.zeros(len(p))
    for k in range(8):
        e = np.array([k & 1, k >> 1 & 1, k >> 2])
        q = i + e
        h = (
            q[:, 0] * 73856093 ^ q[:, 1] * 19349663 ^ q[:, 2] * 83492791 ^ (seed * 2654435761 & 0xFFFFFFF)
        ) & 0xFFFFFFFF
        h = (h ^ h >> 13) * 1274126177 & 0xFFFFFFFF
        w = np.prod(np.where(e, f, 1 - f), 1)
        out += w * ((h ^ h >> 16) & 0xFFFF) / 32767.5
    return out - 1


def fbm(p, n=4, seed=0):
    p = np.asarray(p, float)
    return sum(rausche(p * 2.03**k + 7.7 * k, seed + k) * 0.5**k for k in range(n))


def _einheit():
    """Quader aus 3×3 Feldern je Seite: Lage −1, −i, i, 1 je Achse, i = innen"""
    ecken, dreiecke = [], []
    for a in range(3):
        for s in (-1, 1):
            b, c = (a + 1) % 3, (a + 2) % 3
            o = len(ecken)
            for v in range(4):
                for u in range(4):
                    e = [0, 0, 0]
                    e[a], e[b], e[c] = (3 if s > 0 else 0), u, v
                    ecken.append(e)
            for v in range(3):
                for u in range(3):
                    q = [o + v * 4 + u, o + v * 4 + u + 1, o + v * 4 + u + 5, o + v * 4 + u + 4]
                    q = q if s > 0 else q[::-1]
                    dreiecke += [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]
    return np.array(ecken), np.array(dreiecke)


ECKEN, DREIECKE = _einheit()


def quader(mat, mitte, halb, runde=0.02, dreh=None, var=None, ao=None, rauh=0.0, seed=1, maske=None):
    """N Quader auf einmal. mitte, halb (N,3), dreh (N,3,3) oder None, rauh: Dellen in Metern"""
    mitte, halb = np.atleast_2d(mitte).astype(float), np.atleast_2d(halb).astype(float)
    n = len(mitte)
    halb = np.broadcast_to(halb, (n, 3))
    r = np.minimum(np.broadcast_to(runde, (n,)), halb.min(1) * 0.45)[:, None, None]
    innen = halb[:, None, :] - r
    sign = np.where(ECKEN < 2, -1.0, 1.0)[None]
    aussen = ((ECKEN == 0) | (ECKEN == 3))[None]
    richtung = sign * aussen
    # Mitten der Flächen haben die Normale der Fläche, Kanten und Ecken dazwischen
    nrm = richtung / np.linalg.norm(richtung, axis=2, keepdims=True)
    p = sign * innen + nrm * r
    nrm = np.broadcast_to(nrm, p.shape).copy()
    if dreh is not None:
        dreh = np.broadcast_to(dreh, (n, 3, 3))
        p, nrm = np.einsum("nij,nkj->nki", dreh, p), np.einsum("nij,nkj->nki", dreh, nrm)
    p = p + mitte[:, None, :]
    P = p.reshape(-1, 3)
    if rauh:
        P = P + nrm.reshape(-1, 3) * (fbm(P * 3.1, 3, seed) * rauh)[:, None]
    m = len(ECKEN)
    T = (DREIECKE[None] + np.arange(n)[:, None, None] * m).reshape(-1, 3)
    c = np.ones((n * m, 4))
    rng = np.random.default_rng(seed)
    c[:, 1] = 0
    c[:, 2] = np.repeat(rng.random(n) if var is None else np.broadcast_to(var, (n,)), m)
    c[:, 3] = np.repeat(np.zeros(n) if maske is None else np.broadcast_to(maske, (n,)), m)
    if ao is not None:
        c[:, 0] = np.repeat(np.broadcast_to(ao, (n,)), m)
    return Part(mat, P, nrm.reshape(-1, 3), T, col=c)


def drehung(yaw=0, pitch=0, roll=0):
    """Grad. Reihenfolge wie in der Engine: erst rollen, dann nicken, dann gieren"""
    y, p, r = np.radians([yaw, pitch, roll])
    Y = np.array([[np.cos(y), 0, np.sin(y)], [0, 1, 0], [-np.sin(y), 0, np.cos(y)]])
    P = np.array([[1, 0, 0], [0, np.cos(p), -np.sin(p)], [0, np.sin(p), np.cos(p)]])
    R = np.array([[np.cos(r), -np.sin(r), 0], [np.sin(r), np.cos(r), 0], [0, 0, 1]])
    return Y @ P @ R


def wackel(n, grad, seed=0):
    rng = np.random.default_rng(seed)
    return np.array([drehung(*(rng.normal(0, grad, 3))) for _ in range(n)])


def balken(mat, a, b, breit, hoch, runde=0.012, auf=(0, 1, 0), **kw):
    """Balken von a nach b"""
    a, b = np.asarray(a, float), np.asarray(b, float)
    z = b - a
    l = np.linalg.norm(z)
    z = z / l
    auf = np.asarray(auf, float)
    if abs(z @ auf) > 0.98:
        auf = np.array([1.0, 0, 0])
    x = np.cross(auf, z)
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    return quader(mat, (a + b) / 2, [breit / 2, hoch / 2, l / 2], runde, np.stack([x, y, z], 1)[None], **kw)


def rohr(mat, weg, r, seiten=10, zu=True, var=0.5, ao=1.0, rauh=0.0, seed=3):
    """Rohr oder Seil entlang der Punkte weg (N,3). r: Zahl oder je Punkt"""
    weg = np.asarray(weg, float)
    n = len(weg)
    r = np.broadcast_to(r, (n,)).astype(float)
    t = np.gradient(weg, axis=0)
    t /= np.linalg.norm(t, axis=1)[:, None].clip(1e-9)
    x = np.cross(t[0], [0, 1, 0] if abs(t[0][1]) < 0.9 else [1, 0, 0])
    rahmen = []
    for k in range(n):
        x = x - t[k] * (x @ t[k])
        x /= np.linalg.norm(x)
        rahmen.append((x, np.cross(t[k], x)))
    w = np.linspace(0, 2 * np.pi, seiten + 1)
    ring = np.stack([np.cos(w), np.sin(w)], 1)
    P, N = [], []
    for k in range(n):
        d = ring @ np.stack(rahmen[k])
        P.append(weg[k] + d * r[k])
        N.append(d)
    m = seiten + 1
    P, N = np.concatenate(P), np.concatenate(N)
    if rauh:
        P = P + N * (fbm(P * 6, 3, seed) * rauh)[:, None]
    i, j = np.meshgrid(np.arange(n - 1), np.arange(seiten), indexing="ij")
    a = (i * m + j).ravel()
    T = np.concatenate([np.stack([a, a + 1, a + m + 1], 1), np.stack([a, a + m + 1, a + m], 1)])
    if zu:
        for k, s in ((0, -1), (n - 1, 1)):
            o = len(P)
            P = np.concatenate([P, weg[k][None] + ring[:-1] @ np.stack(rahmen[k]) * r[k], weg[k][None]])
            N = np.concatenate([N, np.repeat(t[k][None] * s, seiten + 1, 0)])
            q = np.arange(seiten)
            f = np.stack([o + q, o + (q + 1) % seiten, np.full(seiten, o + seiten)], 1)
            T = np.concatenate([T, f if s > 0 else f[:, ::-1]])
    c = np.tile([ao, 0, var, 0], (len(P), 1))
    return Part(mat, P, N, richtig(P, N, T), col=c)


def richtig(P, N, T):
    """Dreiecke so drehen, dass sie zu ihren Normalen passen"""
    g = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    um = (g * N[T].sum(1)).sum(1) < 0
    T = T.copy()
    T[um] = T[um][:, ::-1]
    return T


def flaeche(mat, P, nu, nv, var=0.5, ao=1.0, maske=0.0, uv=None, beide=False):
    """Gitter P (nu*nv,3), Normalen aus den Nachbarn. beide: auch die Rückseite"""
    G = P.reshape(nu, nv, 3)
    N = np.cross(np.gradient(G, axis=0), np.gradient(G, axis=1)).reshape(-1, 3)
    N /= np.linalg.norm(N, axis=1)[:, None].clip(1e-12)
    i, j = np.meshgrid(np.arange(nu - 1), np.arange(nv - 1), indexing="ij")
    a = (i * nv + j).ravel()
    T = np.concatenate([np.stack([a, a + nv, a + nv + 1], 1), np.stack([a, a + nv + 1, a + 1], 1)])
    T = richtig(P, N, T)
    c = np.zeros((len(P), 4))
    c[:, 0], c[:, 2], c[:, 3] = ao, var, maske
    if beide:
        n = len(P)
        return Part(
            mat,
            np.concatenate([P, P]),
            np.concatenate([N, -N]),
            np.concatenate([T, T[:, ::-1] + n]),
            uv=None if uv is None else np.concatenate([uv, uv]),
            col=np.concatenate([c, c]),
        )
    return Part(mat, P, N, T, uv=uv, col=c)


def hoehenkarte(name, n, ecke, schritt, f):
    """f(X, Z) -> Höhen, Datei für die Physik"""
    x = ecke + np.arange(n) * schritt
    X, Z = np.meshgrid(x, x, indexing="ij")
    H = f(X, Z).astype("<f4")
    p = os.path.normpath(os.path.join(ZIEL, name))
    with open(p, "wb") as d:
        d.write(struct.pack("<4sIff", b"SKHF", n, ecke, schritt) + H.tobytes())
    print(os.path.basename(p), n, "×", n, "Höhen", round(float(H.min()), 2), "bis", round(float(H.max()), 2))
    return H


def boden(mat, f, x, z, maske=None, ao=None):
    """Gelände über den Stützstellen x und z, die nicht gleichmäßig liegen müssen"""
    X, Z = np.meshgrid(x, z, indexing="ij")
    P = np.stack([X, f(X, Z), Z], -1).reshape(-1, 3)
    p = flaeche(mat, P, len(x), len(z))
    p.nrm = p.nrm * np.sign(p.nrm[:, 1:2])
    p.tris = richtig(p.pos, p.nrm, p.tris)
    if maske is not None:
        p.col[:, 1:4] = maske(X, Z).reshape(-1, 3)
    if ao is not None:
        p.col[:, 0] = ao(X, Z).ravel()
    return p
