"""Bewuchs von Weltenflug: Birken, tote Bäume, Beerensträucher, Schilf, Farn, Efeu für Mauern, Wurzeln an Böschungen,
hohes Gras, Stroh.
Alles aus Röhren und kleinen Blattflächen, ohne Voxel, deshalb in Sekunden fertig.  python art/pflanzen.py [Name …]"""

import os, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import leise
import numpy as np, skraw
from textures import Tile, save, lerp, st, rng01

F = np.float32
V = lambda *a: np.array(a, F)
OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "cache", "art", "models")
nrm = lambda v: v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


class Netz:
    """sammelt gleichartige Teile und macht daraus ein Part"""

    def __init__(s, mat):
        s.mat = mat
        s.P, s.N, s.T, s.U, s.C, s.n = [], [], [], [], [], 0

    def add(s, P, N, T, C, U=None):
        s.P.append(P.astype(F))
        s.N.append(N.astype(F))
        s.T.append(T + s.n)
        s.C.append(np.broadcast_to(C, (len(P), 4)).astype(F))
        s.U.append(np.zeros((len(P), 2), F) if U is None else U.astype(F))
        s.n += len(P)

    def part(s):
        return (
            skraw.Part(
                s.mat,
                np.concatenate(s.P),
                np.concatenate(s.N),
                np.concatenate(s.T),
                np.concatenate(s.U),
                np.concatenate(s.C),
            )
            if s.n
            else None
        )


def rohr(net, Q, R, seg=5, col=(1, 0, 0.5, 0), wind=None, rauh=0.0, rng=None, uv=False):
    """Röhre entlang Q (M,3), Radien R (M)"""
    Q = np.asarray(Q, float)
    M = len(Q)
    d = nrm(np.gradient(Q, axis=0))
    ref = np.where(np.abs(d[:, 1:2]) > 0.9, np.array([[1.0, 0, 0]]), np.array([[0, 1.0, 0]]))
    ref[:] = ref[0]
    a = nrm(np.cross(d, ref))
    b = np.cross(d, a)
    w = np.linspace(0, 2 * np.pi, seg + 1)
    c, s = np.cos(w), np.sin(w)
    N = a[:, None] * c[None, :, None] + b[:, None] * s[None, :, None]
    r = np.asarray(R, float)[:, None] * np.ones(seg + 1)
    if rauh and rng is not None:
        r = r * (
            1
            + rauh * np.interp(np.arange(M)[:, None] * 3.1 + w * 2, np.arange(4 * M + 60), rng.normal(size=4 * M + 60))
        )
    P = Q[:, None] + N * r[..., None]
    i = (np.arange(M - 1)[:, None] * (seg + 1) + np.arange(seg)).ravel()
    T = np.concatenate([np.stack([i, i + 1, i + seg + 2], 1), np.stack([i, i + seg + 2, i + seg + 1], 1)])
    n = np.cross(
        P.reshape(-1, 3)[T[0, 1]] - P.reshape(-1, 3)[T[0, 0]], P.reshape(-1, 3)[T[0, 2]] - P.reshape(-1, 3)[T[0, 0]]
    )
    T = T if n @ N.reshape(-1, 3)[T[0, 0]] > 0 else T[:, ::-1]
    C = np.tile(np.array(col, F), (M * (seg + 1), 1))
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
    if wind is not None:
        C[:, 3] = np.repeat(wind, seg + 1)
    U = (
        np.stack(
            np.broadcast_arrays((w / (2 * np.pi) * max(0.35, 2 * np.pi * np.max(R)))[None], L[:, None]), -1
        ).reshape(-1, 2)
        if uv
        else None
    )
    net.add(P.reshape(-1, 3), N.reshape(-1, 3), T, C, U)


def weg(rng, p, d, L, n, krumm=0.25, zug=(0, 0, 0)):
    """gewundener Pfad ab p in Richtung d; zug = Kraft (Schwerkraft, Licht)"""
    q = [np.array(p, float)]
    d = nrm(np.array(d, float))
    w = rng.normal(size=3) * krumm
    h = L / (n - 1)
    for i in range(n - 1):
        w = 0.7 * w + rng.normal(size=3) * krumm * 0.5
        d = nrm(d + w * h / L * 3 + np.array(zug) * h / L)
        q.append(q[-1] + d * h)
    return np.array(q)


