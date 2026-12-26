import numpy as np
from scipy.spatial import cKDTree

import human  # noqa: F401
import skraw
from sdf import V, ball, box, cyl, elbow, look, mesh, noise, occlusion, rot, smax, smin, torus

F = np.float32


class Torso:
    def __init__(s, p, n, w):
        s.p, s.n, s.w = p, n, w
        s.tree = cKDTree(p)
        s.grid = None

    def exact(s, q):
        a, i = s.tree.query(q, 5, workers=4)
        g = 1 / (a + 0.004) ** 2
        g /= g.sum(1, keepdims=True)
        d = ((q[:, None] - s.p[i]) * s.n[i]).sum(-1)
        return (d * g).sum(1).astype(F)

    def d(s, q):
        if s.grid is None:
            s.lo = s.p.min(0) - 0.08
            s.h = 0.005
            k = np.ceil((s.p.max(0) + 0.08 - s.lo) / s.h).astype(int) + 1
            g = s.lo + np.stack(np.meshgrid(*[np.arange(n) for n in k], indexing="ij"), -1).reshape(-1, 3) * s.h
            a, i = s.tree.query(g, 1, workers=4)
            v = (a * np.sign(((g - s.p[i]) * s.n[i]).sum(1))).astype(F)
            near = a < 0.07
            v[near] = s.exact(g[near])
            s.grid = v.reshape(k)
        from scipy.ndimage import map_coordinates

        return map_coordinates(s.grid, ((q - s.lo) / s.h).T, order=1, mode="nearest").astype(F)

    def weight(s, q, k=6):
        a, i = s.tree.query(q, k, workers=4)
        g = 1 / (a + 0.01) ** 2
        return human.four((s.w[i] * (g / g.sum(1, keepdims=True))[..., None]).sum(1))

    def spot(s, x, y, front):
        m = np.where(s.n[:, 2] * front > 0.2)[0]
        r = (s.p[m, 0] - x) ** 2 + (s.p[m, 1] - y) ** 2
        i = m[np.argsort(r)[:30]]
        n = s.n[i].mean(0)
        return s.p[i[0]] * [0, 0, 1] + [x, y, 0], n / np.linalg.norm(n)


def part(textile, f, lo, hi, h, wts, environment=None, rough=0.3):
    P, N, T = mesh(f, lo, hi, h)
    g = f if environment is None else (lambda p: np.minimum(f(p), environment(p)))
    C = np.zeros((len(P), 4), F)
    C[:, 0] = occlusion(g, P, N)
    k = 2.5 * h
    edge = np.clip(f(P - N * k) / -k, 0, 1)
    C[:, 2] = np.clip(0.42 + rough * noise(P, 9, 2, seed=3), 0, 1) + np.clip(0.9 - edge, 0, 0.6)
    J, W = wts(P)
    return skraw.Part(textile, P, N, T, None, C.clip(0, 1), J, W)


def rigid(w):
    return lambda P: (np.tile(w[0], (len(P), 1)), np.tile(w[1], (len(P), 1)))


def frame(n, turn=0.0):
    z = n / np.linalg.norm(n)
    y = np.array([0, 1.0, 0]) - z * z[1]
    y /= np.linalg.norm(y)
    R = np.stack([np.cross(y, z), y, z], 1).astype(F)
    return R @ rot("z", turn) if turn else R


def lok(p, c, R):
    return (p - c.astype(F)) @ R


def bag(c, R, g, flap=0.35, button=True):
    b, h, t = (x / 2 for x in g)

    def f(p):
        q = lok(p, c, R)
        z = t * (1.0 - 0.18 * np.clip(q[:, 1] / h, -1, 1))
        a = box(q, V(0, 0, t), V(b, h, t), 0.012) + (q[:, 2] - t) / t * (t - z) * 0.5
        a = a - 0.0022 * noise(p, 34, 2, seed=5)
        kl = box(q, V(0, h * (1 - flap), t * 1.03), V(b + 0.0022, h * flap, t * 1.03 + 0.0025), 0.010)
        kl = np.maximum(kl, -(q[:, 1] - h * (1 - 2 * flap)) - 0.004 * np.cos(q[:, 0] / b * 1.5))
        d = np.minimum(a, kl)
        if button:
            y = h * (1 - 1.75 * flap)
            d = np.minimum(d, box(q, V(0, y, t * 2.05), V(0.011, 0.022, 0.0035), 0.0025))
        for x in (-0.5, 0.5):
            d = np.minimum(d, box(q, V(x * b, -h * 0.2, t * 2.02), V(0.009, h * 0.85, 0.0022), 0.0015))
        return d

    r = float(np.linalg.norm([b, h, 2 * t])) + 0.02
    m = c + R[:, 2] * t
    return f, m - r, m + r


