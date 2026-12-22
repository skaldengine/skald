"""Bildhauerei für den Helden: Formen als Folge von Schritten (Ellipsoid, Kurve, Quader, Rumpf …), weich verschmolzen,
von numba auf wenigen Kernen ausgewertet. Dazu Blech- und Seilbausteine, Verdeckung mit Strahlen und eine schnelle
Vorschau."""

import os

os.environ.setdefault("LAUT", "1")
os.environ.setdefault("NUMBA_NUM_THREADS", "6")
for k in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS"):
    os.environ.setdefault(k, "2")
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
if sys.platform == "win32":
    import ctypes
    from ctypes import wintypes as _w

    _k = ctypes.WinDLL("kernel32")
    _k.GetCurrentProcess.restype = _w.HANDLE
    _k.SetPriorityClass.argtypes = [_w.HANDLE, _w.DWORD]
    _k.SetPriorityClass(_k.GetCurrentProcess(), 0x40)
import numpy as np, numba as nb
from sdf import F, V, ln, st, rot, look, mesh, noise as noise_np

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

_H = np.random.RandomState(815).uniform(-1, 1, 1 << 16).astype(F)


@nb.njit(fastmath=True, inline="always")
def _h(i, j, k):
    return _H[(i * 73856093 ^ j * 19349663 ^ k * 83492791) & 65535]


@nb.njit(fastmath=True)
def vn(x, y, z):
    i = int(np.floor(x))
    j = int(np.floor(y))
    k = int(np.floor(z))
    a = x - i
    b = y - j
    c = z - k
    a = a * a * a * (a * (a * 6 - 15) + 10)
    b = b * b * b * (b * (b * 6 - 15) + 10)
    c = c * c * c * (c * (c * 6 - 15) + 10)
    r = 0.0
    for u in (0, 1):
        for v in (0, 1):
            for w in (0, 1):
                r += _h(i + u, j + v, k + w) * (a if u else 1 - a) * (b if v else 1 - b) * (c if w else 1 - c)
    return r


@nb.njit(fastmath=True)
def fb(x, y, z, o, g):
    r = 0.0
    a = 1.0
    t = 0.0
    for _ in range(o):
        r += a * vn(x, y, z)
        t += a
        a *= g
        x = x * 2.03 + 17.7
        y = y * 2.03 + 9.2
        z = z * 2.03 + 31.1
    return r / t


@nb.njit(parallel=True, fastmath=True)
def _nz(P, f, o, g, s):
    r = np.empty(len(P), np.float32)
    for i in nb.prange(len(P)):
        r[i] = fb(P[i, 0] * f[0] + s * 7.13, P[i, 1] * f[1] + s * 3.7, P[i, 2] * f[2] + s * 5.9, o, g)
    return r


def nz(P, f=1.0, o=3, g=0.5, s=0):
    """Rauschen −1..1, f Wellen je Meter (Zahl oder drei), beliebige Form (…,3)"""
    P = np.asarray(P, F)
    q = P.reshape(-1, 3)
    return _nz(q, np.broadcast_to(np.asarray(f, np.float64), 3).copy(), o, g, s).reshape(P.shape[:-1])


@nb.njit(parallel=True, fastmath=True)
def _wo(P, f, s):
    r = np.empty((len(P), 3), np.float32)
    for n in nb.prange(len(P)):
        x = P[n, 0] * f[0] + s * 7.1
        y = P[n, 1] * f[1] + s * 3.3
        z = P[n, 2] * f[2] + s * 9.7
        i = int(np.floor(x))
        j = int(np.floor(y))
        k = int(np.floor(z))
        a = 9.0
        b = 9.0
        c = 0.0
        for u in range(-1, 2):
            for v in range(-1, 2):
                for w in range(-1, 2):
                    dx = i + u + 0.5 + 0.5 * _h(i + u, j + v, k + w) - x
                    dy = j + v + 0.5 + 0.5 * _h(i + u + 91, j + v, k + w) - y
                    dz = k + w + 0.5 + 0.5 * _h(i + u, j + v + 57, k + w) - z
                    d = np.sqrt(dx * dx + dy * dy + dz * dz)
                    if d < a:
                        b = a
                        a = d
                        c = _h(i + u, j + v, k + w + 33)
                    elif d < b:
                        b = d
        r[n, 0] = a
        r[n, 1] = b
        r[n, 2] = c * 0.5 + 0.5
    return r


