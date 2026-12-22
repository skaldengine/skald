"""Sammelt Formschritte und ruft sie wie eine Abstandsfunktion auf"""

import numpy as np

from sdf import F, V, look
from .feld import _feld


class Form:
    """Schritte sammeln, dann wie eine Abstandsfunktion aufrufen. sp=True spiegelt den Schritt nach −x."""

    def __init__(s, sp=True):
        s.o = []
        s.sp = sp
        s.fest = None

    def _add(s, kind, mode, k, a, tag=0, pts=None, b=None, sp=None):
        z = np.zeros(20, np.float64)
        z[0] = k
        z[1 : 1 + len(a)] = a
        s.o.append((kind, mode, s.sp if sp is None else sp, z, tag, pts, b))
        s.fest = None
        return s

    def ell(s, c, r, k=0.0, R=None, mode=0, tag=0, sp=None):
        R = np.eye(3) if R is None else R
        return s._add(0, mode, k, [*c, *r, *np.asarray(R).ravel()], tag, None, (*c, max(r)), sp)

    def quader(s, c, h, r=0.0, k=0.0, R=None, mode=0, tag=0, sp=None):
        R = np.eye(3) if R is None else R
        return s._add(2, mode, k, [*c, *h, *np.asarray(R).ravel(), r], tag, None, (*c, float(np.linalg.norm(h))), sp)

    def zyl(s, c, d, r, h, e=0.0, k=0.0, mode=0, tag=0, sp=None, kon=0.0):
        return s._add(
            9, mode, k, [*c, r, h, kon, *look(d).ravel(), e], tag, None, (*c, float(np.hypot(r + abs(kon), h))), sp
        )

    def ring(s, c, d, r, t, k=0.0, mode=0, tag=0, sp=None, sq=(1, 1)):
        return s._add(5, mode, k, [*c, r, t, 0, *look(d).ravel(), *sq], tag, None, (*c, (r + t) * max(sq)), sp)

    def ebene(s, c, n, k=0.0, mode=2, tag=0, sp=None):
        n = np.asarray(n, float)
        return s._add(3, mode, k, [*c, *(n / np.linalg.norm(n))], tag, None, None, sp)

    def rumpf(s, prof, off=0.0, p=2.3, k=0.0, mode=0, tag=0):
        return s._add(4, mode, k, [off, p], tag, np.array([[*q, 0] for q in prof], float), None, False)

    def kurve(
        s,
        pts,
        r,
        k=0.0,
        mode=0,
        tag=0,
        sp=None,
        up=None,
        form=2.0,
        flach=1.0,
        rillen=0,
        tief=0.0004,
        glatt=True,
        n=None,
        schuppe=None,
        amp=None,
        breit=None,
        phase=0.0,
    ):
        """Schlauch durch die Punkte. form 2 = rund, 1.2 = Grat; flach drückt in Richtung up; rillen = eingravierte
        Haarlinien; schuppe = (Größe, Höhe); amp/breit = nur Rille/Wulst (mode 3)"""
        P = np.asarray(pts, float)
        r = (
            np.broadcast_to(np.asarray(r, float), len(P))
            if np.ndim(r) == 0 or len(np.atleast_1d(r)) == len(P)
            else np.interp(np.linspace(0, 1, len(P)), np.linspace(0, 1, len(r)), r)
        )
        if glatt and len(P) > 2:
            q = spline(np.c_[P, r], n or min(max(len(P) * 5, 10), 260))
            P, r = q[:, :3], np.maximum(q[:, 3], 1e-5)
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        c = (P.min(0) + P.max(0)) / 2
        R = float((np.linalg.norm(P - c, axis=1) + r).max())
        a = np.zeros(13)
        if up is None and (
            form != 2.0 or flach != 1.0 or rillen or schuppe
        ):  # nach außen zeigt, wohin die bisherige Fläche zeigt
            U = np.stack([s(P + d) - s(P - d) for d in (V(0.003, 0, 0), V(0, 0.003, 0), V(0, 0, 0.003))], 1)
            for _ in range(6):
                U = np.r_[U[:1], (U[:-2] + 2 * U[1:-1] + U[2:]) / 4, U[-1:]]
        else:
            U = np.broadcast_to(np.asarray((0, 0, -1) if up is None else up, float), P.shape)
        a[:8] = [form, flach, 0, 0, 0, tief if rillen else 0.0, rillen, max(r.max(), 1e-5)]
        a[8:11] = [0 if schuppe is None else schuppe[1], phase, 0.01 if schuppe is None else schuppe[0]]
        if amp is not None:
            mode = 3
            a[11:13] = [amp, breit]
            R += breit * 2.5
        return s._add(1, mode, k, a, tag, np.c_[P, r, L, U], (*c, R), sp)

    def rauh(s, amp, f, o=3, seed=0):
        f = np.broadcast_to(np.asarray(f, float), 3)
        return s._add(6, 0, 0, [amp, *f, seed, o])

    def schale(s, t, k=0.0):
        return s._add(7, 0, k, [t])

    def weiter(s, off):
        return s._add(8, 0, 0, [-off])

    def auf(s):
        return s._add(10, 0, 0, [])

    def zu(s, k=0.0, mode=0):
        return s._add(11, mode, k, [])

    def _pack(s):
        if s.fest is None:
            n = len(s.o)
            C = np.zeros((n, 2), np.int64)
            Q = [np.zeros((1, 8))]
            B = np.zeros((n, 4))
            m = 1
            for i, o in enumerate(s.o):
                if o[5] is not None:
                    q = o[5]
                    q = np.c_[q, np.zeros((len(q), 8 - q.shape[1]))]
                    C[i] = m, len(q)
                    Q.append(q)
                    m += len(q)
                if o[6] is not None:
                    B[i] = o[6]
            s.fest = (
                np.array([o[0] for o in s.o], np.int64),
                np.array([o[1] for o in s.o], np.int64),
                np.array([bool(o[2]) for o in s.o]),
                np.array([o[3] for o in s.o]),
                B,
                C,
                np.concatenate(Q),
                np.array([o[4] for o in s.o], np.int32),
            )
        return s.fest

    def __call__(s, p):
        return _feld(np.asarray(p, F), *s._pack())[0]

    def marke(s, p):
        return _feld(np.asarray(p, F), *s._pack())[1]

    def lage(s, p):
        """Längs- und Querlage auf der nächsten Kurve, für Haarlinien in der Textur"""
        return _feld(np.asarray(p, F), *s._pack())[2]

    def stand(s):
        f = Form(s.sp)
        f.o = list(s.o)
        return f

    def treffer(s, o, d, weit=0.4, it=60):
        """Von den Punkten o in Richtung d bis zur Oberfläche"""
        o = np.asarray(o, F).copy()
        d = np.broadcast_to(np.asarray(d, F), o.shape)
        t = np.zeros(len(o), F)
        for _ in range(it):
            t = np.minimum(t + s(o + d * t[:, None]) * 0.8, weit)
        return o + d * t[:, None]

    def von_vorn(s, xy, heb=0.0, z0=-0.5):
        """2D-Punkte (x, y) von vorne auf die Fläche legen"""
        xy = np.asarray(xy, F)
        return s.treffer(np.c_[xy, np.full(len(xy), z0, F)], (0, 0, 1), 1.0) + V(0, 0, -heb)


def spline(P, n):
    """Catmull-Rom durch alle Punkte"""
    p = np.asarray(P, float)
    p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    m = len(p) - 3
    t = np.linspace(0, m, n)
    k = np.minimum(t.astype(int), m - 1)
    u = (t - k)[:, None]
    a, b, c, d = p[k], p[k + 1], p[k + 2], p[k + 3]
    return 0.5 * ((2 * b) + (-a + c) * u + (2 * a - 5 * b + 4 * c - d) * u**2 + (-a + 3 * b - 3 * c + d) * u**3)


def spirale(c, r0, r1, a0, turns, n=24):
    """Schnecke in der Ebene: von r0 außen nach r1 innen, a0 Startwinkel in Grad"""
    t = np.linspace(0, 1, n)
    a = np.radians(a0) + t * turns * 2 * np.pi
    r = r0 + (r1 - r0) * t**0.8
    return np.c_[c[0] + np.cos(a) * r, c[1] + np.sin(a) * r]
