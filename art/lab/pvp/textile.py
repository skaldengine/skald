import numpy as np

import human
import mesh
from human import four
import skraw
from sdf import noise

F = np.float32


def folds(p, n, arm, waist):
    f = np.zeros(len(p))
    for m in (-1, 1):
        d = human.ARM * [m, 1, 1]
        a = p - arm * [m, 1, 1]
        l = a @ d
        q = a - l[:, None] * d
        w = np.arctan2(q[:, 2], q @ human.into([-0.8 * m, -0.6, 0]))
        k = np.clip((np.abs(p[:, 0]) - 0.17) / 0.05, 0, 1) * (p[:, 0] * m > 0)
        z = np.stack([l * 26, np.sin(w) * 0.9, np.cos(w) * 0.9 + m * 3], 1).astype(F)
        r = 1 - np.abs(noise(z, 1, 2, seed=11)) * 2.2
        elbow = np.exp(-(((l - 0.27) / 0.10) ** 2)) + 0.6 * np.exp(-(((l - 0.50) / 0.07) ** 2)) + 0.25
        f += k * elbow * r * 0.0055
    z = np.stack([p[:, 0] * 7, p[:, 1] * 34 + p[:, 0] * 8, p[:, 2] * 7], 1).astype(F)
    r = 1 - np.abs(noise(z, 1, 2, seed=12)) * 2.2
    k = np.clip((0.19 - np.abs(p[:, 0])) / 0.05, 0, 1)
    f += k * r * (0.0025 + 0.004 * np.exp(-(((p[:, 1] - waist) / 0.07) ** 2)))
    return f


def skin(textile, p, q, w, middle=None, uv=None, tq=None, rounded=2, rough=0.3, do=None):
    for _ in range(rounded):
        p, q, (w,) = mesh.fine(p, q, (w,))
        if uv is not None:
            uv, tq = mesh.fine_uv(uv, tq)
    n = mesh.normals(p, mesh.three(q))
    if do:
        p = do(p, n)
        n = mesh.normals(p, mesh.three(q))
    if uv is None:
        P, N, T, UV, w2 = p, n, mesh.three(q), None, w
    else:
        P, N, UV, T, (w2,) = mesh.corners(p, n, q, uv, tq, (w,))
        UV = UV * [1, -1] + [0, 1]
    C = np.zeros((len(P), 4), F)
    A = mesh.neighbours(q, len(p))
    hollow = p
    for _ in range(4):
        hollow = A @ hollow
    deep = ((hollow - p) * n).sum(1)
    if uv is not None:
        u = np.unique(np.stack([q.ravel(), tq.ravel()], 1), axis=0)
        deep = deep[u[:, 0]]
    C[:, 0] = np.clip(1 - deep * 160, 0.35, 1)
    C[:, 2] = np.clip(0.42 + rough * noise(P.astype(F), 9, 2, seed=3) - deep * 60, 0, 1)
    return skraw.Part(textile, P, N, T, UV, C, *four(w2)), (p, n, w)