def blatt(net, p, d, up, L, W, seg=3, bogen=0.5, col=(1, 0, 0.5, 0.3), rng=None, form=None):
    """schmales Blatt als Streifen: Wurzel p, Richtung d, Flächennormale up, hängt um bogen"""
    d = nrm(np.array(d, float))
    s = nrm(np.cross(d, up))
    u = np.linspace(0, 1, seg + 1)
    Q = np.array(p) + d * L * u[:, None] + np.array([0, -1.0, 0]) * L * bogen * (u**2)[:, None]
    w = W * (np.sin(np.pi * np.clip(u * 0.92 + 0.08, 0, 1)) ** 0.7 if form is None else form(u))
    t = nrm(np.gradient(Q, axis=0))
    n = nrm(np.cross(s, t))
    n = n * np.sign((n @ np.array(up, float))[:, None] + 1e-6)
    P = np.concatenate([Q - s * w[:, None], Q + s * w[:, None]])
    N = np.concatenate([nrm(n - s * 0.35), nrm(n + s * 0.35)])
    i = np.arange(seg)
    m = seg + 1
    T = np.concatenate([np.stack([i, i + m, i + m + 1], 1), np.stack([i, i + m + 1, i + 1], 1)])
    C = np.tile(np.array(col, F), (2 * m, 1))
    C[:, 3] = col[3] * np.tile(u, 2) + 0.0
    net.add(P, N, T, C)


def kugel(net, c, r, col):
    a = np.array([[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]], float)
    f = np.array([[0, 2, 4], [2, 1, 4], [1, 3, 4], [3, 0, 4], [2, 0, 5], [1, 2, 5], [3, 1, 5], [0, 3, 5]])
    m = np.concatenate([a] + [nrm(a[f[:, i]] + a[f[:, (i + 1) % 3]]) for i in range(3)])
    k = len(f)
    q = np.arange(k)
    A, B, D = 6 + q, 6 + k + q, 6 + 2 * k + q
    T = np.concatenate(
        [
            np.stack([f[:, 0], A, D], 1),
            np.stack([A, f[:, 1], B], 1),
            np.stack([D, B, f[:, 2]], 1),
            np.stack([A, B, D], 1),
        ]
    )
    net.add(np.array(c) + m * r, m, T, col)


