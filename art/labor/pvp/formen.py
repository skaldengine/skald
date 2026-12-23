"""Formen für Waffen: gedreht, gestanzt mit gebrochenen Kanten, gezogen. Lauf nach −z, oben y, rechts x"""

import numpy as np

from bauklotz import Bau

F = np.float32


def farbe(n, kante=0.0, var=0.45):
    c = np.zeros((n, 4), F)
    c[:, 0], c[:, 1], c[:, 2] = 1, kante, var
    return c


def ohren(p):
    """Dreiecke eines einfachen Vielecks (n, 2), gegen den Uhrzeiger"""
    i, t = list(range(len(p))), []
    kreuz = lambda a, b, c: (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    while len(i) > 3:
        gut = False
        for k in range(len(i)):
            a, b, c = i[k - 1], i[k], i[(k + 1) % len(i)]
            if kreuz(p[a], p[b], p[c]) <= 1e-14:
                continue
            innen = [
                j for j in i if j not in (a, b, c)
                and kreuz(p[a], p[b], p[j]) >= 0 and kreuz(p[b], p[c], p[j]) >= 0 and kreuz(p[c], p[a], p[j]) >= 0
            ]  # fmt: skip
            if not innen:
                t.append((a, b, c))
                i.pop(k)
                gut = True
                break
        if not gut:
            i.pop(0)
    t.append(tuple(i))
    return np.array(t)


def flaeche(p):
    return 0.5 * np.sum(p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1])


def rund(p, r, n=5):
    """Ecken eines Vielecks abrunden. r: eine Zahl oder je Ecke eine"""
    p = np.asarray(p, float)
    r = np.broadcast_to(r, len(p))
    out = []
    for k in range(len(p)):
        a, b, c = p[k - 1], p[k], p[(k + 1) % len(p)]
        u, v = a - b, c - b
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        d = min(r[k], lu * 0.45, lv * 0.45)
        if d < 1e-5:
            out.append(b)
            continue
        q0, q1 = b + u / lu * d, b + v / lv * d
        for t in np.linspace(0, 1, n):
            out.append((1 - t) ** 2 * q0 + 2 * t * (1 - t) * b + t * t * q1)
    return np.array(out)


