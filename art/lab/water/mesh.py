import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", ".."))
import numpy as np
from skraw import Part, write

TARGET = os.path.join(HERE, "..", "..", "..", "tests", "lab")


def emit(name, parts):
    write(os.path.normpath(os.path.join(TARGET, "models", "water_" + name + ".skraw")), parts)


def noised(p, seed=0):
    p = np.asarray(p, float)
    i = np.floor(p).astype(np.int64)
    f = p - i
    f = f * f * (3 - 2 * f)
    out = np.zeros(len(p))
    for k in range(8):
        e = np.array([k & 1, k >> 1 & 1, k >> 2])
        q = i + e
        h = (
            q[:, 0] * 73856093 ^ q[:, 1] * 19349663 ^ q[:, 2] * 83492791 ^ (seed * 2654435761 & 0xFFFFFFF)
        ) & 0xFFFFFFFF
        h = (h ^ h >> 13) * 1274126177 & 0xFFFFFFFF
        w = np.prod(np.where(e, f, 1 - f), 1)
        out += w * ((h ^ h >> 16) & 0xFFFF) / 32767.5
    return out - 1


def fbm(p, n=4, seed=0):
    p = np.asarray(p, float)
    return sum(noised(p * 2.03**k + 7.7 * k, seed + k) * 0.5**k for k in range(n))


def _unit():
    corners, triangles = [], []
    for a in range(3):
        for s in (-1, 1):
            b, c = (a + 1) % 3, (a + 2) % 3
            o = len(corners)
            for v in range(4):
                for u in range(4):
                    e = [0, 0, 0]
                    e[a], e[b], e[c] = (3 if s > 0 else 0), u, v
                    corners.append(e)
            for v in range(3):
                for u in range(3):
                    q = [o + v * 4 + u, o + v * 4 + u + 1, o + v * 4 + u + 5, o + v * 4 + u + 4]
                    q = q if s > 0 else q[::-1]
                    triangles += [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]
    return np.array(corners), np.array(triangles)


CORNERS, TRIANGLES = _unit()


def cuboid(mat, middle, half, lap=0.02, turn=None, var=None, ao=None, rough=0.0, seed=1, mask=None):
    middle, half = np.atleast_2d(middle).astype(float), np.atleast_2d(half).astype(float)
    n = len(middle)
    half = np.broadcast_to(half, (n, 3))
    r = np.minimum(np.broadcast_to(lap, (n,)), half.min(1) * 0.45)[:, None, None]
    inside = half[:, None, :] - r
    sign = np.where(CORNERS < 2, -1.0, 1.0)[None]
    outside = ((CORNERS == 0) | (CORNERS == 3))[None]
    direction = sign * outside
    nrm = direction / np.linalg.norm(direction, axis=2, keepdims=True)
    p = sign * inside + nrm * r
    nrm = np.broadcast_to(nrm, p.shape).copy()
    if turn is not None:
        turn = np.broadcast_to(turn, (n, 3, 3))
        p, nrm = np.einsum("nij,nkj->nki", turn, p), np.einsum("nij,nkj->nki", turn, nrm)
    p = p + middle[:, None, :]
    P = p.reshape(-1, 3)
    if rough:
        P = P + nrm.reshape(-1, 3) * (fbm(P * 3.1, 3, seed) * rough)[:, None]
    m = len(CORNERS)
    T = (TRIANGLES[None] + np.arange(n)[:, None, None] * m).reshape(-1, 3)
    c = np.ones((n * m, 4))
    rng = np.random.default_rng(seed)
    c[:, 1] = 0
    c[:, 2] = np.repeat(rng.random(n) if var is None else np.broadcast_to(var, (n,)), m)
    c[:, 3] = np.repeat(np.zeros(n) if mask is None else np.broadcast_to(mask, (n,)), m)
    if ao is not None:
        c[:, 0] = np.repeat(np.broadcast_to(ao, (n,)), m)
    return Part(mat, P, nrm.reshape(-1, 3), T, col=c)


def rotation(yaw=0, pitch=0, roll=0):
    y, p, r = np.radians([yaw, pitch, roll])
    Y = np.array([[np.cos(y), 0, np.sin(y)], [0, 1, 0], [-np.sin(y), 0, np.cos(y)]])
    P = np.array([[1, 0, 0], [0, np.cos(p), -np.sin(p)], [0, np.sin(p), np.cos(p)]])
    R = np.array([[np.cos(r), -np.sin(r), 0], [np.sin(r), np.cos(r), 0], [0, 0, 1]])
    return Y @ P @ R


def wobble(n, degree, seed=0):
    rng = np.random.default_rng(seed)
    return np.array([rotation(*(rng.normal(0, degree, 3))) for _ in range(n)])


