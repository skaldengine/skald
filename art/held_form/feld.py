"""Wertet eine Folge von Formschritten an vielen Punkten aus"""

import numba as nb
import numpy as np

from .rauschen import fb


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
