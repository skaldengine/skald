"""Füße bleiben in der Welt stehen und setzen kurz vor dem Schlüssel mit einem Schritt um"""

import math

import numpy as np

from .drehung import ry
from .felder import V4
from .kurven import pchip
from .lauf import HZ


def mit(l, f):
    """Fuß dreht frei mit dem Körper: Schleifen, Standbilder und Bewegungen mit frei = true"""
    Y = l.ex(f)
    q = pchip(l.TT, np.concatenate([Y[:-1], Y, Y[1:]]), l.VV, l.t) if l.loop else pchip(l.T, Y, l.vv, l.t)
    yaw = l.out["yaw"]
    return np.array([np.append(ry(yaw[i, 0]) @ q[i, :3], q[i, 3] + yaw[i, 0]) for i in range(l.N)])


def in_welt(l, f):
    """Standort und Drehung eines Fußes in der Welt an jedem Schlüssel; ungenannt bleibt er stehen"""
    Y = l.ex(f)
    mv, yw = l.ex("move"), l.ex("yaw")[:, 0]
    w = np.array([np.append(ry(yw[i]) @ Y[i, :3] + [mv[i, 0], 0, -mv[i, 1]], Y[i, 3] + yw[i]) for i in range(len(l.K))])
    for i in range(1, len(l.K)):
        if f not in l.gegeben[i]:
            w[i] = w[i - 1]
    return w


def vorsprung(l, i, D):
    """Der linke Fuß geht früher los, wenn auch der rechte umsetzt und die Zeit für beide nacheinander reicht"""
    T, K = l.T, l.K
    if T[i] - T[i - 1] > 1.45 * D:
        Yr = K[i][1]["foot_r"]
        Yv = K[i - 1][1]["foot_r"]
        mx = K[i][1]["move"][1] - K[i - 1][1]["move"][1]
        if math.hypot(Yr[0] - Yv[0], Yr[2] - Yv[2] - mx) > 0.16 or abs(Yr[3] - Yv[3]) > 36:
            return min(D, T[i] - T[i - 1] - D)
    return 0.0


def setzen(l, f):
    """Weg eines Fußes, gemessen vom Körper; während er in der Luft ist, geht das Gewicht aufs andere Bein"""
    t, T = l.t, l.T
    w = in_welt(l, f)
    G = np.zeros((l.N, 4))
    last = w[0].copy()
    G[:] = last
    ende = 0.0
    D = l.o["schritt"] / l.c.get("tempo", 1)
    for i in range(1, len(l.K)):
        d = np.linalg.norm((w[i] - last)[[0, 2]])
        dy = abs(w[i, 3] - last[3])
        eben = abs(w[i, 1] - last[1]) < 0.02
        if d < 0.045 and dy < 12 and eben:
            continue
        if d < 0.16 and dy < 36 and eben:  # kleines Nachrutschen
            m = t >= T[i - 1]
            u = np.clip((t - T[i - 1]) / (T[i] - T[i - 1]), 0, 1)[:, None]
            G[m] = (last + (w[i] - last) * (u * u * (3 - 2 * u)))[m]
        else:
            sp = vorsprung(l, i, D) if f == "foot_l" else 0.0
            a = max(T[i - 1] if f in l.gegeben[i - 1] else ende, min(T[i - 1], T[i] - D * 0.8), T[i] - D - 0.03) - sp
            a = max(a, T[i - 1]) if sp else a
            e = max(min(T[i], a + D), a + 0.05)
            u = np.clip((t - a) / (e - a), 0, 1)
            q = u * u * (3 - 2 * u)
            k = t >= a
            xz = np.clip((t - a) / 0.034, 0, 1)
            g = last + (w[i] - last) * xz[:, None]
            g[:, 1] = last[1] + (w[i, 1] - last[1]) * q
            G[k] = g[k]
            sx = -1 if f == "foot_r" else 1
            z = np.sin(np.pi * u) * (u < 1) * (t >= a)
            l.out["hips"][:, 0] += 0.028 * sx * z
            l.out["hips_rot"][:, 2] += 1.6 * sx * z
        last = w[i].copy()
        ende = T[i]
    mv = l.out["move"]
    return np.array([np.append(G[i, :3] - [mv[i, 0], 0, -mv[i, 1]], G[i, 3]) for i in range(l.N)])


def alle_setzen(l):
    ohne_halt = l.frei or l.loop or len(l.K) == 1
    return {f: mit(l, f) if ohne_halt else setzen(l, f) for f in V4}


def anzeige(l, FQ):
    """Wo die Engine den Fuß zeigt: er bleibt stehen, bis sein Ziel zu weit weg ist, dann ein Schritt mit Anheben"""
    mv = l.out["move"]
    W_ = np.array([np.append(FQ[i][:3] + [mv[i, 0], 0, -mv[i, 1]], FQ[i][3]) for i in range(l.N)])
    E = W_.copy()
    if not l.frei:
        st = W_[0].copy()
        fr = st.copy()
        u = 1.0
        for i in range(l.N):
            w = W_[i]
            li = 0
            if u < 1:
                u = min(u + 1 / HZ / l.o["schritt"], 1)
                q = u * u * (3 - 2 * u)
                st = fr + (w - fr) * q
                li = min(math.sin(u * math.pi) * (0.05 + 0.18 * np.linalg.norm((w - fr)[[0, 2]])), 0.16)
            elif math.hypot(st[0] - w[0], st[2] - w[2]) > 0.17 or abs((st[3] - w[3] + 180) % 360 - 180) > 38:
                fr = st.copy()
                u = 0.0
            E[i] = st
            E[i, 1] = w[1] + li
    return np.array([np.append(E[i, :3] - [mv[i, 0], 0, -mv[i, 1]], E[i, 3]) for i in range(l.N)])
