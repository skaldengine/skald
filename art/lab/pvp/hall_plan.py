import numpy as np

from sdf import noise

F = np.float32
X, ZR, ZS, ZA, EAVES, FIRST = 22.0, -13.0, 8.5, 13.0, 8.7, 11.7
AXES = [-16.5, -11.0, -5.5, 0.0, 5.5, 11.0, 16.5]
PIT = (-7.0, 1.7, 7.0, 3.1, 1.25)
rng = np.random.default_rng(7)


def plastermask(height, sowing):
    def f(P, a, b):
        n = noise((P + sowing).astype(F), 0.8, 4, seed=sowing)
        m = np.clip((height - b) / 0.6 + n * 2.6, 0, 1) * np.clip(0.9 + n * 3.0, 0, 1)
        c = np.zeros((len(P), 4), F)
        c[:, 0] = 1
        c[:, 2] = 0.45 + 0.25 * noise(P.astype(F), 2.5, 2, seed=sowing + 1)
        c[:, 3] = m
        return c

    return f


def window(b, o, u, n, wide, high, sp, ze, muck, sowing, glass="pvp_disc"):
    r = np.random.default_rng(sowing)
    o, u, n = (np.asarray(x, float) for x in (o, u, n))
    y = np.array([0, 1.0, 0])
    pb, ph = wide / sp, high / ze
    for i in range(sp + 1):
        d = 0.05 if i % 4 == 0 else 0.028
        b.beam("pvp_frame", o + u * pb * i, o + u * pb * i + y * high, d, 0.05, 0.003, n)
    for i in range(ze + 1):
        d = 0.05 if i in (0, ze) or i == ze // 2 else 0.028
        b.beam("pvp_frame", o + y * ph * i, o + y * ph * i + u * wide, 0.05, d, 0.003)
    for i in range(sp):
        for j in range(ze):
            w = r.random()
            lo = o + u * (pb * i + 0.014) + y * (ph * j + 0.014)
            a, c = pb - 0.028, ph - 0.028
            var = 0.25 + 0.5 * r.random()
            col = np.tile(np.array([1, 0, var, r.random()], F), (4, 1))
            if w < muck:
                k = (r.random(2) - 0.5) * 0.02
                p = np.array([lo, lo + u * a + n * k[0], lo + u * a + y * c + n * k[0], lo + y * c + n * k[1]])
                q = np.array([[0, 1, 2], [0, 2, 3]])
                if np.cross(u, y) @ n < 0:
                    q = q[:, ::-1]
                b.mesh(glass, p, np.tile(n, (4, 1)), q, col)
                b.mesh(glass, p - n * 0.003, np.tile(-n, (4, 1)), q[:, ::-1], col)
            elif w < muck + 0.16:
                e = np.array([[0, 0], [a, 0], [a, c], [0, c]])
                m = np.array([a, c]) * (0.35 + 0.3 * r.random(2))
                for k in range(4):
                    if r.random() < 0.8:
                        p0, p1 = e[k], e[(k + 1) % 4]
                        s = p0 + (m - p0) * (0.35 + 0.55 * r.random())
                        s2 = p1 + (m - p1) * (0.15 + 0.5 * r.random())
                        for tri in ((p0, p1, s), (p1, s2, s)):
                            P = np.array([lo + u * t[0] + y * t[1] for t in tri])
                            q = np.array([[0, 1, 2]])
                            if np.cross(P[1] - P[0], P[2] - P[0]) @ n < 0:
                                q = q[:, ::-1]
                            b.mesh(glass, P, np.tile(n, (3, 1)), q, col[:3])
                            b.mesh(glass, P - n * 0.003, np.tile(-n, (3, 1)), q[:, ::-1], col[:3])
    m = o + u * wide / 2
    q = np.abs(u) * (wide / 2 + 0.12) + np.abs(n) * 0.20
    b.casing("pvp_concrete", m - q - [0, 0.12, 0], m + q, 0.012)
    b.casing("pvp_steel", m - q + [0, high, 0], m + q + [0, high + 0.18, 0], 0.006)
