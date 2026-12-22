"""Gemeinsames für Figuren: Skelett, Rumpf, Hände, Stoffbahnen, Fell, Knochengewichte, paralleler Bau.
Vorne = −z, rechts = +x, oben = +y, Maße einer 1,80-m-Figur."""

import os, time

for k in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS"):
    os.environ[k] = "1"
import numpy as np
from sdf import *
import skraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "cache", "art", "models")


class Rig:
    """Schulterpunkt, Armlängen, Hüftbreite … daraus entstehen alle Knochen."""

    def __init__(s, sh=(0.185, 1.455, 0.02), arm=(0.29, 0.265), hip=0.095, head=1.585, chest=1.26, neck=1.50):
        d = V(0.60, -0.80, 0)
        s.d = d
        s.A = V(*sh)
        s.E = s.A + d * arm[0]
        s.W = s.E + d * arm[1]
        s.inw = V(-0.80, -0.60, 0)
        s.K = s.W + d * 0.09 - s.inw * 0.012
        s.C = s.W + d * 0.088 + s.inw * 0.020
        s.H = V(hip, 0.93, 0)
        s.N = V(hip + 0.005, 0.50, -0.005)
        s.F = V(hip + 0.01, 0.085, 0.02)
        s.T = V(hip + 0.015, 0.03, -0.12)
        s.b = []
        s.i = {}
        add = s.add
        add("hips", None, (0, 0.96, 0))
        add("spine", "hips", (0, 1.08, 0.01))
        add("chest", "spine", (0, chest, 0.02))
        add("neck", "chest", (0, neck, 0.025))
        add("head", "neck", (0, head, 0.01))
        for n, m in (("l", -1), ("r", 1)):
            x = V(m, 1, 1)
            add("clav_" + n, "chest", V(0.03, s.A[1] - 0.015, 0.01) * x)
            add("arm_" + n, "clav_" + n, s.A * x)
            add("fore_" + n, "arm_" + n, s.E * x)
            add("hand_" + n, "fore_" + n, s.W * x)
            add("fingers_" + n, "hand_" + n, s.K * x)
            add("leg_" + n, "hips", s.H * x)
            add("shin_" + n, "leg_" + n, s.N * x)
            add("foot_" + n, "shin_" + n, s.F * x)
            add("toe_" + n, "foot_" + n, s.T * x)
        s.end = {
            "hips": V(0, 0.90, 0),
            "spine": s.p("chest"),
            "chest": s.p("neck") - V(0, 0.02, 0),
            "neck": s.p("head"),
            "head": s.p("head") + V(0, 0.2, 0),
        }
        for n, m in (("l", -1), ("r", 1)):
            x = V(m, 1, 1)
            s.end |= {
                "clav_" + n: s.A * x,
                "arm_" + n: s.E * x,
                "fore_" + n: s.W * x,
                "hand_" + n: s.K * x,
                "fingers_" + n: (s.K + d * 0.05) * x,
                "leg_" + n: s.N * x,
                "shin_" + n: s.F * x,
                "foot_" + n: s.T * x,
                "toe_" + n: (s.T + V(0.005, 0, -0.09)) * x,
            }
        s.sheets = {}

    def add(s, n, parent, pos):
        s.i[n] = len(s.b)
        s.b.append((n, -1 if parent is None else s.i[parent], np.asarray(pos, F)))

    def p(s, n):
        return s.b[s.i[n]][2]

    def sheet(s, name, parent, grid):
        """grid (Spalten, Reihen+1, 3): Knochen an den Knoten der ersten Reihen"""
        c, r = grid.shape[0], grid.shape[1] - 1
        for a in range(c):
            for b in range(r):
                s.add("%s_%d_%d" % (name, a, b), parent if b == 0 else "%s_%d_%d" % (name, a, b - 1), grid[a, b])
        s.sheets[name] = (c, r)

    def bones(s):
        out = []
        for n, p, x in s.b:
            q = x - (s.b[p][2] if p >= 0 else 0)
            out.append(dict(name=n, parent=p, pos=[float(v) for v in q], rot=[0.0, 0.0, 0.0, 1.0]))
        return out

    # ---- Gewichte
    def weights(s, P, names, k=0.07):
        """Nächste Knochen gewinnen, im Abstand k weich gemischt. names: 'arm' meint beide Seiten"""
        full = []
        for n in names:
            full += [n] if n in s.i else [n + "_l", n + "_r"]
        D = np.stack(
            [
                seg(P, s.p(n), s.end[n])[0]
                + (
                    np.where(P[:, 0] * (1 if n.endswith("_r") else -1) < -0.012, 0.5, 0)
                    if n[-2:] in ("_l", "_r") and not n.startswith("clav")
                    else 0
                )
                for n in full
            ],
            1,
        )
        w = np.clip(1 - (D - D.min(1, keepdims=True)) / k, 0, 1) ** 2
        o = np.argsort(-w, 1)[:, :4]
        w = np.take_along_axis(w, o, 1)
        if w.shape[1] < 4:
            w = np.pad(w, ((0, 0), (0, 4 - w.shape[1])))
            o = np.pad(o, ((0, 0), (0, 4 - o.shape[1])))
        ids = np.array([s.i[n] for n in full])
        return ids[o].astype(np.uint8), w / w.sum(1, keepdims=True)

    def sheet_weights(s, name, u, v, closed=False):
        """u, v in 0..1 über die Bahn"""
        c, r = s.sheets[name]
        a = u * (c if closed else c - 1)
        a0 = np.floor(a).astype(int)
        fa = a - a0
        b = np.clip(v * r - 0.5, 0, r - 1)
        b0 = np.floor(b).astype(int)
        fb = b - b0
        a1 = (a0 + 1) % c if closed else np.minimum(a0 + 1, c - 1)
        a0 = a0 % c if closed else np.minimum(a0, c - 1)
        b1 = np.minimum(b0 + 1, r - 1)
        base = s.i[name + "_0_0"]
        J = np.stack([base + a0 * r + b0, base + a1 * r + b0, base + a0 * r + b1, base + a1 * r + b1], 1)
        W = np.stack([(1 - fa) * (1 - fb), fa * (1 - fb), (1 - fa) * fb, fa * fb], 1)
        return J.astype(np.uint8), W.astype(F)

    @staticmethod
    def blend(a, b, t):
        """zwei Gewichtssätze mischen, die vier stärksten behalten"""
        J = np.concatenate([a[0], b[0]], 1).astype(int)
        W = np.concatenate([a[1] * (1 - t)[:, None], b[1] * t[:, None]], 1)
        o = np.argsort(-W, 1)[:, :4]
        W = np.take_along_axis(W, o, 1)
        return np.take_along_axis(J, o, 1).astype(np.uint8), W / W.sum(1, keepdims=True).clip(1e-6)


