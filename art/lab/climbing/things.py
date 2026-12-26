import os, sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from form import F
import woodgrain
from sdf import box, cone, cyl, ev, mesh, noise, smin, st, torus
from skraw import Part, write

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
M = ROOT + "/tests/lab/models/"
woodgrain.WOOD |= {"climbing_wood", "climbing_trunk"}


def colour(P, N, f, var=2.0, mask=None, far=(0.02, 0.07, 0.25)):
    ao = np.ones(len(P), F)
    for R in far:
        ao *= 0.55 + 0.45 * np.clip(ev(f, P + N * R) / R, 0, 1) ** 0.8
    m = np.zeros(len(P), F) if mask is None else mask
    return np.stack([ao.clip(0.2, 1), 0 * ao, 0.5 + 0.5 * noise(P, var, 3), m], 1)


def rope(name, long, r, joint, turn):
    ring, step = 15, 0.016
    n = int(round(long / step)) + 1
    y = np.linspace(0, long, n)
    a = np.arange(ring + 1) / ring * 2 * np.pi
    A, Y = np.meshgrid(a, y)
    w = 3 * (A - Y * 2 * np.pi / turn)
    R = r * (0.80 + 0.26 * np.abs(np.cos(w / 2)) ** 0.7)
    knot = np.exp(-(((Y - long + 0.16) / 0.035) ** 4))
    R = R * (1 + 1.5 * knot) + 0.3 * r * st(long - 0.09, long, Y) * (0.5 + 0.5 * np.sin(A * 5))
    P = np.stack([R * np.cos(A), -Y, R * np.sin(A)], -1).astype(F)
    dA, dY = np.gradient(P, axis=1), np.gradient(P, axis=0)
    N = np.cross(dA, dY)
    N *= np.sign((N * P * [1, 0, 1]).sum(-1, keepdims=True).mean())
    N /= np.linalg.norm(N, axis=-1)[..., None] + 1e-9
    m = ring + 1
    g = (np.arange(n - 1)[:, None] * m + np.arange(ring)[None]).ravel()
    T = np.concatenate([np.stack([g, g + 1, g + m], 1), np.stack([g + 1, g + m + 1, g + m], 1)])
    p, q = P.reshape(-1, 3), N.reshape(-1, 3)
    if (np.cross(p[T[:, 1]] - p[T[:, 0]], p[T[:, 2]] - p[T[:, 0]]) * q[T[:, 0]]).sum() < 0:
        T = T[:, ::-1]
    ao = 0.45 + 0.55 * np.abs(np.cos(w / 2))
    C = np.stack([ao, 0 * ao, 0.5 + 0.4 * np.sin(Y * 5 + A), 0.5 * knot], -1).reshape(-1, 4)
    uv = np.stack([A / (2 * np.pi) * 3, Y / (6 * r)], -1).reshape(-1, 2)
    k = int(round(long / joint)) + 1
    bones = [
        dict(name=f"spine_{i:02d}", parent=i - 1, pos=[0, 0 if i == 0 else -long / (k - 1), 0], rot=[0, 0, 0, 1])
        for i in range(k)
    ]
    x = (Y / long * (k - 1)).ravel()
    i = np.clip(np.floor(x), 0, k - 2)
    f = st(0, 1, (x - i).astype(F))
    J = np.stack([i, i + 1, 0 * i, 0 * i], 1)
    W = np.stack([1 - f, f, 0 * f, 0 * f], 1)
    write(M + name + ".skraw", [Part("climbing_rope", p, q, T, uv, C, J, W)], bones)


def ladder(high=4.6, wide=0.46, step=0.28, first=0.30, target=M + "climbing_ladder"):
    n = int((high - 0.25 - first) / step) + 1
    ys = [first + step * i for i in range(n)]
    b = wide / 2 + 0.035

    def wood(p):
        q = p + 0.012 * np.stack([noise(p, (0, 0.7, 0), 2, 0.5, s) for s in (1, 2, 3)], 1)
        d = cone(q, (-b, -0.25, 0), (-b, high, 0), 0.043, 0.036)
        d = np.minimum(d, cone(q, (b, -0.25, 0), (b, high, 0), 0.041, 0.037))
        for k, y in enumerate(ys):
            s = 0.006 * np.sin(k * 5.1)
            q = p + 0.004 * noise(p, 3, 2, 0.5, 11 + k)[:, None]
            e = cyl(q, (-b - 0.07, y + s, 0), (b + 0.07, y - s, 0), 0.019, 0.004)
            d = np.minimum(d, e)
        d = d + 0.0025 * noise(p, (26, 1.6, 26), 2, 0.5, 7)
        return d

    def cord(p):
        d = np.full(len(p), 9, F)
        for k, y in enumerate(ys):
            near = np.abs(p[:, 1] - y) < 0.09
            if not near.any():
                continue
            for x in (-b, b):
                for w in (-1, 1):
                    q = p[near] - np.array([x, y, 0], F)
                    v = q[:, 1] * 0.75 + w * q[:, 0] * 0.66
                    r = np.hypot(np.hypot(q[:, 0], q[:, 2]) - 0.046, np.clip(np.abs(v) - 0.012, 0, 1)) - 0.0065
                    d[near] = np.minimum(d[near], r)
        return d

    parts = []
    for mat, f, h in (("climbing_wood", wood, 0.011), ("climbing_cord", cord, 0.0055)):
        P, N, T = mesh(f, (-b - 0.12, -0.3, -0.09), (b + 0.12, high + 0.08, 0.09), h, B=8, grow=2.4)
        g = lambda p: np.minimum(wood(p), cord(p))
        parts.append(Part(mat, P, N, T, None, colour(P, N, g, 3.0)))
    write(target + ".skraw", parts)


