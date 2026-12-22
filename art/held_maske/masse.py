"""Maße am Kopf, Kurzformen in Zentimetern und der Lockenkranz"""

import numpy as np

from sdf import V, st

M0 = 1.665


def c(x, y, f):
    return V(x / 100, M0 + y / 100, -f / 100)


def cs(*p):
    return np.array([c(*q) for q in p])


def werkzeug(S, M):
    """Kurzformen in Zentimetern um den Nullpunkt M"""
    P = lambda x, y, f: V(M[0] + x / 100, M[1] + y / 100, M[2] - f / 100)

    def E(x, y, f, a, b, d, k=0.0, R=None, **kw):
        S.ell(P(x, y, f), (a / 100, b / 100, d / 100), k / 100, R, **kw)

    def K(p, r, k=0.0, **kw):
        S.kurve(np.array([P(*q) for q in p]), np.asarray(r) / 100, k / 100, **kw)

    def haft(p, heb=0.0, z=(0, -0.5, 0), glatt=0):
        """Punkte strahlenförmig von außen auf die bisherige Fläche legen, dann um heb anheben"""
        p = np.asarray(p, float)
        z = np.asarray(z, float)
        d = p - z
        d /= np.linalg.norm(d, axis=1)[:, None]
        o = z + d * 22
        w = np.array([P(*q) for q in o])
        r = (haft.basis or S).treffer(w, -d * V(1, 1, -1), 0.3)
        q = (r - V(*M)) * V(100, 100, -100)
        t = np.linalg.norm(q - z, axis=1)
        for _ in range(glatt):
            t = np.r_[t[:1], (t[:-2] + 2 * t[1:-1] + t[2:]) / 4, t[-1:]]
        q = z + d * t[:, None]
        return q + d * np.broadcast_to(np.asarray(heb, float), len(p))[:, None]

    haft.basis = None
    return P, E, K, haft


def maehne(
    S,
    K,
    haft,
    rand,
    lagen,
    seed,
    n=17,
    r=0.62,
    lang=5.6,
    tag=3,
    z=(0, -0.5, 0),
    abfall=0.62,
    neigung=1.0,
    bart=1.0,
    bis=90,
):
    """Lockenkranz: rand(a) = Punkt am Gesichtsrand für den Winkel a (−90 unten … 90 oben), flache Locken laufen
    strahlenförmig nach außen und rollen sich am Ende"""
    g = np.random.RandomState(seed)
    haft.basis = S.stand()
    for lage in range(lagen - 1, -1, -1):
        for i in range(n):
            a = -90 + 180 * (i + 0.5 * (lage % 2) + g.uniform(-0.12, 0.12)) / (n - 0.5)
            if a > bis:
                continue
            b = rand(a)
            d = np.array([np.cos(np.radians(a)), np.sin(np.radians(a))])
            q = np.array([-d[1], d[0]]) * (1 if a > -30 else -1) * neigung
            L = lang * g.uniform(0.75, 1.2) * (1 - 0.10 * lage)
            k = np.linspace(0, 1, 9)
            w = np.sin(k * np.pi * 1.15) * -0.10 * L + k**2.2 * L * g.uniform(0.35, 0.62)
            s = -0.35 + 1.45 * lage + k * L * 0.80
            W = np.c_[b[0] + d[0] * s + q[0] * w, b[1] + d[1] * s + q[1] * w]
            W[:, 0] = np.maximum(W[:, 0], 0.03 * i)
            R = r * np.array([0.45, 0.85, 1.0, 1.0, 0.92, 0.76, 0.54, 0.30, 0.04]) * g.uniform(0.85, 1.2)
            H = haft(
                np.c_[W, b[2] - abfall * s - 0.075 * s * s],
                0.10 + 0.24 * (lagen - 1 - lage) + 0.30 * np.sin(np.pi * k) + k**2 * g.uniform(-0.1, 0.75),
                z,
                3,
            )
            m = bart * st(-22, -58, a)
            H = (
                H * (1 - m)
                + m
                * np.c_[
                    W[:, 0] * (1 - 0.25 * k),
                    b[1] - 0.2 - k * L * 1.05 - 0.9 * lage * 0.5,
                    b[2] - 0.5 * lage + 0.35 + 1.1 * np.sin(k * 2.6) * L * 0.16 - 0.9 * k * k,
                ]
            )
            K(H, R, 0.05, form=1.45, flach=0.62, rillen=2, tief=0.00055, tag=tag, phase=g.rand() * 6)
    haft.basis = None