def mirror(p):
    return np.stack([np.abs(p[:, 0]), p[:, 1], p[:, 2]], 1)


def trunk(prof):
    """Rumpf aus Querschnitten [(y, halbe Breite, halbe Tiefe, Mitte z)…]. Liefert f(p, Aufmaß)"""
    y, rx, rz, cz = [np.array(c, F) for c in zip(*prof)]

    def f(p, off=0.0):
        h = np.clip(p[:, 1], y[0], y[-1])
        a = np.interp(h, y, rx).astype(F) + off
        b = np.interp(h, y, rz).astype(F) + off
        x = p[:, 0] / a
        z = (p[:, 2] - np.interp(h, y, cz).astype(F)) / b
        k = (np.abs(x) ** 2.3 + np.abs(z) ** 2.3 + 1e-9) ** (1 / 2.3)
        g = np.sqrt((x / a) ** 2 + (z / b) ** 2) / np.maximum(k, 1e-4)
        d = np.where(k > 0.35, (k - 1) / np.maximum(g, 1e-3), -np.minimum(a, b) * 0.65)
        o = p[:, 1] - h
        return np.where(o == 0, d, np.sqrt(np.maximum(d, 0) ** 2 + o * o) + np.minimum(d, 0))

    return f


def plate(d, region, t=0.0045, rim=0.0045, w=0.008):
    """Blech auf der Fläche d: Dicke t, begrenzt durch region<0, mit gewulstetem Rand"""
    k = np.exp(-((np.minimum(region, 0) / w) ** 2)) * rim
    return smax(np.maximum(d - t - k, -d - 0.002 - k * 0.4), region, 0.003)