def zellen(P, f, s=0):
    P = np.asarray(P, F)
    r = _wo(P.reshape(-1, 3), np.broadcast_to(np.asarray(f, np.float64), 3).copy(), s)
    return [r[:, k].reshape(P.shape[:-1]) for k in range(3)]


# ---------------------------------------------------------------- Auswertung
@nb.njit(fastmath=True, inline="always")
def _smin(a, b, k):
    if k <= 0:
        return min(a, b)
    h = max(k - abs(a - b), 0.0) / k
    return min(a, b) - h * h * k * 0.25


@nb.njit(fastmath=True)
def _schuppe(u, v):
    """Schuppen: u längs, v quer in Schuppengrößen → Höhe 0..1, freies Ende bei großem u"""
    best = 0.0
    j0 = int(np.floor(u))
    for j in (j0 - 1, j0, j0 + 1):
        o = 0.5 * (j & 1)
        i = np.floor(v - o) + 0.5 + o
        dv = v - i
        du = u - j
        r = np.sqrt((dv * 1.12) ** 2 + (du - 0.25) ** 2 * 0.80)
        if r < 0.72 and du > -0.45:
            h = (
                (0.35 + 0.65 * (du + 0.45) / 1.35)
                * min(1.0, (0.72 - r) / 0.13)
                * (1 - 0.22 * np.exp(-((dv / 0.06) ** 2)))
            )
            best = max(best, h)
    return best