class Waffe(Bau):
    def dreh(s, stoff, profil, um=(0, 0), n=28, var=0.45, R=None, zu=None):
        """profil: (z, Radius) von hinten nach vorn. um: Lage der Achse (x, y)"""
        q = np.asarray(profil, float)
        d = np.diff(q, axis=0)
        nr = np.stack([d[:, 1], -d[:, 0]], 1)
        nr /= np.linalg.norm(nr, axis=1, keepdims=True).clip(1e-9)
        w = np.linspace(0, 2 * np.pi, n + 1)
        P, N, T = [], [], []
        for k in range(len(d)):
            for e in (0, 1):
                m = nr[k]
                j = k + (1 if e else -1)
                if 0 <= j < len(d) and nr[j] @ m > 0.82:
                    m = nr[j] + m
                    m = m / np.linalg.norm(m)
                z, r = q[k + e]
                P.append(np.stack([np.cos(w) * r + um[0], np.sin(w) * r + um[1], np.full(n + 1, z)], 1))
                N.append(np.stack([np.cos(w) * m[1], np.sin(w) * m[1], np.full(n + 1, m[0])], 1))
            o = k * 2 * (n + 1)
            i = np.arange(n) + o
            T += [np.stack([i, i + 1, i + n + 2], 1), np.stack([i, i + n + 2, i + n + 1], 1)]
        P, N, T = np.concatenate(P), np.concatenate(N), np.concatenate(T)
        # d läuft nach −z: nach außen zeigt, was sich von der Achse entfernt
        aus = (N[:, 0] * (P[:, 0] - um[0]) + N[:, 1] * (P[:, 1] - um[1])).sum() < 0
        N = -N if aus else N
        s._dazu(stoff, P, N, T, var, R, zu)

    def _dazu(s, stoff, P, N, T, var=0.45, R=None, zu=None, uv=None, kante=0.0):
        m = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
        falsch = (m * N[T].mean(1)).sum(1) < 0
        T = T.copy()
        T[falsch] = T[falsch][:, ::-1]
        T = T[np.linalg.norm(m, axis=1) > 1e-12]
        if R is not None:
            P, N = P @ np.asarray(R).T, N @ np.asarray(R).T
        if zu is not None:
            P = P + zu
        s.netz(stoff, P, N, T, farbe(len(P), kante, var), uv)

    def stanze(s, stoff, umriss, x0, x1, fase=0.0012, var=0.45, R=None, zu=None):
        """Vieleck aus (z, y) auf die Dicke x0 bis x1, Kanten gebrochen"""
        p = np.asarray(umriss, float)
        if flaeche(p) < 0:
            p = p[::-1]
        d = np.roll(p, -1, 0) - p
        n = np.stack([d[:, 1], -d[:, 0]], 1)
        n /= np.linalg.norm(n, axis=1, keepdims=True).clip(1e-12)
        m = n + np.roll(n, 1, 0)
        m /= np.maximum((m * n).sum(1, keepdims=True), 0.35)
        f = min(fase, abs(x1 - x0) * 0.4)
        innen = p - m * f
        t = ohren(p)
        P, N, T, o = [], [], [], 0

        def her(q, x, nn, tt):
            nonlocal o
            P.append(np.stack([np.full(len(q), x) if np.isscalar(x) else x, q[:, 1], q[:, 0]], 1))
            N.append(np.stack([nn[:, 0], nn[:, 2], nn[:, 1]], 1))
            T.append(tt + o)
            o += len(q)

        k = len(p)
        i = np.arange(k)
        j = (i + 1) % k
        for x, v in ((x0, -1), (x1, 1)):
            her(innen, x, np.tile([v, 0.0, 0.0], (k, 1)), t)
        weich = (n * np.roll(n, 1, 0)).sum(1) > 0.75
        for a, b, xa, xb, v in ((p, p, x0 + f, x1 - f, 0), (innen, p, x0, x0 + f, -1), (p, innen, x1 - f, x1, 1)):
            for e in range(k):
                q = np.array([a[e], a[j[e]], b[j[e]], b[e]])
                n0 = (n[e] + n[e - 1]) if weich[e] else n[e]
                n1 = (n[e] + n[j[e]]) if weich[j[e]] else n[e]
                nn = np.array([[0, *n0], [0, *n1], [0, *n1], [0, *n0]], float)
                nn /= np.linalg.norm(nn, axis=1, keepdims=True)
                nn[:, 0] = v
                nn /= np.linalg.norm(nn, axis=1, keepdims=True)
                her(q, np.array([xa, xa, xb, xb]), nn, np.array([[0, 1, 2], [0, 2, 3]]))
        s._dazu(stoff, np.concatenate(P), np.concatenate(N), np.concatenate(T), var, R, zu)

    def zug(s, stoff, schnitte, n=36, var=0.45, R=None, zu=None):
        """Schnitte (z, y, halb breit, halb hoch, Potenz): Schäfte und Griffe. Weich dazwischen"""
        q = np.asarray(schnitte, float)
        u = np.linspace(0, len(q) - 1, (len(q) - 1) * 6 + 1)
        i = np.clip(u.astype(int), 0, len(q) - 2)
        t = (u - i)[:, None]
        m = np.gradient(q, axis=0)
        h = t * t * (3 - 2 * t)
        f = (1 - h) * q[i] + h * q[i + 1] + (t**3 - 2 * t * t + t) * m[i] + (t**3 - t * t) * m[i + 1]
        w = np.linspace(0, 2 * np.pi, n + 1)
        c, si = np.cos(w), np.sin(w)
        P = []
        for z, y, b, hh, e in f:
            k = 2 / e
            P.append(
                np.stack(
                    [np.sign(c) * np.abs(c) ** k * b, y + np.sign(si) * np.abs(si) ** k * hh, np.full(n + 1, z)], 1
                )
            )
        P = np.array(P)
        dz, dw = np.gradient(P, axis=0), np.gradient(P, axis=1)
        dw[:, 0] = dw[:, -1] = P[:, 1] - P[:, -2]
        N = np.cross(dz, dw)
        N /= np.linalg.norm(N, axis=2, keepdims=True).clip(1e-12)
        mitte = P.mean(1, keepdims=True)
        if ((P - mitte) * N).sum() < 0:
            N = -N
        a, b = P.shape[:2]
        g = (np.arange(a - 1)[:, None] * b + np.arange(b - 1)).ravel()
        T = np.concatenate([np.stack([g, g + 1, g + b + 1], 1), np.stack([g, g + b + 1, g + b], 1)])
        s._dazu(stoff, P.reshape(-1, 3), N.reshape(-1, 3), T, var, R, zu)
        for e, v in ((0, 1.0), (-1, -1.0)):
            r = np.concatenate([P[e], mitte[e]])
            nn = np.tile([0, 0, v * np.sign(f[0, 0] - f[-1, 0])], (len(r), 1))
            T = np.stack([np.arange(b - 1), np.arange(b - 1) + 1, np.full(b - 1, b)], 1)
            s._dazu(stoff, r, nn, T, var, R, zu)

    def band(s, stoff, pfad, breit, dick, fase=0.0008, var=0.45):
        """Blechstreifen in der Ebene x = 0 entlang (z, y): Abzugsbügel"""
        p = np.asarray(pfad, float)
        d = np.gradient(p, axis=0)
        d /= np.linalg.norm(d, axis=1, keepdims=True)
        n = np.stack([-d[:, 1], d[:, 0]], 1) * dick / 2
        s.stanze(stoff, np.concatenate([p + n, (p - n)[::-1]]), -breit / 2, breit / 2, fase, var)

    def wickel(s, stoff, z0, z1, um, r, gang=0.017, dick=0.0016):
        """Band, schräg um einen Griff gewickelt"""
        k = int(abs(z1 - z0) / gang)
        for i in range(k):
            a, b = z0 + (z1 - z0) * i / k, z0 + (z1 - z0) * (i + 1.12) / k
            w = np.linspace(0, 2 * np.pi, 29)
            sch = np.sin(w + i) * 0.0016
            P, N = [], []
            for q, h in ((0, 0.2), (0.12, 1), (0.8, 0.9), (1, 0.0)):
                rr = r + dick * h + 0.0003 * np.sin(w * 3 + i * 1.7)
                P.append(np.stack([np.cos(w) * rr + um[0], np.sin(w) * rr + um[1], a + (b - a) * q + sch], 1))
                N.append(np.stack([np.cos(w), np.sin(w), np.full(29, {0: 0.9, 0.12: 0.3, 0.8: -0.1, 1: -0.8}[q])], 1))
            P, N = np.concatenate(P), np.concatenate(N)
            N /= np.linalg.norm(N, axis=1, keepdims=True)
            g = (np.arange(3)[:, None] * 29 + np.arange(28)).ravel()
            T = np.concatenate([np.stack([g, g + 1, g + 30], 1), np.stack([g, g + 30, g + 29], 1)])
            s._dazu(stoff, P, N, T, 0.35 + 0.05 * (i % 5))