def hand(r, p, fat=1.0, plates=False):
    """Faust um einen Stab entlang z (rechte Seite). Finger umschließen den Punkt r.C"""
    q = p - r.W
    x = q @ r.d
    o = -(q @ r.inw)
    z = q[:, 2]
    L = np.stack([x, o, z], 1)  # x längs, o nach außen
    c = V(0.088, -0.020, 0)
    palm = box(L, (0.047, 0.010, 0), (0.050, 0.0155 * fat, 0.043), 0.0135)
    palm = smin(palm, cone(L, (-0.02, 0, 0), (0.03, 0.006, 0), 0.029, 0.030), 0.02)
    d = palm
    for i, zz in enumerate((-0.0335, -0.0115, 0.0105, 0.0315)):
        s = [1.0, 1.05, 1.0, 0.88][i]
        a = 0.0265 + 0.0015 * (i % 2)
        rr = 0.0105 * s * fat
        P = [
            (0.084, 0.013, zz),
            (c[0] + a * 0.93, c[1] + a * 0.62, zz * 1.03),
            (c[0] + a * 0.80, c[1] - a * 0.80, zz * 1.0),
            (c[0] - a * 0.35, c[1] - a * 1.02, zz * 0.96),
        ]
        f = poly(L, P, [rr * 1.08, rr * 1.02, rr * 0.98, rr * 0.86])
        if plates:
            for k in range(2):
                m = (np.array(P[k]) + np.array(P[k + 1])) / 2
                f = np.minimum(
                    f, box(L, m + np.array([0.002, 0.004 - 0.004 * k, 0]), (0.0135 - 0.004 * k, 0.0125, 0.0095), 0.003)
                )
        d = smin(d, f, 0.005)
    d = smin(
        d,
        poly(
            L,
            [(0.012, 0.0, -0.040), (0.045, -0.012, -0.056), (0.076, -0.036, -0.052), (0.098, -0.045, -0.030)],
            [0.0145 * fat, 0.0125 * fat, 0.0115 * fat, 0.0095 * fat],
        ),
        0.008,
    )
    if plates:
        d = np.minimum(d, box(L, (0.040, 0.030, 0), (0.036, 0.006, 0.041), 0.005) + 0.0015 * np.cos(z * 190))
        d = np.minimum(d, uni(*[ball(L, (0.082, 0.026, zz), 0.0105) for zz in (-0.0335, -0.0115, 0.0105, 0.0315)]))
    return d


def cloth(pos, u_n, v_n, thick, uv_size, seed, hem=None):
    """Stoffbahn als geschlossene, dünne Hülle. pos(u, v) → (N,3); hem(u) kürzt den Saum. Liefert P, N, T, uv, u, v"""
    u_n, v_n = int(u_n / DETAIL**0.7), int(v_n / DETAIL**0.7)
    u, v = np.meshgrid(np.linspace(0, 1, u_n), np.linspace(0, 1, v_n), indexing="ij")
    u = u.ravel()
    v = v.ravel()
    vv = v if hem is None else v * hem(u)
    e = 1e-3
    P = pos(u, vv)
    du = pos(u + e, vv) - pos(u - e, vv)
    dv = pos(u, vv + e) - pos(u, vv - e)
    N = np.cross(du, dv)
    N /= ln(N)[:, None].clip(1e-9)
    N = N.astype(F)
    edge = np.minimum(np.minimum(u, 1 - u) * u_n / 3, (1 - v) * v_n / 3).clip(0, 1) ** 0.5
    t = (thick * 0.5 * (0.25 + 0.75 * edge))[:, None]
    i = np.arange((u_n - 1) * v_n).reshape(u_n - 1, v_n)[:, :-1].ravel()
    q = np.stack([i, i + v_n, i + v_n + 1, i + 1], 1)
    T = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    n = len(P)
    ring = np.concatenate(
        [
            np.arange(0, u_n) * v_n + v_n - 1,
            np.arange(v_n - 2, -1, -1) + (u_n - 1) * v_n,
            np.arange(u_n - 2, -1, -1) * v_n,
            np.arange(1, v_n),
        ]
    )
    a, b = ring[:-1], ring[1:]
    S = np.concatenate([np.stack([a, b + n, b], 1), np.stack([a, a + n, b + n], 1)])
    uv = np.stack([u, vv], 1) * np.asarray(uv_size, F)
    P2 = np.concatenate([P + N * t, P - N * t])
    N2 = np.concatenate([N, -N])
    T2 = np.concatenate([T, T[:, ::-1] + n, S]).astype(np.uint32)
    c = P2[T2]
    m = len(T)
    k = (np.cross(c[:m, 1] - c[:m, 0], c[:m, 2] - c[:m, 0]) * N[T[:, 0]]).sum(1).mean() < 0
    if k:
        T2 = T2[:, ::-1]
    return P2.astype(F), N2, T2, np.concatenate([uv, uv]).astype(F), np.concatenate([u, u]), np.concatenate([vv, vv])