# ---------------------------------------------------------------- Bäume
def birke(seed, H, st_=1.0):
    """Kahle Birke: heller Stamm, überhängende feine Zweige, Reif an den Spitzen"""
    r = np.random.RandomState(seed)
    S, A, Z = Netz("birke"), Netz("birkenast"), Netz("birkenzweig")
    staemme = [(V(0, -0.4, 0), nrm(V(r.normal() * 0.06, 1, r.normal() * 0.06)), H, 0.012 * H)]
    if st_ > 1:
        staemme.append((V(0.18, -0.4, 0.10), nrm(V(0.24, 1, 0.13)), H * 0.8, 0.0095 * H))
    for p, d, h, R in staemme:
        q = weg(r, p, d, h + 0.4, 70, 0.10, (0, 0.25, 0))
        t = np.linspace(0, 1, 70)
        rr = R * (1 - t) ** 0.75 + 0.008 + R * 0.8 * np.exp(-t * 30)
        rohr(S, q, rr, 28, (1, 0, 0.5, 0), rauh=0.02, rng=r, uv=True)
        for k in range(int(30 * st_) + 14):
            u = 0.22 + 0.76 * (k + r.rand() * 0.8) / (30 * st_ + 14)
            a = k * 2.4 + r.normal(0, 0.3)
            L = h * (0.34 * (1 - u) ** 0.7 + 0.05) * r.uniform(0.7, 1.15)
            j = min(int(u * 69), 68)
            b = q[j]
            q1 = weg(r, b, (np.cos(a), 1.75 - 0.7 * u + r.normal(0, 0.15), np.sin(a)), L * 1.1, 16, 0.34, (0, -0.85, 0))
            w = np.linspace(0, 1, 16)
            rohr(A, q1, (0.0052 * L + 0.004) * (1 - w) ** 0.8 + 0.0025, 6, (1, 0, 0.5, 0), 0.06 * w)
            for m in range(int(6 + L * 4.5)):
                v = r.uniform(0.18, 1)
                e = q1[min(int(v * 15), 14)]
                a2 = r.uniform(0, 6.28)
                l = r.uniform(0.35, 0.95) * (0.5 + 0.5 * L / (0.3 * h))
                q2 = weg(
                    r,
                    e,
                    (np.cos(a) * 0.7 + np.cos(a2) * 0.7, r.uniform(-0.1, 0.5), np.sin(a) * 0.7 + np.sin(a2) * 0.7),
                    l,
                    8,
                    0.35,
                    (0, -1.6, 0),
                )
                w2 = np.linspace(0, 1, 8)
                rohr(Z, q2, 0.0032 * (1 - w2) + 0.0012, 3, (1, 0.15, r.rand(), 0), 0.10 + 0.22 * w2)
                for g in range(r.randint(3, 7)):
                    v = r.uniform(0.15, 0.95)
                    e = q2[int(v * 7)]
                    a3 = r.uniform(0, 6.28)
                    q3 = weg(
                        r,
                        e,
                        (np.cos(a3), r.uniform(-0.5, 0.3), np.sin(a3)),
                        r.uniform(0.14, 0.42),
                        5,
                        0.3,
                        (0, -2.2, 0),
                    )
                    rohr(
                        Z,
                        q3,
                        np.linspace(0.0016, 0.0007, 5),
                        3,
                        (1, 0.35, r.rand(), 0),
                        0.25 + 0.25 * np.linspace(0, 1, 5),
                    )
    return [S.part(), A.part(), Z.part()]


def totbaum(seed, H):
    """Abgestorbener Baum: gebrochene Spitze, Aststümpfe, lose Rinde"""
    r = np.random.RandomState(seed)
    S, A = Netz("totholz"), Netz("totholz")
    q = weg(r, (0, -0.5, 0), (r.normal() * 0.08, 1, r.normal() * 0.08), H + 0.5, 60, 0.22)
    t = np.linspace(0, 1, 60)
    R = 0.030 * H * (1 - t * 0.62) + 0.10 * np.exp(-t * 22)
    R[-4:] *= [0.8, 0.55, 0.35, 0.08]
    rohr(S, q, R, 40, (1, 0, 0.5, 0), rauh=0.05, rng=r)
    for k in range(5):
        a = k * 1.26 + r.rand()
        w = weg(r, (0, 0.25, 0), (np.cos(a), -0.30, np.sin(a)), 1.1 + r.rand() * 0.5, 14, 0.4, (0, -0.5, 0))
        rohr(S, w, np.linspace(0.13, 0.02, 14), 12, (1, 0, 0.5, 0), rauh=0.06, rng=r)
    for k in range(15):
        u = r.uniform(0.25, 0.95)
        a = k * 2.4 + r.normal(0, 0.4)
        b = q[int(u * 59)]
        L = r.uniform(0.3, 2.3) * (1.15 - u * 0.6)
        n = 12
        w = weg(r, b, (np.cos(a), r.uniform(-0.1, 0.5), np.sin(a)), L, n, 0.5, (0, -0.2, 0))
        rr = (0.018 + 0.016 * L) * (1 - np.linspace(0, 0.75, n))
        rohr(A, w, rr, 8, (1, 0, 0.5, 0), rauh=0.08, rng=r)
        for m in range(r.randint(0, 5)):
            e = w[r.randint(3, n)]
            q2 = weg(r, e, r.normal(size=3) + V(0, 0.2, 0), r.uniform(0.2, 0.8), 7, 0.5)
            rohr(A, q2, np.linspace(0.010, 0.003, 7), 5, (1, 0, 0.6, 0))
    return [S.part(), A.part()]