def vest(L):
    fold = lambda p: 0.0016 * noise(p, 26, 3, seed=8)

    def slab(p, front):
        d = L.d(p)
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2] * front
        upper = (
            1.425 - 0.10 * np.clip((x - 0.085) / 0.08, 0, 1) - 0.035 * np.clip((0.07 - x) / 0.07, 0, 1) * (front < 0)
        )
        r = smax(smax(x - 0.158, y - upper, 0.03), 1.085 - y, 0.03)
        r = np.maximum(r, -z + 0.0)
        a = np.abs(d - 0.017) - 0.014
        s = smax(a, r, 0.016) - fold(p)
        for yy in (1.13, 1.165, 1.20, 1.235, 1.27, 1.305):
            s = s + 0.0016 * np.exp(-(((y - yy) / 0.0022) ** 2))
        for xx in (0.0, 0.038, 0.076, 0.114):
            s = s + 0.0011 * np.exp(-(((x - xx) / 0.0018) ** 2)) * ((y > 1.12) & (y < 1.31))
        return s

    def strap(p):
        d = L.d(p)
        x, y = np.abs(p[:, 0]), p[:, 1]
        a = np.abs(d - 0.009) - 0.0065
        r = smax(np.abs(y - 1.165) - 0.052, 0.10 - x, 0.01)
        r = np.maximum(r, x - 0.24)
        s = smax(a, r, 0.006) - fold(p) * 0.6
        for yy in (1.135, 1.165, 1.195):
            s = s + 0.0012 * np.exp(-(((y - yy) / 0.002) ** 2))
        return s

    def shoulder(p):
        d = L.d(p)
        x, y = np.abs(p[:, 0]), p[:, 1]
        a = np.abs(d - 0.013) - 0.009
        r = smax(np.abs(x - 0.098 - 0.02 * (y - 1.4)) - 0.030, 1.36 - y, 0.01)
        return smax(a, r, 0.010) - fold(p)

    return lambda p: np.minimum(np.minimum(np.minimum(slab(p, -1), slab(p, 1)), strap(p)), shoulder(p))


def belt(L):
    def f(p):
        d, y = L.d(p), p[:, 1]
        m = 1.005 + 0.012 * p[:, 2] / 0.15
        a = smax(np.abs(d - 0.006) - 0.004, np.abs(y - m) - 0.024, 0.004)
        a = np.maximum(a, np.abs(p[:, 0]) - 0.26)
        s = np.minimum(a, box(p, V(0, 1.004, L.spot(0, 1.004, -1)[0][2] - 0.013), V(0.026, 0.021, 0.006), 0.004))
        return s

    return f


def headgear(k):
    def hood(p):
        q = p - k
        fa = 0.0035 * noise(p * V(1, 0.45, 1), 24, 3, seed=2) + 0.003 * np.sin(
            q[:, 1] * 95 + 5 * noise(p, 7, 2, seed=4)
        )
        a = elbow(q, V(0, -0.005, 0.012), V(0.121, 0.142, 0.135))
        a = np.abs(a + fa * 0.6) - 0.0050
        opened = elbow(q, V(0, -0.02, -0.12), V(0.088, 0.125, 0.125))
        a = smax(a, -opened, 0.012)
        a = np.maximum(a, -q[:, 1] - 0.13)
        w = V(0, -0.175, 0.045)
        t = torus(q, w, 0.088, 0.036, rot("x", -14), sq=(1.15, 1.0))
        t2 = torus(q, w + V(0, -0.035, 0.0), 0.112, 0.030, rot("x", -17), sq=(1.18, 1.0))
        t = smin(t, t2, 0.012) - fa * 1.7
        return smin(a, t, 0.02)

    H = V(0, 0.028, 0.008)

    def shell(q):
        b = elbow(q, H, V(0.137, 0.122, 0.157))
        return b

    def rand(q):
        return -0.030 - 0.028 * np.clip(q[:, 2] / 0.15, -0.9, 1) - 0.012 * np.clip(np.abs(q[:, 0]) / 0.13, 0, 1)

    def helm(p):
        q = p - k
        y = q[:, 1] - rand(q)
        off = 0.020 * np.clip(1 - y / 0.035, 0, 1) ** 2
        b = shell(q) - off
        a = smax(np.abs(b + 0.003) - 0.0045, -y, 0.002)
        roll = np.sqrt(b * b + y * y) - 0.0048
        d = np.minimum(a, roll)
        for s in (-1, 1):
            for z in (-0.07, 0.075):
                n = V(s * 0.121, 0.03, z)
                d = np.minimum(d, ball(q, n * 0.985 + H * 0.1, 0.0065))
        return d

    def band(p):
        q = p - k
        b = shell(q)
        y = q[:, 1] - rand(q)
        off = 0.020 * np.clip(1 - y / 0.035, 0, 1) ** 2
        a = np.abs(b - off - 0.0010) - 0.0024
        r = np.abs(q[:, 0] - 0.0) - 0.021
        r = np.maximum(r, 0.006 - y)
        return np.maximum(np.maximum(a, r), 0.004 * (noise(p, 45, 3, seed=9) - 0.22))

    def lamp(p):
        q = p - k
        c = V(0.128, 0.052, -0.055)
        R = look((0.12, 0.03, -1))
        g = (q - c) @ R
        d = cyl(g, V(0, -0.045, 0), V(0, 0.028, 0), 0.0145, 0.002)
        d = np.minimum(d, cyl(g, V(0, 0.022, 0), V(0, 0.044, 0), 0.019, 0.002))
        d = np.maximum(d, -cyl(g, V(0, 0.038, 0), V(0, 0.06, 0), 0.0155))
        d = np.minimum(d, box(g, V(-0.014, 0, 0), V(0.008, 0.018, 0.011), 0.002))
        return d

    return hood, helm, band, lamp
