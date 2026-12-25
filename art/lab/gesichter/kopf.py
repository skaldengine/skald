"""Form des alten Mönchs: Mischung aus den Kopfformen von ICT-FaceKit, gealtert, einmal unterteilt, mit Formzielen.
Maße in Zentimetern, Gesicht nach +z, linke Seite des Mönchs bei +x."""

import numpy as np
import scipy.sparse as sp
from scipy.interpolate import LinearNDInterpolator, NearestNDInterpolator
from scipy.spatial import cKDTree

from blick import normals

HAUT = 14062  # Gesicht, Kopf, Hals, Mundhöhle und Augenhöhlen: wird unterteilt
AUGE = {"l": (21451, 23021), "r": (23021, 24591)}
MITTE = {"l": np.array([3.10, 3.695, 7.76]), "r": np.array([-3.10, 3.695, 7.76])}
KUGEL = 1.595


def gewichte():
    """Hager, starke Brauen, Hakennase. Der Rest ist Zufall: Der Kopf gehört niemandem."""
    w = np.zeros(100)
    w[[0, 1, 2, 4]] = -0.3, -0.9, 2.3, -0.8
    w[5:60] += np.random.default_rng(4).normal(0, 0.75, 55)
    return w


def polygons(d):
    """Die Vierecke aus ihren Dreiecken zurückholen: Ort- und UV-Nummern"""
    t, tu, of = d["tris"], d["tuv"], d["of"]
    out, start = [], np.flatnonzero(np.r_[True, of[1:] != of[:-1]])
    for a, b in zip(start, np.r_[start[1:], len(of)]):
        out.append((np.r_[t[a], t[a + 1 : b, 2]], np.r_[tu[a], tu[a + 1 : b, 2]]))
    return out


def subdivide(poly, n, uv):
    """Catmull-Clark. Liefert Matrix neue ← alte Ecken, neue UV, Vierecke (Ort, UV)"""
    edges, faces = {}, []
    for q, _ in poly:
        for i in range(len(q)):
            e = (min(q[i], q[i - 1]), max(q[i], q[i - 1]))
            edges.setdefault(e, [len(edges), []])[1].append(len(faces))
        faces.append(q)
    ne, nf = len(edges), len(faces)
    r, c, w = [], [], []

    def put(row, cols, val):
        r.extend([row] * len(cols))
        c.extend(cols)
        w.extend(val if np.ndim(val) else [val] * len(cols))

    for k, q in enumerate(faces):
        put(n + ne + k, q, 1 / len(q))
    ring, rand = {}, {}
    for (a, b), (k, fs) in edges.items():
        if len(fs) == 2:
            put(n + k, [a, b], 0.25)
            for f in fs:
                put(n + k, faces[f], 0.25 / len(faces[f]))
        else:
            put(n + k, [a, b], 0.5)
            rand.setdefault(a, []).append(b)
            rand.setdefault(b, []).append(a)
        ring.setdefault(a, []).append((b, fs))
        ring.setdefault(b, []).append((a, fs))
    for v in range(n):
        if v in rand and len(rand[v]) == 2:
            put(v, [v] + rand[v], [0.75, 0.125, 0.125])
        elif v in rand or v not in ring:
            put(v, [v], 1.0)
        else:
            m = len(ring[v])
            fs = {f for _, q in ring[v] for f in q}
            put(v, [v], (m - 3) / m + 1 / m)
            put(v, [a for a, _ in ring[v]], 1 / m / m)
            for f in fs:
                put(v, faces[f], 1 / m / len(fs) / len(faces[f]))
    S = sp.csr_matrix((w, (r, c)), (n + ne + nf, n))
    # UV linear teilen, je Kante und Naht eine neue
    nuv, eu, quads = list(uv), {}, []
    for k, (q, u) in enumerate(poly):
        mid = len(nuv)
        nuv.append(uv[u].mean(0))
        hs = []
        for i in range(len(q)):
            e = (min(u[i], u[i - 1]), max(u[i], u[i - 1]))
            if e not in eu:
                eu[e] = len(nuv)
                nuv.append((uv[e[0]] + uv[e[1]]) / 2)
            hs.append((n + edges[(min(q[i], q[i - 1]), max(q[i], q[i - 1]))][0], eu[e]))
        for i in range(len(q)):
            nx = hs[(i + 1) % len(q)]
            quads.append(((q[i], u[i]), nx, (n + ne + k, mid), hs[i]))
    return S, np.array(nuv), np.array(quads)


def bogen(pts, step=0.04):
    """Weicher Bogen (Catmull-Rom) durch die Punkte"""
    p = np.asarray(pts, float)
    p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        t = np.linspace(0, 1, max(2, int(np.linalg.norm(c - b) / step)), endpoint=False)[:, None]
        out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
    return np.vstack(out + [p[-2:-1]])


class Front:
    """Legt Punkte der Vorderansicht (x, y) auf das Gesicht"""

    def __init__(s, p, n):
        m = (n[:, 2] > 0.12) & (p[:, 2] > 1.5)
        s.lin, s.near = (f(p[m, :2], p[m, 2]) for f in (LinearNDInterpolator, NearestNDInterpolator))

    def __call__(s, xy):
        z = s.lin(xy)
        z = np.where(np.isfinite(z), z, s.near(xy))
        return np.c_[xy, z]


