import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", ".."))
import quiet
import numpy as np
import skraw
from noises import noise

TARGET = os.path.join(HERE, "..", "..", "..", "tests", "lab")
MOUTH = np.array([-1.9, 0.0, 33.0])


def st(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


class Terrain:
    def __init__(s):
        b = open(os.path.join(TARGET, "terrain.hgt"), "rb").read()
        s.n, s.start, s.reach = struct.unpack("<Iff", b[4:16])
        s.h = np.frombuffer(b, "<f4", s.n * s.n, 16).reshape(s.n, s.n)

    def __call__(s, x, z):
        u, v = [np.clip((k - s.start) / s.reach, 0, s.n - 1.001) for k in (x, z)]
        i, j = u.astype(int), v.astype(int)
        u, v = u - i, v - j
        a = s.h[j, i] * (1 - u) + s.h[j, i + 1] * u
        return a * (1 - v) + (s.h[j + 1, i] * (1 - u) + s.h[j + 1, i + 1] * u) * v


def axis(s):
    x = MOUTH[0] + 7.0 * st(7, 24, s) + 0.5 * np.sin(s * 0.45) * st(3, 8, s)
    return np.stack([x, np.zeros_like(s), MOUTH[2] + s - 2.2 * st(9, 26, s)], -1)


def mesh(ns, nt):
    i = np.arange(ns - 1)[:, None] * nt + np.arange(nt - 1)[None]
    i = i.ravel()
    return np.concatenate([np.stack([i, i + 1, i + nt], -1), np.stack([i + 1, i + nt + 1, i + nt], -1)])


def normals(p, tris):
    n = np.zeros_like(p)
    f = np.cross(p[tris[:, 1]] - p[tris[:, 0]], p[tris[:, 2]] - p[tris[:, 0]])
    for k in range(3):
        np.add.at(n, tris[:, k], f)
    return n / np.linalg.norm(n, axis=1)[:, None].clip(1e-9)


def passage(g):
    s = np.concatenate([np.linspace(-1, 0, 190)[:-1], np.linspace(0, 27, 520)])
    t = np.linspace(0, 2 * np.pi, 460)
    S, T = np.meshgrid(s, t, indexing="ij")
    front = np.clip(-S, 0, 1)
    deep = np.maximum(S, 0)
    m = axis(deep.ravel()).reshape(*S.shape, 3)
    side, high = np.sin(T), np.cos(T)
    far = 1.95 + 0.5 * np.sin(deep * 0.37 + 1) + 1.1 * st(15, 21, deep)
    finish = np.sqrt(np.clip(1 - np.clip((deep - 22.5) / 4.5, 0, 1) ** 2, 1e-4, 1))
    far = far * finish + 15.0 * front**1.35
    height = (2.7 + 0.5 * np.sin(deep * 0.52) + 1.5 * st(15, 21, deep)) * finish + 13.0 * front**1.35
    p = m.copy()
    p[..., 0] += side * far
    p[..., 1] = 0.5 + np.where(high > 0, high * (height - 0.5), high * 1.3)
    p[..., 2] -= 1.6 * st(0, 0.35, front) * (1 - 0.5 * high)
    p[..., 1] += g(m[..., 0], np.maximum(m[..., 2], MOUTH[2]))
    q = p.reshape(-1, 3)
    tris = mesh(*S.shape)
    n = normals(q, tris)
    pose = q @ np.array([0.18, 1.0, 0.12])
    delay = noise(q, 0.35, 3, seed=1)
    stage = pose * 1.7 + 1.4 * delay
    edge = np.abs(stage - np.round(stage)) * 2
    coarse = noise(q, 0.42, 3, seed=2)
    block = 1 - np.abs(noise(q, (0.9, 1.5, 0.9), 3, seed=3)) * 2
    fine = noise(q, 3.1, 4, 0.55, seed=4)
    way = 0.62 * coarse + 0.24 * block + 0.16 * (st(0.0, 0.55, edge) - 0.6) + 0.085 * fine
    q = q + n * way[:, None] * (1 + 0.5 * front.ravel()[:, None])
    v = st(0.12, 0.5, front.ravel())[:, None]
    q = q + n * v * (2.6 * noise(q, 0.11, 3, seed=11) + 1.1 * noise(q, (0.3, 0.12, 0.3), 2, seed=12))[:, None]
    mm = m.reshape(-1, 3)
    bottom = g(q[:, 0], q[:, 2])
    across, over = q[:, 0] - mm[:, 0], q[:, 1] - bottom
    within = (np.abs(across) < 1.45) & (over < 2.6) & (over > 0.35) & (S.ravel() > -0.3)
    ceiling = within & (high.ravel() > 0.75)
    q[ceiling, 1] = bottom[ceiling] + 2.6 + 0.25 * (over[ceiling] - 2.6)
    wall = within & ~ceiling
    q[wall, 0] = mm[wall, 0] + np.sign(side.ravel()[wall]) * (1.45 + 0.2 * (np.abs(across[wall]) - 1.45))
    n = normals(q, tris)
    moss = st(0.25, 0.8, n[:, 1] + 0.5 * noise(q, 1.3, 3, seed=5)) * st(9, -1, S.ravel())
    chink = np.clip(0.75 + 0.5 * block - 0.35 * (1 - st(0, 0.3, edge)), 0.35, 1)
    colour = np.stack([chink, np.zeros_like(moss), 0.5 + 0.5 * noise(q, 0.6, 2, seed=6), moss], -1)
    return skraw.Part("picture_rock", q, n, tris, col=colour)


def ground(g):
    s = np.linspace(-0.9, 26.5, 460)
    b = np.linspace(-3.7, 3.7, 130)
    S, B = np.meshgrid(s, b, indexing="ij")
    m = axis(S.ravel()).reshape(*S.shape, 3)
    x, z = m[..., 0] + B, m[..., 2]
    q = np.stack([x, np.zeros_like(x), z], -1).reshape(-1, 3)
    h = g(q[:, 0], q[:, 2]) - 0.16 + 0.24 * st(-0.4, 1.8, S.ravel())
    h += 0.07 * noise(q, 0.8, 2, seed=8) + 0.028 * noise(q, 3.7, 3, seed=9)
    h += 0.12 * st(1.1, 2.4, np.abs(B.ravel()))
    q[:, 1] = h
    tris = mesh(*S.shape)[:, ::-1]
    n = normals(q, tris)
    if n[:, 1].mean() < 0:
        tris, n = tris[:, ::-1], -n
    wet = st(-0.1, 0.35, noise(q, 0.55, 2, seed=10) - 0.25 * st(0.5, 1.6, np.abs(B.ravel())))
    colour = np.stack([st(3.4, 1.4, np.abs(B.ravel())) * 0.4 + 0.6, 0 * wet, 0.5 + 0 * wet, wet], -1)
    return skraw.Part("picture_ground", q, n, tris, col=colour)


g = Terrain()
part = passage(g)
middle = axis(np.full(1, 12.0))[0] + [0, 1.4, 0]
near = np.linalg.norm(part.pos - middle, axis=1) < 4
if ((middle - part.pos[near]) * part.nrm[near]).sum(1).mean() < 0:
    part.tris, part.nrm = part.tris[:, ::-1], -part.nrm
skraw.write(os.path.join(TARGET, "models", "picture_cave.skraw"), [part])
skraw.write(os.path.join(TARGET, "models", "picture_ground.skraw"), [ground(g)])
k = np.linspace(0, np.pi, 17)
l = np.linspace(0, 2 * np.pi, 25)
K, L = np.meshgrid(k, l, indexing="ij")
ball = np.stack([np.sin(K) * np.cos(L), np.cos(K), np.sin(K) * np.sin(L)], -1).reshape(-1, 3)
for name in ("picture_lamp", "picture_lamp_cold"):
    lamp = skraw.Part(name, ball * [0.05, 0.07, 0.05], ball, mesh(17, 25)[:, ::-1])
    skraw.write(os.path.join(TARGET, "models", name + ".skraw"), [lamp])
for t in (0, 6, 12, 18, 23):
    p = axis(np.array([float(t)]))[0]
    print("middle after %2d m: x %.2f  y %.2f  z %.2f" % (t, p[0], g(p[:1], p[2:])[0], p[2]))