def fur(P, N, D, length, width, seed, segs=5, curl=0.35):
    """Fellbüschel: gebogene, spitz zulaufende dreikantige Strähnen. P Wurzel, N Fläche, D Wuchsrichtung"""
    r = np.random.RandomState(seed)
    n = len(P)
    D = D / ln(D)[:, None]
    L = length * r.uniform(0.6, 1.25, n)
    W = width * r.uniform(0.6, 1.3, n)
    s = np.cross(D, N)
    s /= ln(s)[:, None].clip(1e-6)
    b = np.cross(s, D)
    a = r.uniform(-0.5, 0.5, n)
    s, b = s * np.cos(a)[:, None] + b * np.sin(a)[:, None], b * np.cos(a)[:, None] - s * np.sin(a)[:, None]
    side = r.normal(0, curl, n)
    drop = r.uniform(0.25, 0.6, n)
    pos = []
    nr = []
    uv = []
    for k in range(segs + 1):
        t = k / segs
        c = (
            P
            + D * (L * t)[:, None]
            + s * (L * side * t * t)[:, None]
            + (V(0, -1, 0) * drop[:, None]) * (L * t * t * 0.7)[:, None]
            + N * (W * 0.3)[:, None]
        )
        w = W * (1 - t**1.6) * (0.75 + 0.5 * np.sin(t * 3.1)) + 0.0002
        for j, (x, y) in enumerate(((-1, 0), (0, 0.62), (1, 0))):
            pos.append(c + s * (x * w)[:, None] + b * (y * w)[:, None])
            q = s * x * 0.75 + b * (0.75 if j != 1 else 1)
            nr.append(q / ln(q)[:, None])
            uv.append(np.stack([x * w * 0.5 + r.rand(n) * 0 + np.arange(n) * 0.37 % 1, L * t], 1))
    pos = np.stack(pos, 1).reshape(-1, 3)
    nr = np.stack(nr, 1).reshape(-1, 3)
    uv = np.stack(uv, 1).reshape(-1, 2)
    T = []
    for k in range(segs):
        for j in (0, 1):
            a_ = k * 3 + j
            T += [(a_, a_ + 3, a_ + 4), (a_, a_ + 4, a_ + 1)]
        a_ = k * 3
        T += [(a_ + 2, a_ + 5, a_ + 3), (a_ + 2, a_ + 3, a_)]
    T = (np.array(T)[None] + np.arange(n)[:, None, None] * (segs + 1) * 3).reshape(-1, 3)
    c = pos[T]
    if (np.cross(c[:, 1] - c[:, 0], c[:, 2] - c[:, 0]) * nr[T[:, 0]]).sum() < 0:
        T = T[:, ::-1]
    t = np.tile(np.repeat(np.linspace(0, 1, segs + 1), 3), n)
    root = np.repeat(np.arange(n), (segs + 1) * 3)
    var = r.rand(n)[root]
    return (
        pos.astype(F),
        nr.astype(F),
        T.astype(np.uint32),
        uv.astype(F),
        np.stack([0.35 + 0.65 * t, 0 * t, var, t], 1).astype(F),
        root,
    )