# ---------------------------------------------------------------- Sträucher und Kraut
def strauch(seed, H, beeren):
    r = np.random.RandomState(seed)
    Z, B, L_ = Netz("twig"), Netz("beere"), Netz("laub")
    for k in range(17):
        a = k * 2.4 + r.normal(0, 0.3)
        L = H * r.uniform(0.65, 1.1)
        q = weg(
            r,
            (np.cos(a) * 0.06, -0.08, np.sin(a) * 0.06),
            (np.cos(a) * 0.62, 1, np.sin(a) * 0.62),
            L,
            14,
            0.35,
            (0, -0.35, 0),
        )
        w = np.linspace(0, 1, 14)
        rohr(Z, q, 0.0075 * H * (1 - w) + 0.003, 6, (1, 0, 0.5, 0), 0.05 * w)
        for m in range(13):
            e = q[r.randint(4, 14)]
            q2 = weg(
                r,
                e,
                r.normal(size=3) + V(np.cos(a) * 0.6, 0.7, np.sin(a) * 0.6),
                r.uniform(0.18, 0.55) * H,
                8,
                0.4,
                (0, -0.4, 0),
            )
            rohr(Z, q2, np.linspace(0.0036, 0.0013, 8), 4, (1, 0, r.rand(), 0), 0.10 + 0.1 * np.linspace(0, 1, 8))
            for g in range(4):
                e2 = q2[r.randint(2, 8)]
                d = nrm(r.normal(size=3) + V(0, 0.3, 0))
                l = r.uniform(0.05, 0.16) * H
                rohr(
                    Z,
                    [e2, e2 + d * l * 0.5, e2 + d * l + V(0, -0.01, 0)],
                    [0.0016, 0.0013, 0.0008],
                    3,
                    (1, 0.1, r.rand(), 0),
                    [0.2, 0.22, 0.25],
                )
                if beeren and r.rand() < 0.55:
                    for _ in range(r.randint(2, 6)):
                        kugel(
                            B, e2 + d * l + r.normal(size=3) * 0.016, r.uniform(0.0065, 0.0095), (1, 0, r.rand(), 0.25)
                        )
                elif r.rand() < 0.20:
                    blatt(
                        L_,
                        e2 + d * l,
                        d + V(0, -0.4, 0),
                        r.normal(size=3),
                        r.uniform(0.03, 0.06),
                        0.012,
                        3,
                        0.5,
                        (1, 0, r.rand(), 0.4),
                    )
    return [x for x in (Z.part(), B.part(), L_.part()) if x]


def schilf(seed):
    """Schilf und Rohrkolben, trocken, 1–1.9 m"""
    r = np.random.RandomState(seed)
    H, B, K = Netz("schilf"), Netz("schilf"), Netz("kolben")
    for k in range(64):
        a = r.uniform(0, 6.28)
        q0 = r.uniform(0, 1) ** 0.6 * 0.62
        p = V(np.cos(a) * q0, -0.25, np.sin(a) * q0)
        h = r.uniform(0.9, 1.95)
        kn = r.rand() < 0.13
        q = weg(r, p, (r.normal() * 0.13, 1, r.normal() * 0.13), h * (0.6 if kn else 1) + 0.25, 9, 0.12)
        w = np.linspace(0, 1, 9)
        if kn:
            d = nrm(r.normal(size=3) * V(1, 0.15, 1) + V(0, -0.35, 0))
            q = np.concatenate([q, q[-1] + d * np.linspace(0.05, h * 0.4, 5)[:, None]])
            w = np.linspace(0, 1, len(q))
        c = r.rand()
        rohr(H, q, 0.0050 * (1 - 0.5 * w), 5, (0.6 + 0.4 * w[-1], 0, c, 0), 0.55 * w * w)
        if not kn and r.rand() < 0.42:
            e, d = q[-1], nrm(q[-1] - q[-3])
            s = np.linspace(0, 1, 9)
            rohr(
                K,
                e - d * 0.20 + d * (s * 0.17)[:, None],
                0.0125 * np.sin(np.pi * np.clip(s * 0.9 + 0.05, 0, 1)) ** 0.35,
                8,
                (1, 0.0, r.rand(), 0),
                np.full(9, 0.55),
            )
        elif not kn:
            for m in range(9):
                blatt(
                    B,
                    q[-1] - V(0, 0.02 * m, 0),
                    r.normal(size=3) * V(1, 0, 1) * 0.4 + V(0.35, 0.7, 0.1),
                    r.normal(size=3),
                    r.uniform(0.08, 0.17),
                    0.0045,
                    3,
                    0.5,
                    (1, 0.1, c, 0.7),
                )
        for m in range(r.randint(1, 5)):
            e = q[r.randint(1, 6)]
            b = r.uniform(0, 6.28)
            blatt(
                B,
                e,
                (np.cos(b) * 0.5, 1, np.sin(b) * 0.5),
                (np.cos(b), 0.4, np.sin(b)),
                r.uniform(0.4, 0.95),
                r.uniform(0.006, 0.012),
                7,
                r.uniform(0.3, 1.1),
                (0.85, 0, r.rand(), 0.6),
                form=lambda u: (1 - u) ** 0.6 * np.minimum(1, u * 8 + 0.4),
            )
    return [H.part(), B.part(), K.part()]


