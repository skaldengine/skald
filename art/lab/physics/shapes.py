import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
import numpy as np

from woodgrain import oct
from noises import noise
from skraw import Part

IRON, WOOD, ROPE = "physics_iron", "physics_wood", "physics_rope"


def normals(p, t):
    n = np.zeros_like(p)
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    for k in range(3):
        np.add.at(n, t[:, k], f)
    return n / np.linalg.norm(n, axis=1)[:, None].clip(1e-12)


def rotate(p, degree=(0, 0, 0)):
    y, x, z = np.radians(degree)
    c, s = np.cos, np.sin
    ry = np.array([[c(y), 0, s(y)], [0, 1, 0], [-s(y), 0, c(y)]])
    rx = np.array([[1, 0, 0], [0, c(x), -s(x)], [0, s(x), c(x)]])
    rz = np.array([[c(z), -s(z), 0], [s(z), c(z), 0], [0, 0, 1]])
    return p @ (ry @ rx @ rz).T


def cube(n):
    g = np.linspace(-1, 1, n + 1)
    a, b = np.meshgrid(g, g, indexing="ij")
    a, b = a.ravel(), b.ravel()
    P, T, o = [], [], 0
    i = np.arange(n)
    q = (i[:, None] * (n + 1) + i).ravel()
    for ax in range(3):
        for s in (-1, 1):
            p = np.zeros((len(a), 3))
            p[:, ax], p[:, (ax + 1) % 3], p[:, (ax + 2) % 3] = s, a, b
            v = np.stack([q, q + n + 1, q + n + 2, q, q + n + 2, q + 1], 1).reshape(-1, 3)
            T.append((v if s > 0 else v[:, ::-1]) + o)
            P.append(p)
            o += len(p)
    p, inv = np.unique(np.round(np.concatenate(P), 7), axis=0, return_inverse=True)
    return p, inv.ravel()[np.concatenate(T)]


def casing(half, circular, n, seed=0, rough=0.0, dings=0.0, wave=0.0):
    half = np.asarray(half, float)
    p, t = cube(n)
    p = np.sign(p) * (1 - (1 - np.abs(p)) ** 1.5)
    p = p * half
    core = np.clip(p, -(half - circular), half - circular)
    d = p - core
    l = np.linalg.norm(d, axis=1)[:, None].clip(1e-9)
    p = core + d / l * np.minimum(l, circular)
    edge = np.sort(np.abs(p) / half, axis=1)[:, 1]
    nrm = normals(p, t)
    s = np.random.RandomState(seed).uniform(-40, 40, 3)
    if wave:
        p = p + nrm * (noise(p + s, 1.6 / half.max(), 2)[:, None] * wave)
    if dings:
        m = noise(p * 1.0 + s * 1.7, 3.2 / half.mean() ** 0.5, 3)
        p = p - nrm * (np.clip(m - 0.05, 0, 1) * np.clip((edge - 0.72) / 0.28, 0, 1) * dings)[:, None]
    if rough:
        p = p + nrm * (noise(p + s * 0.6, 14, 4, 0.55)[:, None] * rough)
    return p, t, edge


def part(mat, p, t, edge=None, uv=None, clay=0.5, mask=0.0):
    n = len(p)
    c = np.zeros((n, 4))
    c[:, 0] = 1.0
    c[:, 2] = clay
    c[:, 3] = mask
    return Part(mat, p, normals(p, t), t, uv, c)


def stone(half, seed, mat="physics_stone", fine=9):
    r = np.random.RandomState(seed)
    half = np.asarray(half, float)
    k = min(half)
    p, t, e = casing(half, k * 0.22, fine, seed, 0.006, k * 0.30, k * 0.10)
    moss = np.clip(noise(p + seed * 0.37, 2.1, 3) * 1.6 - 0.35, 0, 1)
    return part(mat, p, t, e, None, r.uniform(0.25, 0.75), moss)


def fibre(p, axis):
    a = np.abs(np.asarray(axis, float))
    a = np.round(a, 6)
    return np.repeat((oct(a[None] / np.linalg.norm(a)) + 3), len(p), 0)


def beam(a, b, wide, high, seed, mat="physics_wood", fine=7, turn=0.0):
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = b - a
    l = np.linalg.norm(d)
    r = np.random.RandomState(seed)
    p, t, _ = casing((wide / 2, high / 2, l / 2), min(wide, high) * 0.10, fine, seed)
    s = r.uniform(-30, 30, 3)
    nrm = normals(p, t)
    groove = noise(p * [1, 1, 0.09] + s, 38, 3)
    arc = noise(p * [0, 0, 1] + s, 0.8, 1)
    p = p + nrm * (groove * 0.0035)[:, None]
    p[:, 0] += arc * wide * 0.10
    z = d / l
    x = np.cross([0, 1, 0] if abs(z[1]) < 0.9 else [1, 0, 0], z)
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    c, si = np.cos(np.radians(turn)), np.sin(np.radians(turn))
    m = np.stack([x * c + y * si, y * c - x * si, z])
    p = p @ m + (a + b) / 2
    return part(mat, p, t, None, fibre(p, z), r.uniform(0.3, 0.7), np.clip(groove, 0, 1))


