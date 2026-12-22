"""Einfache Netze: Drehkörper, Rohre, Kugeln, Ringe, Kettenglieder, Kristalle, Tuch"""

import numpy as np

from sdf import st
from skraw import Part


def gitter(n, m, zu=False):
    """Dreiecke eines Gitters n × m, zu = zweite Richtung geschlossen"""
    i = np.arange(n * m).reshape(n, m)
    j = np.roll(i, -1, 1) if zu else i[:, 1:]
    i = i if zu else i[:, :-1]
    a, b, c, d = i[:-1].ravel(), i[1:].ravel(), j[1:].ravel(), j[:-1].ravel()
    return np.concatenate([np.stack([a, b, c], 1), np.stack([a, c, d], 1)])


def richtig(P, N, T):
    """Umlaufsinn nach den Normalen ausrichten"""
    f = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    s = (f * N[T[:, 0]]).sum(1) < 0
    T = T.copy()
    T[s] = T[s][:, ::-1]
    return T[np.linalg.norm(f, axis=1) > 1e-12]


def drehkoerper(prof, n=24, mat="hoehle_eisen", mitte=(0, 0, 0), var=0.5, maske=0.0):
    """prof = [(r, y)…], außen in Laufrichtung links"""
    p = np.array(prof, float)
    a = np.arange(n + 1) * 2 * np.pi / n
    X = np.stack([p[:, None, 0] * np.cos(a), np.repeat(p[:, 1:], n + 1, 1), p[:, None, 0] * np.sin(a)], -1)
    d = np.gradient(p, axis=0)
    nn = np.stack([d[:, 1], -d[:, 0]], 1)
    nn /= np.linalg.norm(nn, axis=1, keepdims=True).clip(1e-9)
    N = np.stack([nn[:, None, 0] * np.cos(a), np.repeat(nn[:, 1:], n + 1, 1), nn[:, None, 0] * np.sin(a)], -1).reshape(
        -1, 3
    )
    X = X.reshape(-1, 3) + np.array(mitte)
    return Part(
        mat,
        X,
        N,
        richtig(X, N, gitter(len(p), n + 1)),
        None,
        np.stack(
            [np.ones(len(X)), np.zeros(len(X)), np.repeat(np.broadcast_to(var, len(p)), n + 1), np.full(len(X), maske)],
            -1,
        ),
    )


def rohr(pts, r, n=8, mat="hoehle_eisen", col=(1, 0, 0.5, 0)):
    p = np.asarray(pts, float)
    r = np.broadcast_to(r, len(p))
    t = np.gradient(p, axis=0)
    t /= np.linalg.norm(t, axis=1, keepdims=True).clip(1e-9)
    u = np.cross(t, [0.13, 0.27, 0.95])
    u /= np.linalg.norm(u, axis=1, keepdims=True).clip(1e-9)
    v = np.cross(t, u)
    a = np.arange(n) * 2 * np.pi / n
    N = u[:, None] * np.cos(a)[None, :, None] + v[:, None] * np.sin(a)[None, :, None]
    X = (p[:, None] + N * r[:, None, None]).reshape(-1, 3)
    N = N.reshape(-1, 3)
    return Part(mat, X, N, richtig(X, N, gitter(len(p), n, True)), None, np.tile(col, (len(X), 1)))


def kugel(c, r, mat, maske=0.0):
    a = np.linspace(np.pi, 0, 6)
    return drehkoerper([(r * np.sin(x), r * np.cos(x)) for x in a], 8, mat, c, 0.5, maske)


def ring(c, R, r, n, m, mat, maske=0.0, achse="y"):
    a, b = np.meshgrid(np.arange(n + 1) * 2 * np.pi / n, np.arange(m + 1) * 2 * np.pi / m, indexing="ij")
    P = np.stack([(R + r * np.cos(b)) * np.cos(a), r * np.sin(b), (R + r * np.cos(b)) * np.sin(a)], -1).reshape(-1, 3)
    N = np.stack([np.cos(b) * np.cos(a), np.sin(b), np.cos(b) * np.sin(a)], -1).reshape(-1, 3)
    if achse == "z":
        P, N = P[:, [0, 2, 1]], N[:, [0, 2, 1]]
    return Part(
        mat, P + np.array(c), N, richtig(P, N, gitter(n + 1, m + 1)), None, np.tile([1, 0, 0.5, maske], (len(P), 1))
    )