def farn(seed):
    r = np.random.RandomState(seed)
    Z, B = Netz("twig"), Netz("farn")
    for k in range(13):
        a = k * 2.4 + r.normal(0, 0.25)
        L = r.uniform(0.45, 0.8)
        q = weg(r, (0, -0.03, 0), (np.cos(a) * 0.7, 1, np.sin(a) * 0.7), L, 22, 0.10, (0, -1.15, 0))
        w = np.linspace(0, 1, 22)
        rohr(Z, q, 0.0032 * (1 - w) + 0.0008, 4, (1, 0, 0.5, 0), 0.25 * w)
        s = nrm(np.cross(q[10] - q[8], V(0, 1, 0)))
        for j in range(3, 22):
            for m in (-1, 1):
                l = 0.17 * np.sin(np.pi * min(1, (j / 22) ** 0.8 * 0.9 + 0.14)) * r.uniform(0.8, 1.1)
                t = nrm(q[j] - q[j - 1])
                blatt(
                    B,
                    q[j],
                    s * m + t * 0.45 + V(0, r.normal(0, 0.12) - 0.12, 0),
                    np.cross(s, t) * m,
                    l,
                    0.013,
                    5,
                    0.25,
                    (1, 0, 0.4 * r.rand() + 0.3 * (k % 3) / 2, 0.5),
                    form=lambda u: (1 - u) ** 0.8 * (0.62 + 0.38 * np.abs(np.sin(u * 22))),
                )
    return [Z.part(), B.part()]


def gras(seed, n=150, R=0.42, H=0.62):
    """Büschel aus hohem, trockenem Gras, vom Schnee niedergedrückt"""
    r = np.random.RandomState(seed)
    B = Netz("drygrass")
    w0 = r.uniform(0, 6.28)
    for k in range(n):
        a = r.uniform(0, 6.28)
        q = r.uniform(0, 1) ** 0.7 * R
        h = H * r.uniform(0.45, 1.15) * (1 - 0.4 * q / R)
        b = a * 0.3 + w0 * 0.7 + r.normal(0, 0.6)
        blatt(
            B,
            (np.cos(a) * q, -0.04, np.sin(a) * q),
            (np.cos(b) * 0.45, 1, np.sin(b) * 0.45),
            (np.cos(b), 0.3, np.sin(b)),
            h,
            r.uniform(0.0022, 0.0042),
            6,
            r.uniform(0.15, 0.95),
            (0.55, 0, r.rand(), 0.8),
            form=lambda u: (1 - u) ** 0.55,
        )
    return [B.part()]