@nb.njit(parallel=True, fastmath=True)
def _feld(P, K, M, S, A, B, C, Q, L):
    n = len(P)
    D = np.empty(n, np.float32)
    T = np.zeros(n, np.int32)
    W = np.zeros((n, 2), np.float32)
    no = len(K)
    for i in nb.prange(n):
        px, py, pz = float(P[i, 0]), float(P[i, 1]), float(P[i, 2])
        st_d = np.empty(6)
        st_t = np.empty(6, np.int32)
        sp = 0
        d = 1e3
        tag = 0
        wu = 0.0
        wv = 0.0
        for o in range(no):
            kd = K[o]
            a = A[o]
            md = M[o]
            k = a[0]
            x = abs(px) if S[o] else px
            y = py
            z = pz
            if kd == 10:
                st_d[sp] = d
                st_t[sp] = tag
                sp += 1
                d = 1e3
                tag = 0
                continue
            if kd == 11:
                e = d
                et = tag
                eu = wu
                ev_ = wv
                sp -= 1
                d = st_d[sp]
                tag = st_t[sp]
            elif kd == 6:
                if abs(d) < 0.03:
                    d += a[1] * fb(px * a[2] + a[5] * 7.1, py * a[3], pz * a[4], int(a[6]), 0.5)
                continue
            elif kd == 7:
                d = -_smin(-d, d + a[1], k)
                continue
            elif kd == 8:
                d += a[1]
                continue
            else:
                if B[o, 3] > 0:
                    q = np.sqrt((x - B[o, 0]) ** 2 + (y - B[o, 1]) ** 2 + (z - B[o, 2]) ** 2) - B[o, 3]
                    if md == 0 and q > d + k + 0.0005:
                        continue
                    if md == 1 and -q < d - k - 0.0005:
                        continue
                    if md == 3 and q > 0:
                        continue
                et = L[o]
                e = 1e3
                eu = 0.0
                ev_ = 0.0
                if kd == 0:
                    x -= a[1]
                    y -= a[2]
                    z -= a[3]
                    u = x * a[7] + y * a[10] + z * a[13]
                    v = x * a[8] + y * a[11] + z * a[14]
                    w = x * a[9] + y * a[12] + z * a[15]
                    k0 = np.sqrt((u / a[4]) ** 2 + (v / a[5]) ** 2 + (w / a[6]) ** 2)
                    k1 = np.sqrt((u / a[4] ** 2) ** 2 + (v / a[5] ** 2) ** 2 + (w / a[6] ** 2) ** 2)
                    e = k0 * (k0 - 1) / max(k1, 1e-6) if k0 > 0.05 else -min(a[4], a[5], a[6])
                elif kd == 1:
                    c0 = C[o, 0]
                    c1 = C[o, 1]
                    be = 1e9
                    bs = 0
                    bh = 0.0
                    for s in range(c0, c0 + c1 - 1):
                        ax = Q[s, 0]
                        ay = Q[s, 1]
                        az = Q[s, 2]
                        ux = Q[s + 1, 0] - ax
                        uy = Q[s + 1, 1] - ay
                        uz = Q[s + 1, 2] - az
                        l2 = ux * ux + uy * uy + uz * uz + 1e-12
                        h = ((x - ax) * ux + (y - ay) * uy + (z - az) * uz) / l2
                        h = min(max(h, 0.0), 1.0)
                        g = np.sqrt((x - ax - h * ux) ** 2 + (y - ay - h * uy) ** 2 + (z - az - h * uz) ** 2) - (
                            Q[s, 3] + (Q[s + 1, 3] - Q[s, 3]) * h
                        )
                        if g < be:
                            be = g
                            bs = s
                            bh = h
                    r = Q[bs, 3] + (Q[bs + 1, 3] - Q[bs, 3]) * bh
                    ux = Q[bs + 1, 0] - Q[bs, 0]
                    uy = Q[bs + 1, 1] - Q[bs, 1]
                    uz = Q[bs + 1, 2] - Q[bs, 2]
                    l = np.sqrt(ux * ux + uy * uy + uz * uz) + 1e-9
                    ux /= l
                    uy /= l
                    uz /= l
                    qx = x - Q[bs, 0] - bh * l * ux
                    qy = y - Q[bs, 1] - bh * l * uy
                    qz = z - Q[bs, 2] - bh * l * uz
                    if a[1] == 2.0 and a[2] == 1.0 and a[6] == 0.0 and a[9] == 0.0:
                        e = be
                    else:
                        nx = Q[bs, 5] + (Q[bs + 1, 5] - Q[bs, 5]) * bh
                        ny = Q[bs, 6] + (Q[bs + 1, 6] - Q[bs, 6]) * bh
                        nz_ = Q[bs, 7] + (Q[bs + 1, 7] - Q[bs, 7]) * bh
                        t = nx * ux + ny * uy + nz_ * uz
                        nx -= t * ux
                        ny -= t * uy
                        nz_ -= t * uz
                        t = np.sqrt(nx * nx + ny * ny + nz_ * nz_) + 1e-9
                        nx /= t
                        ny /= t
                        nz_ /= t
                        sx = uy * nz_ - uz * ny
                        sy = uz * nx - ux * nz_
                        sz = ux * ny - uy * nx
                        u = qx * sx + qy * sy + qz * sz
                        v = (qx * nx + qy * ny + qz * nz_) / a[2]
                        w = qx * ux + qy * uy + qz * uz
                        pw = a[1]
                        eu = Q[bs, 4] + bh * l
                        ev_ = u / max(r, 1e-5) + o * 2.7
                        rr = (abs(u) ** pw + abs(v) ** pw) ** (1 / pw) if pw != 2.0 else np.sqrt(u * u + v * v)
                        e = (np.sqrt(rr * rr + w * w) - r) * min(a[2], 1.0)
                        if a[6] != 0.0 and e < 0.006:
                            e += (
                                a[6]
                                * (1 - max(e, 0.0) / 0.006)
                                * min(1.0, r / a[8])
                                * np.cos(u / max(r, 1e-5) * a[7] * 3.14159 + a[10])
                            )
                        if a[9] != 0.0 and e < 0.006:
                            ar = Q[bs, 4] + bh * l
                            e -= (
                                a[9]
                                * (1 - max(e, 0.0) / 0.006)
                                * _schuppe(ar / a[11], np.arctan2(u, v) * r / a[11])
                                * min(1.0, r / a[8])
                            )
                elif kd == 2:
                    x -= a[1]
                    y -= a[2]
                    z -= a[3]
                    u = abs(x * a[7] + y * a[10] + z * a[13]) - a[4] + a[16]
                    v = abs(x * a[8] + y * a[11] + z * a[14]) - a[5] + a[16]
                    w = abs(x * a[9] + y * a[12] + z * a[15]) - a[6] + a[16]
                    e = np.sqrt(max(u, 0.0) ** 2 + max(v, 0.0) ** 2 + max(w, 0.0) ** 2) + min(max(u, v, w), 0.0) - a[16]
                elif kd == 3:
                    e = (x - a[1]) * a[4] + (y - a[2]) * a[5] + (z - a[3]) * a[6]
                elif kd == 4:
                    c0 = C[o, 0]
                    c1 = C[o, 1]
                    h = min(max(y, Q[c0, 0]), Q[c0 + c1 - 1, 0])
                    s = c0
                    while s < c0 + c1 - 2 and Q[s + 1, 0] < h:
                        s += 1
                    t = (h - Q[s, 0]) / (Q[s + 1, 0] - Q[s, 0])
                    u = Q[s, 1] + (Q[s + 1, 1] - Q[s, 1]) * t + a[1]
                    v = Q[s, 2] + (Q[s + 1, 2] - Q[s, 2]) * t + a[1]
                    w = Q[s, 3] + (Q[s + 1, 3] - Q[s, 3]) * t
                    g0 = x / u
                    g1 = (z - w) / v
                    kk = (abs(g0) ** a[2] + abs(g1) ** a[2] + 1e-9) ** (1 / a[2])
                    g = np.sqrt((g0 / u) ** 2 + (g1 / v) ** 2) / max(kk, 1e-4)
                    e = (kk - 1) / max(g, 1e-3) if kk > 0.35 else -min(u, v) * 0.65
                    t = y - h
                    e = np.sqrt(max(e, 0.0) ** 2 + t * t) + min(e, 0.0) if t != 0 else e
                elif kd == 5:
                    x -= a[1]
                    y -= a[2]
                    z -= a[3]
                    u = (x * a[7] + y * a[10] + z * a[13]) / a[16]
                    v = x * a[8] + y * a[11] + z * a[14]
                    w = (x * a[9] + y * a[12] + z * a[15]) / a[17]
                    e = np.sqrt((np.sqrt(u * u + w * w) - a[4]) ** 2 + v * v) - a[5]
                elif kd == 9:
                    x -= a[1]
                    y -= a[2]
                    z -= a[3]
                    u = x * a[7] + y * a[10] + z * a[13]
                    v = x * a[8] + y * a[11] + z * a[14]
                    w = x * a[9] + y * a[12] + z * a[15]
                    g0 = np.sqrt(u * u + w * w) - (a[4] + a[6] * (v / a[5])) + a[16]
                    g1 = abs(v) - a[5] + a[16]
                    e = np.sqrt(max(g0, 0.0) ** 2 + max(g1, 0.0) ** 2) + min(max(g0, g1), 0.0) - a[16]
            if md == 0:
                if e < d:
                    tag = et
                    wu = eu
                    wv = ev_
                d = _smin(d, e, k)
            elif md == 1:
                if -e > d and et >= 0:
                    tag = et
                d = -_smin(-d, e, k)
            elif md == 2:
                d = -_smin(-d, -e, k)
            elif md == 3:
                e = max(e, 0.0)
                d += a[12] * np.exp(-((e / a[13]) ** 2))
        D[i] = d
        T[i] = tag
        W[i, 0] = wu
        W[i, 1] = wv
    return D, T, W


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