def glied(c, L, d, dreh):
    """Kettenglied: gestrecktes Oval, um die y-Achse gedreht"""
    n = 18
    a = np.arange(n + 1) * 2 * np.pi / n
    R = L * 0.29
    p = np.stack(
        [
            np.cos(a) * R,
            np.sin(a) * R + np.sign(np.sin(a)) * (L / 2 - R - d / 2) * np.minimum(np.abs(np.sin(a)) * 4, 1),
            0 * a,
        ],
        1,
    )
    w = np.radians(dreh)
    D = np.array([[np.cos(w), 0, np.sin(w)], [0, 1, 0], [-np.sin(w), 0, np.cos(w)]])
    return rohr(p @ D.T + np.array(c), d, 7, "hoehle_eisen", (0.9, 0, 0.5, 0))


def prisma(c, d, L, R, r):
    """Kristall mit harten Kanten"""
    c = np.array(c, float)
    d = np.array(d, float)
    d /= np.linalg.norm(d)
    u = np.cross(d, [0.3, 0.1, 0.9])
    u /= np.linalg.norm(u)
    v = np.cross(d, u)
    a = np.arange(6) * np.pi / 3 + r.uniform(0, 1)
    w = R * r.uniform(0.75, 1.2, 6)
    k = np.cos(a)[:, None] * u + np.sin(a)[:, None] * v
    A = c + k * w[:, None] * 0.85
    B = c + d * L * r.uniform(0.72, 0.85) + k * w[:, None]
    S = c + d * L + u * R * r.uniform(-0.3, 0.3)
    P, N, T, C = [], [], [], []
    ph = r.uniform(0, 9, 4)
    hell = r.uniform(0.75, 1.05)
    ax = c + d * L * 0.5
    for i in range(6):
        j = (i + 1) % 6
        fl = r.uniform(0.62, 1.05)  # jede Fläche fängt das Licht von innen anders
        for q, zeilen, t0, t1 in (([A[i], A[j], B[j], B[i]], 9, 0, 0.78), ([B[i], B[j], S, S], 4, 0.78, 1)):
            n = np.cross(q[1] - q[0], q[2] - q[0])
            n /= np.linalg.norm(n)
            f = 1 if n @ (np.mean(q[:3], 0) - ax) > 0 else -1
            U, V = np.meshgrid([0, 0.05, 0.3, 0.5, 0.7, 0.95, 1], np.linspace(0, 1, zeilen), indexing="ij")
            X = (q[0] * (1 - U[..., None]) + q[1] * U[..., None]) * (1 - V[..., None]) + (
                q[3] * (1 - U[..., None]) + q[2] * U[..., None]
            ) * V[..., None]
            t = t0 + (t1 - t0) * V
            rand = np.maximum(st(0.10, 0, U), st(0.90, 1, U))
            schleier = np.sin(X @ np.array([31.0, 17, 23]) / L**0.5 + ph[0]) * np.sin(
                X @ np.array([-13.0, 29, 9]) / L**0.5 + ph[1]
            )
            g = (
                hell * fl * (0.98 - 0.80 * st(0.05, 0.75, t) + 0.10 * st(0.86, 1, t))
                + 0.17 * rand
                + 0.13 * np.clip(schleier, -0.6, 1)
            )
            o = len(P)
            P += list(X.reshape(-1, 3))
            N += [n * f] * U.size
            C += [[1, 0, x, 0] for x in np.clip(g, 0.06, 1).ravel()]
            T += list((gitter(*U.shape)[:, ::f] * 1 + o) if True else [])
    P, N, T = np.array(P), np.array(N), np.array(T)
    T = richtig(P, N, T)
    return Part("hoehle_jade", P, N, T, None, C)


def tuch(X, col, mat, da=None):
    """Tuch aus Gitterpunkten (n, m, 3), da = welche Punkte es noch gibt"""
    n, m = X.shape[:2]
    du, dv = np.gradient(X, axis=0), np.gradient(X, axis=1)
    N = np.cross(dv, du)
    N /= np.linalg.norm(N, axis=-1, keepdims=True).clip(1e-9)
    T = gitter(n, m)
    if da is not None:
        T = T[da.ravel()[T].all(1)]
    P, N = X.reshape(-1, 3), N.reshape(-1, 3)
    return Part(mat, P, N, richtig(P, N, T), None, col.reshape(-1, 4))


def zusammen(teile):
    raus = []
    for mat in dict.fromkeys(p.mat for p in teile):
        V = [p for p in teile if p.mat == mat and len(p.tris)]
        o = np.cumsum([0] + [len(p.pos) for p in V])
        raus.append(
            Part(
                mat,
                np.vstack([p.pos for p in V]),
                np.vstack([p.nrm for p in V]),
                np.vstack([p.tris + a for p, a in zip(V, o)]),
                None,
                np.vstack([p.col for p in V]),
            )
        )
    return raus