def stroh(seed):
    r = np.random.RandomState(seed)
    B = Netz("stroh")
    Z = Netz("twig")
    for k in range(620):
        a = r.uniform(0, 6.28)
        q = abs(r.normal()) * 0.42
        b = r.uniform(0, 6.28)
        d = V(np.cos(b), r.normal(0, 0.12), np.sin(b))
        L = r.uniform(0.04, 0.15)
        p = V(np.cos(a) * q, 0.006 + 0.045 * np.exp(-q * q * 6) * r.rand() + 0.004, np.sin(a) * q)
        rohr(B, [p, p + d * L * 0.5 + V(0, 0.004, 0), p + d * L], [0.0011, 0.0011, 0.0008], 3, (0.85, 0, r.rand(), 0))
    for k in range(14):
        a = r.uniform(0, 6.28)
        p = V(np.cos(a), 0.006, np.sin(a)) * V(r.rand(), 1, r.rand())
        rohr(
            Z,
            weg(r, p, r.normal(size=3) * V(1, 0.05, 1), r.uniform(0.08, 0.3), 6, 0.3),
            np.linspace(0.004, 0.0015, 6),
            4,
        )
    return [B.part(), Z.part()]


def nadeln(seed):
    """Was unter Bäumen auf dem Schnee liegt: Nadeln, Zweigstücke, Zapfenschuppen"""
    r = np.random.RandomState(seed)
    N, Z = Netz("nadelstreu"), Netz("twig")
    for k in range(620):
        a = r.uniform(0, 6.28)
        q = abs(r.normal()) * 0.85
        b = r.uniform(0, 6.28)
        L = r.uniform(0.012, 0.026)
        p = V(np.cos(a) * q, 0.003 + r.rand() * 0.004, np.sin(a) * q)
        d = V(np.cos(b), r.normal(0, 0.1), np.sin(b))
        rohr(N, [p, p + d * L], [0.0011, 0.0006], 3, (1, 0, r.rand(), 0))
    for k in range(34):
        a = r.uniform(0, 6.28)
        q = abs(r.normal()) * 0.85
        p = V(np.cos(a) * q, 0.006, np.sin(a) * q)
        rohr(
            Z,
            weg(r, p, r.normal(size=3) * V(1, 0.04, 1), r.uniform(0.05, 0.30), 7, 0.4),
            np.linspace(0.004, 0.0012, 7),
            5,
            (1, 0.1, 0.5, 0),
        )
    return [N.part(), Z.part()]


# ---------------------------------------------------------------- an Mauern und Böschungen
def efeublatt(net, p, n, unten, s, r):
    """fünflappiges Blatt, liegt auf der Fläche mit Normale n, Spitze Richtung unten"""
    n = nrm(np.array(n, float))
    y = nrm(unten - n * (unten @ n))
    x = np.cross(y, n)
    a = (
        np.array(
            [
                (0, 0),
                (0.42, -0.10),
                (0.55, 0.22),
                (0.30, 0.34),
                (0.36, 0.72),
                (0.13, 0.62),
                (0, 1.05),
                (-0.13, 0.62),
                (-0.36, 0.72),
                (-0.30, 0.34),
                (-0.55, 0.22),
                (-0.42, -0.10),
            ]
        )
        * s
    )
    z = np.array([0.10, -0.05, -0.10, 0.06, -0.12, 0.08, -0.16, 0.08, -0.12, 0.06, -0.10, -0.05]) * s * 1.3
    P = p + x * a[:, :1] + y * a[:, 1:] + n * z[:, None]
    m = p + y * 0.30 * s + n * 0.10 * s
    P = np.vstack([P, m])
    k = np.arange(12)
    T = np.stack([k, (k + 1) % 12, np.full(12, 12)], 1)
    if np.cross(P[1] - P[0], P[12] - P[0]) @ n < 0:
        T = T[:, ::-1]
    N = nrm(n + (P - m) * 0.5 / s * 0.6)
    net.add(P, N, T, (1, 0, r.rand(), 0.12))