def scatter(P, N, T, count, seed, keep=None):
    """Zufallspunkte gleichmäßig auf einem Netz"""
    r = np.random.RandomState(seed)
    a = P[T[:, 0]]
    ar = ln(np.cross(P[T[:, 1]] - a, P[T[:, 2]] - a))
    ar = ar if keep is None else ar * keep(P[T].mean(1))
    i = r.choice(len(T), count, p=(ar / ar.sum()).astype(np.float64))
    u, v = r.rand(2, count)
    m = u + v > 1
    u[m], v[m] = 1 - u[m], 1 - v[m]
    w = np.stack([1 - u - v, u, v], 1)[..., None].astype(F)
    n = (N[T[i]] * w).sum(1)
    return (P[T[i]] * w).sum(1), n / ln(n)[:, None]


JOBS = {}


def part(fig, mat):
    def d(f):
        JOBS.setdefault(fig, []).append((f.__name__, mat, f))
        return f

    return d


def _run(a):
    # Fertige Teile bleiben im Zwischenspeicher, bis sich ihr Quelltext ändert
    import inspect, hashlib, pickle

    fig, i, force = a
    name, mat, f = JOBS[fig][i]
    t = time.time()
    key = hashlib.md5((inspect.getsource(f) + str(DETAIL)).encode()).hexdigest()
    c = os.path.join(ROOT, "cache", "art", "parts", "%s_%s.pkl" % (fig, name))
    r = None
    if not force and os.path.exists(c):
        with open(c, "rb") as h:
            k, r = pickle.load(h)
            r = r if k == key else None
    if r is None:
        r = f()
        r = r if isinstance(r, list) else [r]
        os.makedirs(os.path.dirname(c), exist_ok=True)
        with open(c, "wb") as h:
            pickle.dump((key, r), h, 5)
    n = sum(len(x.tris) for x in r)
    for x in r:
        x.mat = x.mat or mat
    return name, r, n, time.time() - t


# Rasterweite im Verhältnis zur Angabe im Teil. Kleiner = feiner, kostet quadratisch.
DETAIL = float(os.environ.get("DETAIL", 1.45))


def build(fig, model, rig, force=()):
    import multiprocessing as mp

    J = range(len(JOBS[fig]))
    parts = []
    with mp.Pool(min(11, len(J))) as p:
        for name, r, n, t in p.imap(_run, [(fig, i, JOBS[fig][i][0] in force) for i in J]):
            parts += r
            print("  %-12s %8d Dreiecke %5.1f s" % (name, n, t), flush=True)
    skraw.write(os.path.join(OUT, model + ".skraw"), parts, rig.bones())


def ganz(p, teil=0.01):
    """Wirft lose Krümel weg: Stücke mit weniger als `teil` der Dreiecke"""
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components

    n = len(p.pos)
    T = p.tris
    c = connected_components(
        coo_matrix((np.ones(len(T) * 2, np.int8), (np.r_[T[:, 0], T[:, 1]], np.r_[T[:, 1], T[:, 2]])), (n, n)), False
    )[1]
    k = np.bincount(c[T[:, 0]])
    p.tris = T[k[c[T[:, 0]]] >= teil * len(T)]
    i, j = np.unique(p.tris, return_inverse=True)
    p.tris = j.reshape(-1, 3).astype(np.uint32)
    for a in ("pos", "nrm", "uv", "col", "joints", "weights"):
        setattr(p, a, getattr(p, a)[i])
    return p


def solid(f, lo, hi, h, wts, env=None, col=None, uv=None, mat=None):
    """Fläche → fertiges Teil. wts(P) → (joints, weights); env: weitere Formen für Verdeckung; col(P,N,C) ändert
    Eckfarben"""
    P, N, T = mesh(f, lo, hi, h * DETAIL)
    g = f if env is None else (lambda p: np.minimum(f(p), env(p)))
    C = np.zeros((len(P), 4), F)
    C[:, 0] = occlusion(g, P, N)
    k = max(0.012, 2.5 * h)
    k = ev(f, P - N * k) / k
    C[:, 2] = np.clip(0.42 + 0.30 * noise(P, 9, 2, seed=3), 0, 1) + 1.5 * np.clip(
        k - np.median(k) - 0.08, 0, 0.5
    )  # Kanten heller: dort reibt sich alles ab
    if col is not None:
        col(P, N, C)
    J, W = wts(P)
    return skraw.Part(mat, P, N, T, uv(P) if uv else None, C.clip(0, 1), J, W)
