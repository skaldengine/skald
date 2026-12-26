import numpy as np

from .mesh import Mesh, V, nrm, pipe, way


def birch(seed, H, st_=1.0):
    r = np.random.RandomState(seed)
    S, A, Z = Mesh("birch"), Mesh("birchbough"), Mesh("birchtwig")
    trunks = [(V(0, -0.4, 0), nrm(V(r.normal() * 0.06, 1, r.normal() * 0.06)), H, 0.012 * H)]
    if st_ > 1:
        trunks.append((V(0.18, -0.4, 0.10), nrm(V(0.24, 1, 0.13)), H * 0.8, 0.0095 * H))
    for p, d, h, R in trunks:
        q = way(r, p, d, h + 0.4, 70, 0.10, (0, 0.25, 0))
        t = np.linspace(0, 1, 70)
        rr = R * (1 - t) ** 0.75 + 0.008 + R * 0.8 * np.exp(-t * 30)
        pipe(S, q, rr, 28, (1, 0, 0.5, 0), rough=0.02, rng=r, uv=True)
        for k in range(int(30 * st_) + 14):
            u = 0.22 + 0.76 * (k + r.rand() * 0.8) / (30 * st_ + 14)
            a = k * 2.4 + r.normal(0, 0.3)
            L = h * (0.34 * (1 - u) ** 0.7 + 0.05) * r.uniform(0.7, 1.15)
            j = min(int(u * 69), 68)
            b = q[j]
            q1 = way(r, b, (np.cos(a), 1.75 - 0.7 * u + r.normal(0, 0.15), np.sin(a)), L * 1.1, 16, 0.34, (0, -0.85, 0))
            w = np.linspace(0, 1, 16)
            pipe(A, q1, (0.0052 * L + 0.004) * (1 - w) ** 0.8 + 0.0025, 6, (1, 0, 0.5, 0), 0.06 * w)
            for m in range(int(6 + L * 4.5)):
                v = r.uniform(0.18, 1)
                e = q1[min(int(v * 15), 14)]
                a2 = r.uniform(0, 6.28)
                l = r.uniform(0.35, 0.95) * (0.5 + 0.5 * L / (0.3 * h))
                q2 = way(
                    r,
                    e,
                    (np.cos(a) * 0.7 + np.cos(a2) * 0.7, r.uniform(-0.1, 0.5), np.sin(a) * 0.7 + np.sin(a2) * 0.7),
                    l,
                    8,
                    0.35,
                    (0, -1.6, 0),
                )
                w2 = np.linspace(0, 1, 8)
                pipe(Z, q2, 0.0032 * (1 - w2) + 0.0012, 3, (1, 0.15, r.rand(), 0), 0.10 + 0.22 * w2)
                for g in range(r.randint(3, 7)):
                    v = r.uniform(0.15, 0.95)
                    e = q2[int(v * 7)]
                    a3 = r.uniform(0, 6.28)
                    q3 = way(
                        r,
                        e,
                        (np.cos(a3), r.uniform(-0.5, 0.3), np.sin(a3)),
                        r.uniform(0.14, 0.42),
                        5,
                        0.3,
                        (0, -2.2, 0),
                    )
                    pipe(
                        Z,
                        q3,
                        np.linspace(0.0016, 0.0007, 5),
                        3,
                        (1, 0.35, r.rand(), 0),
                        0.25 + 0.25 * np.linspace(0, 1, 5),
                    )
    return [S.part(), A.part(), Z.part()]


def deadtree(seed, H):
    r = np.random.RandomState(seed)
    S, A = Mesh("deadwood"), Mesh("deadwood")
    q = way(r, (0, -0.5, 0), (r.normal() * 0.08, 1, r.normal() * 0.08), H + 0.5, 60, 0.22)
    t = np.linspace(0, 1, 60)
    R = 0.030 * H * (1 - t * 0.62) + 0.10 * np.exp(-t * 22)
    R[-4:] *= [0.8, 0.55, 0.35, 0.08]
    pipe(S, q, R, 40, (1, 0, 0.5, 0), rough=0.05, rng=r)
    for k in range(5):
        a = k * 1.26 + r.rand()
        w = way(r, (0, 0.25, 0), (np.cos(a), -0.30, np.sin(a)), 1.1 + r.rand() * 0.5, 14, 0.4, (0, -0.5, 0))
        pipe(S, w, np.linspace(0.13, 0.02, 14), 12, (1, 0, 0.5, 0), rough=0.06, rng=r)
    for k in range(15):
        u = r.uniform(0.25, 0.95)
        a = k * 2.4 + r.normal(0, 0.4)
        b = q[int(u * 59)]
        L = r.uniform(0.3, 2.3) * (1.15 - u * 0.6)
        n = 12
        w = way(r, b, (np.cos(a), r.uniform(-0.1, 0.5), np.sin(a)), L, n, 0.5, (0, -0.2, 0))
        rr = (0.018 + 0.016 * L) * (1 - np.linspace(0, 0.75, n))
        pipe(A, w, rr, 8, (1, 0, 0.5, 0), rough=0.08, rng=r)
        for m in range(r.randint(0, 5)):
            e = w[r.randint(3, n)]
            q2 = way(r, e, r.normal(size=3) + V(0, 0.2, 0), r.uniform(0.2, 0.8), 7, 0.5)
            pipe(A, q2, np.linspace(0.010, 0.003, 7), 5, (1, 0, 0.6, 0))
    return [S.part(), A.part()]