def beam(long=8.4, r=0.17):
    def f(p):
        t = p[:, 0] / long + 0.5
        wheel = r * (1.12 - 0.22 * t)
        y = p[:, 1] + wheel + 0.03 * np.sin(p[:, 0] * 0.9) * np.sin(np.pi * t)
        z = p[:, 2] + 0.06 * np.sin(p[:, 0] * 0.7 + 1)
        a = np.arctan2(z, y)
        d = np.hypot(y, z) - wheel
        q = np.stack([p[:, 0] * 0.6, np.cos(a) * 1.4, np.sin(a) * 1.4], 1)
        d = d + 0.010 * noise(q, (1.2, 5, 5), 3, 0.5, 3) + 0.006 * np.abs(noise(q, (0.8, 14, 14), 2, 0.5, 4))
        for x, w in ((-2.6, 1.9), (-0.7, -2.0), (1.5, 2.4), (3.0, -1.5)):
            c = np.array([x, -r, 0], F)
            v = np.array([0.35, np.cos(w), np.sin(w)], F)
            d = smin(d, cone(p, c, c + v * (r + 0.13), 0.055, 0.035), 0.05)
        d = np.maximum(d, (p[:, 1] - 0.0) * 0.9)
        return np.maximum(d, np.abs(p[:, 0]) - long / 2 + 0.05 * noise(p, 6, 2))

    P, N, T = mesh(f, (-long / 2 - 0.1, -0.7, -0.5), (long / 2 + 0.1, 0.1, 0.5), 0.022, B=10, grow=2.4)
    moss = st(0.2, 0.9, N[:, 1]) * st(-0.1, 0.4, noise(P, 1.3, 4, 0.55, 9)) * st(0.05, 0.12, np.abs(P[:, 2]) + 0.05)
    write(M + "climbing_beam.skraw", [Part("climbing_trunk", P, N, T, None, colour(P, N, f, 1.0, moss))])


def rampart(wide=5.2, high=0.90, thick=0.46):
    R = np.random.RandomState(5)
    stones = []
    y = -0.35
    for h in (0.27, 0.25, 0.24, 0.27, 0.22):
        x = -wide / 2 - R.uniform(0, 0.3)
        while x < wide / 2:
            w = R.uniform(0.34, 0.72)
            upper = y + h > high - 0.02
            stones.append((x + w / 2, y + h / 2, w / 2 - 0.008, h / 2 - (0.0 if upper else 0.006), R.randint(1 << 30)))
            x += w
        y += h

    def f(p):
        d = np.full(len(p), 9, F)
        w = 0.012 * noise(p, 4, 3, 0.55, 3) + 0.03 * np.clip(noise(p, 2.1, 2, 0.5, 4) - 0.35, 0, 1)
        for x, y, a, b, k in stones:
            near = (np.abs(p[:, 0] - x) < a + 0.25) & (np.abs(p[:, 1] - y) < b + 0.25)
            if not near.any():
                continue
            r = np.random.RandomState(k)
            q = p[near] - np.array([x, y, r.uniform(-0.02, 0.02)], F)
            t = r.uniform(-0.03, 0.03)
            q = np.stack([q[:, 0] + t * q[:, 2], q[:, 1], q[:, 2] - t * q[:, 0]], 1)
            deep = thick / 2 + (0.03 if y + b > high - 0.03 else r.uniform(-0.03, 0.0))
            rough = w[near] * (0.35 if y + b > high - 0.03 else 1)
            d[near] = np.minimum(d[near], box(q, (0, 0, 0), (a, b, deep), 0.028) + rough)
        return d

    P, N, T = mesh(f, (-wide / 2 - 0.5, -0.4, -0.45), (wide / 2 + 0.7, high + 0.1, 0.45), 0.022, B=10, grow=2.4)
    moss = st(0.3, 0.9, N[:, 1]) * st(-0.2, 0.3, noise(P, 1.6, 4, 0.55, 9))
    moss = moss + 0.6 * st(0.25, -0.2, P[:, 1]) * st(-0.2, 0.4, noise(P, 2, 3))
    C = colour(P, N, f, 1.5, moss.clip(0, 1))
    for t in range(2):
        k = P[T].mean(1)[:, 0] < 0
        k = k if t == 0 else ~k
        v, i = np.unique(T[k], return_inverse=True)
        write(M + f"climbing_rampart{t}.skraw", [Part("climbing_rampart", P[v], N[v], i.reshape(-1, 3), None, C[v])])


def hook():
    from sdf import rot

    def f(p):
        d = torus(p, (0, 0.06, 0), 0.062, 0.013, rot("x", 90))
        d = smin(d, cyl(p, (0, 0.11, 0), (0, 0.42, 0), 0.017, 0.003), 0.012)
        d = np.minimum(d, cyl(p, (0, 0.17, 0), (0, 0.19, 0), 0.06, 0.006))
        return d + 0.0022 * noise(p, 40, 3)

    P, N, T = mesh(f, (-0.1, -0.05, -0.1), (0.1, 0.45, 0.1), 0.0055, B=8, grow=2.4)
    write(M + "climbing_hook.skraw", [Part("climbing_iron", P, N, T, None, colour(P, N, f, 9.0, None, (0.01, 0.03)))])


if __name__ == "__main__":
    os.makedirs(M, exist_ok=True)
    rope("climbing_rope", 7.4, 0.021, 0.2, 0.17)
    rope("climbing_leash", 13.0, 0.013, 0.25, 0.11)
    hook()
    beam()
    rampart()
    ladder()