def duenner(f, P, N, T, ziel):
    """Netz auf `ziel` Dreiecke ausdünnen, flache Stellen zuerst; Normalen kommen neu aus der Form"""
    sys.path.append(os.path.join(ROOT, "cache", "pylib"))
    import fast_simplification as fs

    if len(T) <= ziel:
        return P, N, T
    m = P.mean(0)
    p, t = fs.simplify(((P - m) * 1000).astype(F), T.astype(np.int32), target_count=int(ziel), agg=7)
    p = p / 1000 + m
    t = t.astype(np.uint32)
    from sdf import grad

    g = grad(f, p.astype(F), 0.00035)
    g /= ln(g)[:, None].clip(1e-9)
    G = normalen(p, t)
    q = (g * G).sum(1) < 0.55
    g[q] = G[q]
    return p.astype(F), g.astype(F), t


# ---------------------------------------------------------------- Strahlen
class Strahl:
    def __init__(s, P, T):
        from embreex import rtcore_scene as rs
        from embreex.mesh_construction import TriangleMesh

        s.sc = rs.EmbreeScene()
        s.P = np.asarray(P, F)
        s.T = np.asarray(T, np.int64)
        s.m = TriangleMesh(s.sc, s.P[s.T])

    def treffer(s, o, d, weit=1e6):
        """Entfernung (weit = nichts) und Dreieck"""
        r = s.sc.run(np.asarray(o, F), np.asarray(d, F), dists=np.full(len(o), weit, F), query="INTERSECT", output=1)
        return r["tfar"], r["primID"], np.stack([1 - r["u"] - r["v"], r["u"], r["v"]], 1)

    def zu(s, o, d, weit):
        return (
            s.sc.run(np.asarray(o, F), np.asarray(d, F), dists=np.full(len(o), weit, F), query="OCCLUDED") >= 0
            if False
            else s.sc.run(np.asarray(o, F), np.asarray(d, F), dists=np.full(len(o), weit, F), query="INTERSECT") >= 0
        )