def stab(a, b, thick, seed, mat="physics_wood", circular=16, long=14, pointed=1.0):
    a, b = np.asarray(a, float), np.asarray(b, float)
    l = np.linalg.norm(b - a)
    w = np.linspace(0, 1, long + 1)
    prof = np.stack([thick * (1 + (pointed - 1) * w), w * l], 1)
    prof = np.concatenate([[[0, 0]], prof, [[0, l]]])
    p, t = rotated(prof, circular)
    s = np.random.RandomState(seed).uniform(-30, 30, 3)
    f = np.hypot(p[:, 0], p[:, 2]) > thick * 0.2
    p = p + normals(p, t) * (noise(p * [1, 0.12, 1] + s, 26, 3) * thick * 0.10 * f)[:, None]
    z = (b - a) / l
    x = np.cross(z, [0, 0, 1] if abs(z[2]) < 0.9 else [1, 0, 0])
    x /= np.linalg.norm(x)
    p = p @ np.stack([x, z, np.cross(x, z)]) + a
    return part(mat, p, t, None, fibre(p, z), 0.3 + 0.4 * (seed * 0.37 % 1))


def rotated(prof, n):
    prof = np.asarray(prof, float)
    w = np.arange(n) / n * 2 * np.pi
    P, ring = [], []
    for r, y in prof:
        if r < 1e-6:
            ring.append(np.full(n, len(P)))
            P.append([0, y, 0])
        else:
            ring.append(np.arange(n) + len(P))
            P += [[r * np.cos(a), y, r * np.sin(a)] for a in w]
    T = []
    j = np.arange(n)
    k = (j + 1) % n
    for a, b in zip(ring[:-1], ring[1:]):
        T += [np.stack([a[j], b[j], b[k]], 1), np.stack([a[j], b[k], a[k]], 1)]
    t = np.concatenate(T)
    t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]
    return np.array(P), t


def smooth(points, je=6):
    q = np.asarray(points, float)
    q = np.concatenate([[2 * q[0] - q[1]], q, [2 * q[-1] - q[-2]]])
    o = []
    for i in range(1, len(q) - 2):
        for u in np.arange(je) / je:
            a, b, c, d = q[i - 1 : i + 3]
            o.append(0.5 * (2 * b + (c - a) * u + (2 * a - 5 * b + 4 * c - d) * u**2 + (3 * b - a - 3 * c + d) * u**3))
    return np.array(o + [q[-2]])


def hose(way, thick, n=12, shut=True, mat="physics_iron", clay=0.5):
    w = np.asarray(way, float)
    m = len(w)
    d = np.roll(w, -1, 0) - np.roll(w, 1, 0) if shut else np.gradient(w, axis=0)
    d /= np.linalg.norm(d, axis=1)[:, None]
    q = np.eye(3)[np.abs(d).max(0).argmin()]
    x = np.cross(d, q)
    x /= np.linalg.norm(x, axis=1)[:, None]
    y = np.cross(d, x)
    a = np.arange(n) / n * 2 * np.pi
    thick = np.broadcast_to(thick, (m,))
    p = (
        w[:, None] + thick[:, None, None] * (x[:, None] * np.cos(a)[:, None] + y[:, None] * np.sin(a)[:, None])
    ).reshape(-1, 3)
    i, j = np.meshgrid(np.arange(m if shut else m - 1), np.arange(n), indexing="ij")
    i, j = i.ravel(), j.ravel()
    i2, j2 = (i + 1) % m, (j + 1) % n
    t = np.concatenate(
        [np.stack([i * n + j, i2 * n + j2, i2 * n + j], 1), np.stack([i * n + j, i * n + j2, i2 * n + j2], 1)]
    )
    if not shut:
        p = np.concatenate([p, w[[0, -1]]])
        k = np.arange(n)
        e = (m - 1) * n
        t = np.concatenate(
            [
                t,
                np.stack([np.full(n, m * n), (k + 1) % n, k], 1),
                np.stack([np.full(n, m * n + 1), e + k, e + (k + 1) % n], 1),
            ]
        )
    if volume(p, t) < 0:
        t = t[:, ::-1]
    return part(mat, p, t, None, None, clay)


def volume(p, t):
    return np.einsum("ij,ij->", p[t[:, 0]], np.cross(p[t[:, 1]], p[t[:, 2]])) / 6


def fabric(pose, nu, nv, mat, hem=None, pattern=None):
    u, v = np.meshgrid(np.linspace(0, 1, nu + 1), np.linspace(0, 1, nv + 1), indexing="ij")
    u, v = u.ravel(), v.ravel()
    p = pose(u, v)
    i, j = np.meshgrid(np.arange(nu), np.arange(nv), indexing="ij")
    q = (i * (nv + 1) + j).ravel()
    t = np.concatenate([np.stack([q, q + nv + 1, q + nv + 2], 1), np.stack([q, q + nv + 2, q + 1], 1)])
    if hem is not None:
        ok = hem(u, v) >= 0
        t = t[ok[t].all(1)]
        used = np.unique(t)
        new = np.full(len(p), -1)
        new[used] = np.arange(len(used))
        p, u, v, t = p[used], u[used], v[used], new[t]
    c = np.zeros((len(p), 4))
    c[:, 0], c[:, 2] = 1.0, 0.5
    if pattern is not None:
        c[:, 3] = pattern(u, v)
    return Part(mat, p, normals(p, t), t, None, c)


def back(parts, degree=(0, 0, 0), way=(0, 0, 0)):
    for q in parts:
        q.pos = (rotate(q.pos, degree) + np.asarray(way, float)).astype(np.float32)
        q.nrm = rotate(q.nrm, degree).astype(np.float32)
    return parts