def efeu(seed, B=1.3, H=3.2, dicht=1.0):
    """Efeu an einer Wand: Rückseite z = 0, wächst ab y = 0 nach oben, vorne +z"""
    r = np.random.RandomState(seed)
    Z, L_ = Netz("ranke"), Netz("efeu")
    K = [
        (V(r.normal() * 0.25 * B, -0.15, 0.015), nrm(V(r.normal() * 0.35, 1, 0)), H * r.uniform(0.6, 1.1), 0.012, 0)
        for _ in range(9)
    ]
    while K:
        p, d, L, R, t = K.pop()
        n = max(int(L / 0.07), 5)
        q = [np.array(p, float)]
        w = 0
        for i in range(n - 1):
            w = 0.82 * w + r.normal() * 0.30
            a = np.arctan2(d[0], d[1]) + w * 0.16
            a = np.clip(a, -1.5, 1.5) if t == 0 else a
            d = V(np.sin(a), np.cos(a), 0)
            q.append(q[-1] + d * L / (n - 1))
            q[-1][2] = 0.010 + 0.018 * np.abs(np.sin(i * 0.9 + p[0] * 9))
        q = np.array(q)
        q = q[np.abs(q[:, 0]) < B * 1.15]
        if len(q) < 4:
            continue
        rohr(Z, q, R * (1 - np.linspace(0, 0.8, len(q))), 5, (0.7, 0, 0.5, 0))
        if t < 2:
            for m in range(int(L * (4.2 if t == 0 else 3))):
                j = r.randint(1, len(q) - 1)
                s = r.choice([-1, 1])
                K.append(
                    (
                        q[j],
                        nrm(V(s * r.uniform(0.5, 1.3), r.uniform(-0.25, 1), 0)),
                        L * r.uniform(0.15, 0.45),
                        R * 0.55,
                        t + 1,
                    )
                )
        for j in range(1, len(q)):
            for m in range(r.poisson((1.1 + 1.0 * t) * dicht)):
                e = q[j] + V(r.normal() * 0.055, r.normal() * 0.055, r.uniform(0.02, 0.09))
                efeublatt(
                    L_,
                    e,
                    V(r.normal() * 0.45, r.uniform(-0.1, 0.75), 1),
                    V(r.normal() * 0.5, -1, 0.25),
                    r.uniform(0.030, 0.075),
                    r,
                )
    return [Z.part(), L_.part()]


def wurzeln(seed, B=1.6, H=1.3):
    """Wurzelwerk, das aus einer Böschung hängt: oben bei y = 0, hängt nach −y, vorne +z"""
    r = np.random.RandomState(seed)
    Z = Netz("wurzel")
    G = Netz("drygrass")
    for k in range(34):
        x = r.uniform(-B, B)
        L = H * r.uniform(0.35, 1.1)
        q = weg(
            r, (x, r.uniform(-0.05, 0.12), -0.25), (r.normal() * 0.6, -0.15, 1), L + 0.3, 18, 0.55, (0, -2.6, -0.35)
        )
        R = r.uniform(0.006, 0.024)
        rohr(Z, q, R * (1 - np.linspace(0, 0.85, 18)), 7, (1, 0, r.rand(), 0), rauh=0.10, rng=r)
        for m in range(r.randint(2, 7)):
            e = q[r.randint(5, 17)]
            rohr(
                Z,
                weg(
                    r, e, r.normal(size=3) * V(1, 0.3, 0.6) + V(0, -0.6, 0.2), r.uniform(0.1, 0.5), 8, 0.5, (0, -1.6, 0)
                ),
                np.linspace(R * 0.4, 0.0012, 8),
                4,
                (1, 0, r.rand(), 0),
                0.15 * np.linspace(0, 1, 8),
            )
    for k in range(230):
        x = r.uniform(-B, B)
        b = r.normal(0, 0.8)
        blatt(
            G,
            (x, r.uniform(-0.02, 0.06), r.uniform(-0.25, 0.05)),
            (np.sin(b) * 0.4, r.uniform(-0.1, 0.8), 1),
            (0, 1, 0.3),
            r.uniform(0.14, 0.42),
            0.003,
            6,
            r.uniform(0.7, 1.7),
            (0.7, 0, r.rand(), 0.7),
            form=lambda u: (1 - u) ** 0.55,
        )
    return [Z.part(), G.part()]