def kugel(n, seed=0):
    """gleichmäßige Richtungen auf der Halbkugel, kosinusgewichtet (x, y, z=oben)"""
    i = np.arange(n) + 0.5
    r = np.sqrt(i / n)
    a = i * 2.399963 + seed
    return np.stack([r * np.cos(a), r * np.sin(a), np.sqrt(1 - r * r)], 1).astype(F)


def rahmen(N):
    a = np.where(np.abs(N[:, 1:2]) < 0.9, V(0, 1, 0), V(1, 0, 0))
    t = np.cross(a, N)
    t /= ln(t)[:, None].clip(1e-9)
    return t.astype(F), np.cross(N, t).astype(F)


def verdeckung(S, P, N, n=48, weit=0.08, eps=0.0004, seed=1):
    """Anteil freier Strahlen, nahe Treffer zählen voll, ferne kaum. Jede Ecke dreht ihr Muster anders"""
    r = np.random.RandomState(seed)
    out = np.zeros(len(P), F)
    K = kugel(n)
    m = 200000
    for a in range(0, len(P), m):
        p, q = P[a : a + m], N[a : a + m]
        t, b = rahmen(q)
        w = r.uniform(0, 2 * np.pi, len(p))
        c, s = np.cos(w).astype(F), np.sin(w).astype(F)
        acc = np.zeros(len(p), F)
        for k in K:
            d = t * (k[0] * c - k[1] * s)[:, None] + b * (k[0] * s + k[1] * c)[:, None] + q * k[2]
            f = S.treffer(p + q * eps, d, weit)[0]
            acc += np.where(f < weit, (f / weit).clip(0, 1) ** 0.7, 1)
        out[a : a + m] = acc / n
    return out


# ---------------------------------------------------------------- Netzhilfen
def normalen(P, T):
    a = P[T[:, 0]]
    f = np.cross(P[T[:, 1]] - a, P[T[:, 2]] - a)
    n = np.zeros((len(P), 3))
    for k in range(3):
        for x in range(3):
            n[:, x] += np.bincount(T[:, k], f[:, x], len(P))
    return (n / np.linalg.norm(n, axis=1)[:, None].clip(1e-15)).astype(F)


def woelbung(P, N, T, it=4):
    """Krümmung je Ecke in 1/m: positiv = Kante nach außen, negativ = Kehle; it glättet"""
    e = np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]
    d = P[e[:, 1]] - P[e[:, 0]]
    c = -(d * N[e[:, 0]]).sum(1) / (d * d).sum(1).clip(1e-12) * 2
    d2 = -d
    c2 = -(d2 * N[e[:, 1]]).sum(1) / (d * d).sum(1).clip(1e-12) * 2
    i = np.r_[e[:, 0], e[:, 1]]
    w = np.bincount(i, minlength=len(P)).clip(1)
    k = np.bincount(i, np.r_[c, c2], len(P)) / w
    for _ in range(it):
        k = 0.4 * k + 0.6 * (np.bincount(e[:, 0], k[e[:, 1]], len(P)) + np.bincount(e[:, 1], k[e[:, 0]], len(P))) / w
    return k.astype(F)


