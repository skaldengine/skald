import numpy as np

from block import Build

F = np.float32


def colour(n, edge=0.0, var=0.45):
    c = np.zeros((n, 4), F)
    c[:, 0], c[:, 1], c[:, 2] = 1, edge, var
    return c


def ears(p):
    i, t = list(range(len(p))), []
    cross = lambda a, b, c: (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    while len(i) > 3:
        gut = False
        for k in range(len(i)):
            a, b, c = i[k - 1], i[k], i[(k + 1) % len(i)]
            if cross(p[a], p[b], p[c]) <= 1e-14:
                continue
            inside = [
                j for j in i if j not in (a, b, c)
                and cross(p[a], p[b], p[j]) >= 0 and cross(p[b], p[c], p[j]) >= 0 and cross(p[c], p[a], p[j]) >= 0
            ]  # fmt: skip
            if not inside:
                t.append((a, b, c))
                i.pop(k)
                gut = True
                break
        if not gut:
            i.pop(0)
    t.append(tuple(i))
    return np.array(t)


def area(p):
    return 0.5 * np.sum(p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1])


def circular(p, r, n=5):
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


class Weapon(Build):
    def turn(s, textile, profile, about=(0, 0), n=28, var=0.45, R=None, shut=None):
        q = np.asarray(profile, float)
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
                P.append(np.stack([np.cos(w) * r + about[0], np.sin(w) * r + about[1], np.full(n + 1, z)], 1))
                N.append(np.stack([np.cos(w) * m[1], np.sin(w) * m[1], np.full(n + 1, m[0])], 1))
            o = k * 2 * (n + 1)
            i = np.arange(n) + o
            T += [np.stack([i, i + 1, i + n + 2], 1), np.stack([i, i + n + 2, i + n + 1], 1)]
        P, N, T = np.concatenate(P), np.concatenate(N), np.concatenate(T)
        off = (N[:, 0] * (P[:, 0] - about[0]) + N[:, 1] * (P[:, 1] - about[1])).sum() < 0
        N = -N if off else N
        s._extra(textile, P, N, T, var, R, shut)

    def _extra(s, textile, P, N, T, var=0.45, R=None, shut=None, uv=None, edge=0.0):
        m = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
        wrong = (m * N[T].mean(1)).sum(1) < 0
        T = T.copy()
        T[wrong] = T[wrong][:, ::-1]
        T = T[np.linalg.norm(m, axis=1) > 1e-12]
        if R is not None:
            P, N = P @ np.asarray(R).T, N @ np.asarray(R).T
        if shut is not None:
            P = P + shut
        s.mesh(textile, P, N, T, colour(len(P), edge, var), uv)

    def punch(s, textile, silhouette, x0, x1, bevel=0.0012, var=0.45, R=None, shut=None):
        p = np.asarray(silhouette, float)
        if area(p) < 0:
            p = p[::-1]
        d = np.roll(p, -1, 0) - p
        n = np.stack([d[:, 1], -d[:, 0]], 1)
        n /= np.linalg.norm(n, axis=1, keepdims=True).clip(1e-12)
        m = n + np.roll(n, 1, 0)
        m /= np.maximum((m * n).sum(1, keepdims=True), 0.35)
        f = min(bevel, abs(x1 - x0) * 0.4)
        inside = p - m * f
        t = ears(p)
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
            her(inside, x, np.tile([v, 0.0, 0.0], (k, 1)), t)
        soft = (n * np.roll(n, 1, 0)).sum(1) > 0.75
        for a, b, xa, xb, v in ((p, p, x0 + f, x1 - f, 0), (inside, p, x0, x0 + f, -1), (p, inside, x1 - f, x1, 1)):
            for e in range(k):
                q = np.array([a[e], a[j[e]], b[j[e]], b[e]])
                n0 = (n[e] + n[e - 1]) if soft[e] else n[e]
                n1 = (n[e] + n[j[e]]) if soft[j[e]] else n[e]
                nn = np.array([[0, *n0], [0, *n1], [0, *n1], [0, *n0]], float)
                nn /= np.linalg.norm(nn, axis=1, keepdims=True)
                nn[:, 0] = v
                nn /= np.linalg.norm(nn, axis=1, keepdims=True)
                her(q, np.array([xa, xa, xb, xb]), nn, np.array([[0, 1, 2], [0, 2, 3]]))
        s._extra(textile, np.concatenate(P), np.concatenate(N), np.concatenate(T), var, R, shut)

    def train(s, textile, cuts, n=36, var=0.45, R=None, shut=None):
        q = np.asarray(cuts, float)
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
        middle = P.mean(1, keepdims=True)
        if ((P - middle) * N).sum() < 0:
            N = -N
        a, b = P.shape[:2]
        g = (np.arange(a - 1)[:, None] * b + np.arange(b - 1)).ravel()
        T = np.concatenate([np.stack([g, g + 1, g + b + 1], 1), np.stack([g, g + b + 1, g + b], 1)])
        s._extra(textile, P.reshape(-1, 3), N.reshape(-1, 3), T, var, R, shut)
        for e, v in ((0, 1.0), (-1, -1.0)):
            r = np.concatenate([P[e], middle[e]])
            nn = np.tile([0, 0, v * np.sign(f[0, 0] - f[-1, 0])], (len(r), 1))
            T = np.stack([np.arange(b - 1), np.arange(b - 1) + 1, np.full(b - 1, b)], 1)
            s._extra(textile, r, nn, T, var, R, shut)

    def band(s, textile, route, wide, thick, bevel=0.0008, var=0.45):
        p = np.asarray(route, float)
        d = np.gradient(p, axis=0)
        d /= np.linalg.norm(d, axis=1, keepdims=True)
        n = np.stack([-d[:, 1], d[:, 0]], 1) * thick / 2
        s.punch(textile, np.concatenate([p + n, (p - n)[::-1]]), -wide / 2, wide / 2, bevel, var)

    def wrap(s, textile, z0, z1, about, r, passage=0.017, thick=0.0016):
        k = int(abs(z1 - z0) / passage)
        for i in range(k):
            a, b = z0 + (z1 - z0) * i / k, z0 + (z1 - z0) * (i + 1.12) / k
            w = np.linspace(0, 2 * np.pi, 29)
            sch = np.sin(w + i) * 0.0016
            P, N = [], []
            for q, h in ((0, 0.2), (0.12, 1), (0.8, 0.9), (1, 0.0)):
                rr = r + thick * h + 0.0003 * np.sin(w * 3 + i * 1.7)
                P.append(np.stack([np.cos(w) * rr + about[0], np.sin(w) * rr + about[1], a + (b - a) * q + sch], 1))
                N.append(np.stack([np.cos(w), np.sin(w), np.full(29, {0: 0.9, 0.12: 0.3, 0.8: -0.1, 1: -0.8}[q])], 1))
            P, N = np.concatenate(P), np.concatenate(N)
            N /= np.linalg.norm(N, axis=1, keepdims=True)
            g = (np.arange(3)[:, None] * 29 + np.arange(28)).ravel()
            T = np.concatenate([np.stack([g, g + 1, g + 30], 1), np.stack([g, g + 30, g + 29], 1)])
            s._extra(textile, P, N, T, 0.35 + 0.05 * (i % 5))