def weich(x):
    x = np.clip(x, 0, 1)
    return x * x * (3 - 2 * x)


def glatt(t, n, runden=4):
    """Werte je Ecke mit denen der Nachbarn mitteln"""
    i, j = np.concatenate([t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]]).T
    A = sp.coo_matrix((np.ones(len(i)), (i, j)), (n, n)).tocsr()
    A = ((A + A.T) > 0).astype(float)
    A = sp.diags(1 / np.maximum(A.sum(1).A1, 1)) @ A

    def los(x):
        for _ in range(runden):
            x = 0.4 * x + 0.6 * (A @ x)
        return x

    return los


def altern(p, n, t):
    """Schwerkraft und Jahre: Tränensäcke, Falten von der Nase zum Mund, hohle Schläfen, lange Ohren und Nase"""
    f = Front(p, n)
    off = np.zeros(len(p))
    q = p.copy()

    def linie(pts, amp, breite, schief=(1.0, 1.0)):
        for s, k in zip((1, -1), schief):
            c = f(bogen(np.array(pts) * [s, 1]))
            w = min(15, len(c) // 4 * 2 + 1)
            c[:, 2] = np.convolve(np.pad(c[:, 2], w // 2, "edge"), np.ones(w) / w, "valid")
            d, i = cKDTree(c).query(q)
            along = i / len(c)
            off[:] += amp * k * np.exp(-0.5 * (d / breite) ** 2) * weich(along * 5) * weich((1 - along) * 5)

    linie([(4.75, 3.7), (4.3, 4.3), (3.4, 4.6), (2.5, 4.55)], 0.17, 0.26, (1.15, 0.9))
    linie([(2.1, 2.7), (3.1, 2.3), (4.2, 2.65)], 0.15, 0.26, (0.95, 1.1))
    linie([(1.6, 2.75), (2.1, 2.05), (3.3, 1.6), (4.6, 2.0)], -0.12, 0.17, (1, 1.1))
    linie([(1.45, 0.1), (1.95, -0.9), (2.65, -2.0), (3.1, -3.2), (3.2, -4.3)], -0.21, 0.17, (1.05, 0.9))
    linie([(2.2, 0.3), (3.0, -0.8), (3.7, -2.1), (3.95, -3.4)], 0.17, 0.5)
    linie([(2.8, -4.1), (3.1, -5.2), (3.0, -6.3)], -0.13, 0.2)
    linie([(0.9, 5.7), (2.4, 6.15), (4.4, 5.9)], 0.10, 0.45)
    linie([(0.62, 5.0), (0.62, 5.8), (0.95, 6.7)], -0.06, 0.16, (1.2, 0.8))
    for s in (1, -1):
        for mitte, r, amp in (((5.2 * s, -1.6), 1.4, -0.26), ((6.6 * s, 6.4), 1.5, -0.22), ((5.0 * s, 1.3), 0.9, 0.10)):
            c = f(np.array([mitte]))[0]
            off += amp * np.exp(-0.5 * (np.linalg.norm(q - c, axis=1) / r) ** 2)
    p = p + n * glatt(t, len(p))(off)[:, None]
    # Nase sinkt und wächst
    g = np.exp(-0.5 * (np.linalg.norm(q - [0, 0.3, 13.4], axis=1) / 0.85) ** 2)[:, None]
    p += g * [0, -0.30, 0.02]
    for s in (1, -1):
        g = np.exp(-0.5 * (np.linalg.norm(q - [1.25 * s, -0.75, 11.2], axis=1) / 0.5) ** 2)[:, None]
        p += g * [0.13 * s, 0, 0.05]
    # Ohren werden länger
    k = weich((np.abs(q[:, 0]) - 7.45) / 0.9) * (np.abs(q[:, 1] - 0.4) < 5) * (np.abs(q[:, 2] - 0.4) < 3.5)
    p[:, 1] += k * np.where(q[:, 1] < 1.2, (q[:, 1] - 1.2) * 0.20, (q[:, 1] - 1.2) * 0.06)
    p[:, 0] += k * np.sign(q[:, 0]) * 0.12 * weich((1.5 - q[:, 1]) / 4)
    # Niemand ist symmetrisch
    rng = np.random.default_rng(11)
    w, ph = rng.normal(0, 0.28, (6, 3)), rng.uniform(0, 6.3, (6, 3))
    for a in range(3):
        wave = sum(np.sin(q @ w[k] + ph[k, a]) for k in range(6)) / 6
        p[:, a] += wave * 0.09 * weich((q[:, 2] - 2) / 5)
    return p


def lid_frei(p, d, seite):
    """Lider müssen beim Schließen vor Augapfel und Hornhaut bleiben"""
    c = MITTE[seite]
    q = p + d
    r = q - c
    l = np.linalg.norm(r, axis=1)
    off = np.degrees(np.arccos(np.clip(r[:, 2] / l.clip(1e-6), -1, 1)))
    need = KUGEL + 0.035 + 0.075 * weich((26 - off) / 12)
    m = (np.linalg.norm(p - c, axis=1) < 2.3) & (np.linalg.norm(d, axis=1) > 0.05) & (l < need) & (r[:, 2] > 0)
    out = d.copy()
    out[m] += r[m] * (need[m] / l[m] - 1)[:, None]
    return out