def saeubern(P, N, T, teil=0.002):
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components

    n = len(P)
    c = connected_components(
        coo_matrix((np.ones(len(T) * 2, np.int8), (np.r_[T[:, 0], T[:, 1]], np.r_[T[:, 1], T[:, 2]])), (n, n)), False
    )[1]
    k = np.bincount(c[T[:, 0]])
    T = T[k[c[T[:, 0]]] >= teil * len(T)]
    i, j = np.unique(T, return_inverse=True)
    return P[i], N[i], j.reshape(-1, 3).astype(np.uint32)


def netz(f, lo, hi, h, teil=0.002):
    P, N, T = saeubern(*mesh(f, lo, hi, h), teil)
    G = normalen(P, T)
    m = (N * G).sum(1) < 0.6
    N[m] = G[m]
    return P, N, T


# ---------------------------------------------------------------- Vorschau
FARBE = np.array(
    [
        (0.40, 0.27, 0.15),
        (0.62, 0.55, 0.42),
        (0.04, 0.035, 0.03),
        (0.30, 0.19, 0.10),
        (0.30, 0.30, 0.32),
        (0.35, 0.24, 0.15),
        (0.75, 0.55, 0.22),
        (0.5, 0.5, 0.5),
    ],
    F,
)


def zeig(P, N, T, datei, kam, ziel, fov=30, B=900, H=900, farbe=None, ao=10, licht=(-0.55, 0.75, -0.6)):
    """Schnelles Bild ohne Grafikkarte: Sonne mit Schatten, Himmel mit Verdeckung, Glanz. farbe je Ecke (N,3)"""
    from PIL import Image

    S = Strahl(P, T)
    k = V(*kam)
    z = V(*ziel) - k
    z /= np.linalg.norm(z)
    x = np.cross(z, V(0, 1, 0))
    x /= np.linalg.norm(x)
    y = np.cross(x, z)
    a, b = np.meshgrid((np.arange(B) + 0.5 - B / 2) / (H / 2), -(np.arange(H) + 0.5 - H / 2) / (H / 2))
    t = np.tan(np.radians(fov / 2))
    d = (z + x * (a.ravel() * t)[:, None] + y * (b.ravel() * t)[:, None]).astype(F)
    d /= ln(d)[:, None]
    f, i, w = S.treffer(np.broadcast_to(k, d.shape), d)
    m = i >= 0
    p = k + d[m] * f[m, None]
    n = (N[T[i[m]]] * w[m][..., None]).sum(1)
    n /= ln(n)[:, None]
    n = np.where(((n * d[m]).sum(1) > 0)[:, None], -n, n)
    c = np.full((len(p), 3), 0.5, F) if farbe is None else (np.asarray(farbe, F)[T[i[m]]] * w[m][..., None]).sum(1)
    l = V(*licht)
    l /= np.linalg.norm(l)
    s = S.treffer(p + n * 0.0006, np.broadcast_to(l, p.shape), 2.0)[0] >= 1.99
    o = verdeckung(S, p, n, ao, 0.12) if ao else 1
    h = l - d[m]
    h /= ln(h)[:, None]
    nl = (n @ l).clip(0, 1)
    fr = V(0.7, 0.2, -0.6)
    fr /= np.linalg.norm(fr)
    g = (
        c
        * (
            (nl * s * 1.5)[:, None] * V(1, 0.93, 0.82)
            + ((0.45 + 0.55 * n[:, 1]) * 0.55 * o)[:, None] * V(0.8, 0.9, 1.1)
            + ((n @ fr).clip(0, 1) * 0.35 * o)[:, None]
        )
        + ((n * h).sum(1).clip(0, 1) ** 38 * s * nl * 0.6)[:, None] * c
    )
    im = np.full((B * H, 3), 0.10, F)
    im[m] = g
    im = (im / (im + 0.55) * 1.35).clip(0, 1) ** (1 / 2.2)
    Image.fromarray((im.reshape(H, B, 3) * 255).astype(np.uint8)).save(datei)


def blatt(namen, datei):
    """Vorschaubilder nebeneinander"""
    from PIL import Image

    B = [Image.open(n) for n in namen]
    c = Image.new("RGB", (sum(b.width for b in B), max(b.height for b in B)))
    x = 0
    for b in B:
        c.paste(b, (x, 0))
        x += b.width
    c.save(datei)
