"""Gang hinter dem linken Wasserfall"""

import numpy as np

from skraw import Part, write
from terrain import fbm, ss
from .verlauf import MUND, SPIEL, UFER_N, UFER_P, UFER_S, ufer


def grotte():
    """Felsgang hinter dem linken Fall: vorn wölbt sich der Rand auf die Wand, hinten biegt er ins Dunkle ab"""
    s0 = UFER_S[np.argmin(np.abs(UFER_P[:, 1] - MUND) + (UFER_P[:, 1] > MUND + 1) * 9)]
    S = np.arange(s0 - 0.1, UFER_S[-1] - 0.2, 0.07)
    A = np.linspace(0, 2 * np.pi, 260, endpoint=False)
    ringe = []

    def ring(s, f, vor):
        j = min(np.searchsorted(UFER_S, s), len(UFER_S) - 1)
        m, n = UFER_P[j], np.array([-UFER_N[j, 1], UFER_N[j, 0]])
        weit = 1 + 0.45 * ss(5, 11, s - s0)
        u, v = np.sin(A), -np.cos(A)
        X = m[0] + n[0] * u * 1.45 * f * weit
        Z = m[1] + n[1] * u * 1.45 * f * weit
        h = np.where(v > 0, v * 1.75 * f * weit + 1.35, 1.35 + v * 1.42 * f)
        Y = m[2] + h
        return np.stack([X + UFER_N[j, 0] * vor, Y, Z + UFER_N[j, 1] * vor], 1)

    for f, vor in (
        (2.5, 0.9),
        (2.15, 0.45),
        (1.85, 0.1),
        (1.62, -0.18),
        (1.42, -0.36),
        (1.26, -0.42),
        (1.14, -0.38),
        (1.05, -0.22),
    ):
        ringe.append(ring(S[0], f, vor))
    ringe = (
        [a + (b - a) * t for a, b in zip(ringe[:-1], ringe[1:]) for t in np.arange(0, 1, 0.25)]
        + [ringe[-1]]
        + [ring(s, 1.0, 0) for s in S]
        + [ring(S[-1], f, 0) for f in (0.8, 0.6, 0.4, 0.2, 0.02)]
    )
    P = np.array(ringe)
    n, m = P.shape[:2]
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
    T = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    X = P.reshape(-1, 3)

    def nrm(X):
        fn = np.cross(X[T[:, 1]] - X[T[:, 0]], X[T[:, 2]] - X[T[:, 0]])
        N = np.zeros_like(X)
        [np.add.at(N, T[:, a], fn) for a in range(3)]
        return N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)

    N = nrm(X)
    k = (n // 2) * m + m // 2
    innen = 1 if N[k, 1] < 0 else -1
    T = T if innen > 0 else T[:, ::-1]
    N *= innen
    x, y, z = X.T
    bank = (
        0.5 * fbm(x * 0.25 + y * 2.1 + 3, z * 0.3, 4)
        + 0.42 * fbm(x * 0.55 + 7, y * 0.6 + z * 0.55, 5, 0.55, True)
        + 0.16 * fbm(x * 1.9 + y, z * 1.9 - y, 4)
        + 0.05 * fbm(x * 6 + y * 3, z * 6 - y * 2, 3)
    )
    boden = ss(0.55, 0.15, y - ufer(x, z)[1])
    d = (-0.62 * bank - 0.10) * (1 - boden) + boden * (-0.06 + 0.05 * fbm(x * 1.5, z * 1.5, 3))
    X = X + N * np.minimum(d, 0.22)[:, None] * [1, 1, 1]
    # Tropfsteine hängen vom Scheitel
    r = np.random.default_rng(8)
    decke = (N[:, 1] < -0.7) & (np.arange(len(X)) >= 40 * m)
    for q in X[r.choice(np.flatnonzero(decke), 70)]:
        l = r.uniform(0.12, 0.75)
        e = np.hypot(X[:, 0] - q[0], X[:, 2] - q[2]) / (0.05 + 0.11 * l)
        X[:, 1] -= decke * l * np.exp(-e * 1.6) * (e < 4)
    N = nrm(X)
    nass = np.clip(0.75 - 0.045 * np.arange(n) / 4, 0.35, 0.75).repeat(m)
    C = np.stack(
        [np.clip(0.55 + 0.5 * N[:, 1] + 0.5 * (1 - boden), 0.35, 1), 0 * x, 0.5 + 0.5 * fbm(x, z + y, 3), 0 * x], 1
    )
    write(SPIEL + "models/grotte.skraw", [Part("grotte", X.astype("f4"), N.astype("f4"), T, None, np.clip(C, 0, 1))])
    print("Grotte", len(T), X.min(0), X.max(0), flush=True)