def beam(mat, a, b, wide, high, lap=0.012, onto=(0, 1, 0), **kw):
    a, b = np.asarray(a, float), np.asarray(b, float)
    z = b - a
    l = np.linalg.norm(z)
    z = z / l
    onto = np.asarray(onto, float)
    if abs(z @ onto) > 0.98:
        onto = np.array([1.0, 0, 0])
    x = np.cross(onto, z)
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    return cuboid(mat, (a + b) / 2, [wide / 2, high / 2, l / 2], lap, np.stack([x, y, z], 1)[None], **kw)


def pipe(mat, way, r, sides=10, shut=True, var=0.5, ao=1.0, rough=0.0, seed=3):
    way = np.asarray(way, float)
    n = len(way)
    r = np.broadcast_to(r, (n,)).astype(float)
    t = np.gradient(way, axis=0)
    t /= np.linalg.norm(t, axis=1)[:, None].clip(1e-9)
    x = np.cross(t[0], [0, 1, 0] if abs(t[0][1]) < 0.9 else [1, 0, 0])
    frame = []
    for k in range(n):
        x = x - t[k] * (x @ t[k])
        x /= np.linalg.norm(x)
        frame.append((x, np.cross(t[k], x)))
    w = np.linspace(0, 2 * np.pi, sides + 1)
    ring = np.stack([np.cos(w), np.sin(w)], 1)
    P, N = [], []
    for k in range(n):
        d = ring @ np.stack(frame[k])
        P.append(way[k] + d * r[k])
        N.append(d)
    m = sides + 1
    P, N = np.concatenate(P), np.concatenate(N)
    if rough:
        P = P + N * (fbm(P * 6, 3, seed) * rough)[:, None]
    i, j = np.meshgrid(np.arange(n - 1), np.arange(sides), indexing="ij")
    a = (i * m + j).ravel()
    T = np.concatenate([np.stack([a, a + 1, a + m + 1], 1), np.stack([a, a + m + 1, a + m], 1)])
    if shut:
        for k, s in ((0, -1), (n - 1, 1)):
            o = len(P)
            P = np.concatenate([P, way[k][None] + ring[:-1] @ np.stack(frame[k]) * r[k], way[k][None]])
            N = np.concatenate([N, np.repeat(t[k][None] * s, sides + 1, 0)])
            q = np.arange(sides)
            f = np.stack([o + q, o + (q + 1) % sides, np.full(sides, o + sides)], 1)
            T = np.concatenate([T, f if s > 0 else f[:, ::-1]])
    c = np.tile([ao, 0, var, 0], (len(P), 1))
    return Part(mat, P, N, correct(P, N, T), col=c)


def correct(P, N, T):
    g = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    about = (g * N[T].sum(1)).sum(1) < 0
    T = T.copy()
    T[about] = T[about][:, ::-1]
    return T


def area(mat, P, nu, nv, var=0.5, ao=1.0, mask=0.0, uv=None, both=False):
    G = P.reshape(nu, nv, 3)
    N = np.cross(np.gradient(G, axis=0), np.gradient(G, axis=1)).reshape(-1, 3)
    N /= np.linalg.norm(N, axis=1)[:, None].clip(1e-12)
    i, j = np.meshgrid(np.arange(nu - 1), np.arange(nv - 1), indexing="ij")
    a = (i * nv + j).ravel()
    T = np.concatenate([np.stack([a, a + nv, a + nv + 1], 1), np.stack([a, a + nv + 1, a + 1], 1)])
    T = correct(P, N, T)
    c = np.zeros((len(P), 4))
    c[:, 0], c[:, 2], c[:, 3] = ao, var, mask
    if both:
        n = len(P)
        return Part(
            mat,
            np.concatenate([P, P]),
            np.concatenate([N, -N]),
            np.concatenate([T, T[:, ::-1] + n]),
            uv=None if uv is None else np.concatenate([uv, uv]),
            col=np.concatenate([c, c]),
        )
    return Part(mat, P, N, T, uv=uv, col=c)


def heightmap(name, n, corner, step, f):
    x = corner + np.arange(n) * step
    X, Z = np.meshgrid(x, x, indexing="ij")
    H = f(X, Z).astype("<f4")
    p = os.path.normpath(os.path.join(TARGET, name))
    with open(p, "wb") as d:
        d.write(struct.pack("<4sIff", b"SKHF", n, corner, step) + H.tobytes())
    print(os.path.basename(p), n, "×", n, "heights", round(float(H.min()), 2), "to", round(float(H.max()), 2))
    return H


def ground(mat, f, x, z, mask=None, ao=None):
    X, Z = np.meshgrid(x, z, indexing="ij")
    P = np.stack([X, f(X, Z), Z], -1).reshape(-1, 3)
    p = area(mat, P, len(x), len(z))
    p.nrm = p.nrm * np.sign(p.nrm[:, 1:2])
    p.tris = correct(p.pos, p.nrm, p.tris)
    if mask is not None:
        p.col[:, 1:4] = mask(X, Z).reshape(-1, 3)
    if ao is not None:
        p.col[:, 0] = ao(X, Z).ravel()
    return p