# ---------------------------------------------------------------- Texturen
def t_birke():
    T = Tile(2048, 41)
    u, v = T.warp(4, 0.02)
    n = T.fbm((6, 40), 5, 0.6, 1)
    f = T.fbm((5, 160), 4, 0.6, 2)
    f1, f2, c = T.worley(10, 60, seed=3, u=u, v=v)
    strich = st(0.44, 0.30, f1) * (c > 0.52)
    g1, g2, d = T.worley(4, 9, seed=5, u=u, v=v)
    narbe = st(0.42, 0.18, g1 + 0.16 * T.fbm(20, 4, seed=7)) * (d > 0.62)
    pap = st(0.20, 0.46, T.fbm((4, 26), 5, 0.55, 9))
    h = rng01(0.4 * n + 0.2 * f - 0.5 * strich - 0.9 * narbe + 0.35 * pap)
    col = lerp((0.50, 0.47, 0.42), (0.80, 0.78, 0.73), rng01(n + 0.5 * f))
    col = lerp(col, (0.62, 0.42, 0.29), pap * 0.45)
    col = lerp(col, (0.075, 0.060, 0.050), np.clip(strich * 0.9 + narbe * 0.95, 0, 1))
    gr = st(0.15, 0.55, T.fbm(5, 6, 0.6, 11))
    col = lerp(col, (0.24, 0.27, 0.19), gr * 0.35)
    save("birke", T, col, h, np.clip(0.62 + 0.2 * narbe - 0.1 * pap, 0, 1), size=0.7, depth=0.010)


def t_blatt():
    """Blattwerk ohne feste Farbe: Adern und Flecken, Farbe kommt aus dem Material"""
    T = Tile(1024, 43)
    f1, f2, c = T.worley(26, seed=1)
    ad = st(0.10, 0.0, f2 - f1)
    n = T.fbm(8, 6, 0.6, 2)
    h = rng01(0.5 * n - 0.5 * ad + 0.2 * c)
    col = lerp((0.30, 0.36, 0.16), (0.62, 0.66, 0.34), rng01(n + 0.4 * c))
    col = lerp(col, (0.50, 0.28, 0.12), st(0.18, 0.42, T.fbm(5, 5, 0.6, 4)) * 0.8)
    col = lerp(col, col * 1.4 + 0.02, ad * 0.5)
    save("laubwerk", T, col, h, 0.42 + 0.25 * rng01(n), size=0.3, depth=0.002)


TEX = dict(birke=t_birke, laubwerk=t_blatt)
J = dict(
    birke0=lambda: birke(3, 10.5),
    birke1=lambda: birke(8, 8.2, 1.5),
    birke2=lambda: birke(12, 6.0),
    totbaum0=lambda: totbaum(4, 6.8),
    totbaum1=lambda: totbaum(9, 4.6),
    strauch0=lambda: strauch(1, 1.15, True),
    strauch1=lambda: strauch(5, 1.45, False),
    strauch2=lambda: strauch(9, 0.85, True),
    schilf0=lambda: schilf(1),
    schilf1=lambda: schilf(2),
    farn0=lambda: farn(2),
    farn1=lambda: farn(7),
    halme0=lambda: gras(1),
    halme1=lambda: gras(2, 110, 0.34, 0.78),
    stroh0=lambda: stroh(1),
    nadeln0=lambda: nadeln(1),
    nadeln1=lambda: nadeln(4),
    efeu0=lambda: efeu(1),
    efeu1=lambda: efeu(6, 0.9, 4.6, 0.85),
    efeu2=lambda: efeu(11, 1.9, 2.1),
    wurzel0=lambda: wurzeln(1),
    wurzel1=lambda: wurzeln(4, 1.1, 0.9),
)
if __name__ == "__main__":
    A = sys.argv[1:] or list(TEX) + list(J)
    for a in A:
        t = time.time()
        if a in TEX and not (a in J):
            TEX[a]()
        else:
            skraw.write(os.path.join(OUT, a + ".skraw"), J[a]())
        print("  ", a, "%.1f s" % (time.time() - t), flush=True)
