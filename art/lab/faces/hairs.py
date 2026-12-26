import numpy as np
from scipy.interpolate import LinearNDInterpolator, NearestNDInterpolator
from scipy.spatial import cKDTree

from gaze import normals
from chart import noise
from head import MIDDLE, soft

rng = np.random.default_rng(21)
one = lambda v: v / np.linalg.norm(v, axis=-1, keepdims=True).clip(1e-9)


class Skin:
    def __init__(s, k):
        q = k["quads"][..., 0]
        s.p, s.t = k["p"], np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
        s.n = normals(s.p, s.t)
        a, b, c = (s.p[s.t[:, i]] for i in range(3))
        s.middle, s.area = (a + b + c) / 3, np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2
        outside = (s.p[:, 2] > -99) & ~(
            (np.abs(s.p[:, 0]) < 3.4) & (s.p[:, 1] < -0.6) & (s.p[:, 1] > -5.7) & (s.p[:, 2] < 8.6)
        )
        s.tree = cKDTree(s.p[outside])
        s.nr = np.flatnonzero(outside)

    def sowing(s, density, je_cm2):
        w = s.area * density(s.middle, s.n[s.t[:, 0]])
        n = int(w.sum() * je_cm2)
        i = rng.choice(len(w), n, p=w / w.sum())
        r = rng.random((n, 2))
        r[r.sum(1) > 1] = 1 - r[r.sum(1) > 1]
        g = np.c_[1 - r.sum(1), r]
        mix = lambda a: (a[s.t[i]] * g[..., None]).sum(1)
        return mix(s.p), one(mix(s.n)), s.t[i, g.argmax(1)]

    def outward(s, q, spacing):
        d, i = s.tree.query(q)
        i = s.nr[i]
        deep = ((q - s.p[i]) * s.n[i]).sum(1)
        near = d < 3
        return q + np.where(near, np.maximum(spacing - deep, 0), 0)[:, None] * s.n[i]


def grow(
    h, p, n, crest, long, limbs=9, stiff=0.75, fall=0.25, frizzy=0.15, tuft=0.6, je=14, start=0.35, thick=0.12
):
    l = (long / limbs)[:, None]
    d = one(n * start + crest * (1 - start))
    q, out = p.copy(), [p]
    for k in range(limbs):
        t = (k + 1) / limbs
        w = np.stack([noise(q[None] * 0.9, 1.0, 2, 300 + a)[0] for a in range(3)], 1)
        target = crest * stiff + np.array([0, -1.0, 0]) * fall * (0.4 + t) + w * frizzy * 2.2
        d = one(d * 0.55 + one(target) * 0.45)
        q = q + d * l
        q = h.outward(q, thick * (0.6 + t))
        out.append(q)
    out = np.stack(out, 1)
    guide = rng.choice(len(p), max(1, len(p) // je), replace=False)
    f = guide[cKDTree(p[guide]).query(p)[1]]
    t = np.linspace(0, 1, limbs + 1)[None, :, None]
    finish = out[f] + (p - p[f])[:, None] * (1 - 0.75 * t) + rng.normal(0, 0.10, (len(p), 1, 3)) * t
    return out + (finish - out) * tuft * soft(t * 1.3)


def maps(h, lines, root, n, wide, columns=range(7), turn=0.6, pointed=0.30, filled=None):
    N, G = lines.shape[:2]
    d = one(np.gradient(lines, axis=1))
    origin = one(lines - lines.mean((0, 1)) * [1, 0.6, 1])
    nr = one(n[:, None] * 0.55 + origin * 0.45)
    side = one(np.cross(d, nr))
    w = rng.normal(0, turn, N)[:, None, None]
    side = side * np.cos(w) + np.cross(d, side) * np.sin(w)
    t = np.linspace(0, 1, G)
    b = (
        (np.asarray(wide) * rng.uniform(0.7, 1.25, N))[:, None]
        * (1 - (1 - pointed) * t**2)
        * (0.75 + 0.25 * soft(t * 5))
    )
    corner = np.stack([lines - side * b[..., None] / 2, lines + side * b[..., None] / 2], 2)
    sp = rng.choice(list(columns), N)
    flip = rng.random(N) < 0.5
    u = np.stack([sp + np.where(flip, 0.98, 0.02), sp + np.where(flip, 0.02, 0.98)], 1) / 8
    uv = np.stack([np.repeat(u[:, None], G, 1), np.repeat(np.repeat(t[None, :, None], N, 0), 2, 2) * 0.98 + 0.01], -1)
    nn = np.repeat(nr[:, :, None], 2, 2) + np.stack([-side, side], 2) * 0.25
    ao = np.clip(0.38 + 0.62 * soft(t * 2.2), 0, 1)[None] * rng.uniform(0.72, 1, N)[:, None]
    chance = np.repeat(rng.beta(2.2, 2.0, N)[:, None], G, 1)
    col = np.stack([ao, 0 * ao, chance, 0 * ao], -1)
    col = np.repeat(col[:, :, None], 2, 2)
    q = np.arange(G - 1)
    f = np.concatenate([np.stack([2 * q, 2 * q + 1, 2 * q + 3], 1), np.stack([2 * q, 2 * q + 3, 2 * q + 2], 1)])
    tris = (f[None] + (np.arange(N) * G * 2)[:, None, None]).reshape(-1, 3)
    return dict(
        p=corner.reshape(-1, 3),
        n=one(nn).reshape(-1, 3),
        uv=uv.reshape(-1, 2),
        col=col.reshape(-1, 4),
        t=tris,
        root=np.repeat(root, G * 2),
        run=np.repeat(np.repeat(t[None], N, 0).ravel(), 2),
    )


def direction(p, x, y, z):
    s = np.sign(p[:, 0])
    return one(
        np.stack([np.broadcast_to(a, len(p)) * (s if i == 0 else 1) for i, a in enumerate((x, y, z))], 1).astype(float)
    )


def singles(h, wo, je_cm2, crest, long):
    p, n, w = h.sowing(wo, je_cm2)
    k = one(direction(p, *crest) + rng.normal(0, 0.16, (len(p), 3)))
    l = grow(h, p, n, k, rng.uniform(*long, len(p)), 7, 0.8, 0.4, 0.45, 0.35, 12, 0.3, 0.2)
    return maps(h, l, w, n, 0.017, [7], 1.2, 0.3)


def beard(h):
    def wo(p, n):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        edge = np.interp(x, [0, 2.4, 3.2, 5.0, 6.4, 7.1, 7.6], [-4.95, -4.8, -3.3, -2.6, -0.9, 2.2, 3.4])
        a = soft((edge - y) / 0.55) * soft((y + 9.6) / 1.2) * (z > 1.9 - 0.25 * np.clip(-y - 2, 0, 9)) * (z > -0.5)
        ear = (x > 7.3) & (z < 2.6)
        lip = (x < 2.5) & (y > -5.0)
        return a * ~ear * ~lip * (0.35 + 0.65 * soft((edge - y) / 1.6))

    p, n, w = h.sowing(wo, 27)
    x, y = np.abs(p[:, 0]), p[:, 1]
    front = np.exp(-((x / 3.0) ** 2)) * soft((-y - 3.5) / 2.5)
    long = 2.6 + 4.0 * soft((-y - 0.5) / 4) + 8.0 * front
    long *= rng.uniform(0.62, 1.15, len(p))
    crest = direction(p, 0.16 - 0.10 * soft(x / 5), -1.0, 0.16 + 0.10 * front)
    l = grow(h, p, n, crest, long, 9, 0.75, 0.42, 0.50, 0.62, 13, 0.42, 0.18)
    return together([maps(h, l, w, n, 0.40), singles(h, wo, 5, crest=(0.12, -1, 0.3), long=(3, 9))])


def moustache(h):
    def wo(p, n):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        upper, bottom = -1.55 - 0.16 * x**1.5, -3.02 - 0.11 * x**2 + 0.12 * np.exp(-((x / 0.35) ** 2))
        return (y < upper) * (y > bottom) * (x < 3.0) * (z > 8.5) * (0.55 + 0.45 * soft(x / 0.6))

    p, n, w = h.sowing(wo, 105)
    x = np.abs(p[:, 0])
    crest = direction(p, 0.55 + 0.35 * soft(x / 1.5), -0.85, 0.22)
    long = (2.0 + 2.6 * soft(x / 2.0)) * rng.uniform(0.7, 1.15, len(p))
    l = grow(h, p, n, crest, long, 7, 0.8, 0.30, 0.22, 0.45, 11, 0.40, 0.12)
    return together([maps(h, l, w, n, 0.26), singles(h, wo, 20, crest=(0.6, -0.7, 0.4), long=(1.5, 4))])


def fly(h):
    def wo(p, n):
        return np.exp(-(((np.abs(p[:, 0])) / 1.3) ** 4)) * (p[:, 1] < -4.75) * (p[:, 1] > -5.6) * (p[:, 2] > 8.5)

    p, n, w = h.sowing(wo, 45)
    l = grow(h, p, n, direction(p, 0.1, -1, 0.35), rng.uniform(2, 4.5, len(p)), 6, 0.8, 0.3, 0.2, 0.5, 9, 0.4, 0.15)
    return maps(h, l, w, n, 0.26)


def brows(h):
    def wo(p, n):
        x, y = np.abs(p[:, 0]), p[:, 1]
        m = np.interp(x, [0.9, 1.6, 2.6, 3.8, 4.9, 5.7], [5.35, 5.65, 5.98, 6.05, 5.65, 5.0])
        b = np.interp(x, [0.9, 1.6, 3.6, 5.7], [0.30, 0.42, 0.36, 0.16])
        return np.exp(-(((y - m) / b) ** 4)) * (x > 0.95) * (x < 5.7) * (p[:, 2] > 5)

    p, n, w = h.sowing(wo, 170)
    x = np.abs(p[:, 0])
    a = np.interp(x, [0.9, 1.5, 3.4, 5.6], [1.35, 0.85, 0.25, -0.45]) + rng.normal(0, 0.28, len(p))
    crest = direction(p, np.cos(a), np.sin(a), 0.30)
    long = np.interp(x, [0.9, 2, 4.4, 5.7], [0.9, 1.35, 1.7, 1.1]) * rng.uniform(0.6, 1.35, len(p))
    l = grow(h, p, n, crest, long, 6, 0.9, 0.20, 0.30, 0.35, 8, 0.42, 0.06)
    fine = singles(h, wo, 60, crest=(0.8, 0.35, 0.5), long=(0.8, 2.2))
    return together([maps(h, l, w, n, 0.105, range(3, 7), 0.8), fine])


def wreath(h):
    def wo(p, n):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        angle = np.degrees(np.arctan2(x, -(z + 0.5)))
        upper = np.interp(angle, [0, 50, 85, 105, 118], [7.4, 7.0, 5.9, 5.2, 4.4])
        bottom = np.interp(angle, [0, 50, 80, 95, 118], [-5.4, -5.0, 3.4, 3.8, 2.0])
        ear = ((x > 7.55) & (y < 3.9) & (z > -2.2) & (z < 2.8)) | ((z > 0.2) & (y < 4.6))
        return soft((upper - y) / 1.3) * soft((y - bottom) / 0.7) * (angle < 118) * ~ear

    p, n, w = h.sowing(wo, 15)
    side = soft((p[:, 2] + 4) / 5)
    crest = direction(p, 0.18, -1.0, -0.42 * side - 0.12)
    long = (4.6 + 2.8 * soft((-p[:, 2]) / 6)) * rng.uniform(0.6, 1.2, len(p))
    l = grow(h, p, n, crest, long, 8, 0.8, 0.35, 0.36, 0.60, 12, 0.32, 0.20)
    return together([maps(h, l, w, n, 0.40), singles(h, wo, 4, crest=(0.25, -1, -0.4), long=(3, 7))])


def lashes(k):
    H, r, t, uv = 14062, k["rest"], k["rest_t"], k["rest_uv"]
    out = []
    for a, b, s in ((25351 - H, 26035 - H, "l"), (26035 - H, 26719 - H, "r")):
        m = ((t >= a) & (t < b)).all(1)
        T, U = t[m] - a, uv[m]
        parents = np.arange(b - a)
        for _ in range(60):
            for i in range(3):
                j = T[:, (i + 1) % 3]
                lo = np.minimum(parents[T[:, i]], parents[j])
                np.minimum.at(parents, T[:, i], lo)
                np.minimum.at(parents, j, lo)
        for e in np.unique(parents):
            i = np.unique(T[parents[T[:, 0]] == e])
            u = np.zeros((b - a, 2))
            u[T.ravel()] = U.reshape(-1, 2)
            u, p = u[i], r[a:b][i]
            d = np.linalg.norm(p - MIDDLE[s], axis=1)
            u = (u - u.min(0)) / np.ptp(u, axis=0).clip(1e-6)
            c = [np.corrcoef(u[:, j], d)[0, 1] for j in (0, 1)]
            q = int(np.abs(c[1]) > np.abs(c[0]))
            v = np.stack([u[:, 1 - q], u[:, q] if c[q] > 0 else 1 - u[:, q]], 1)
            lin, near = LinearNDInterpolator(v, p), NearestNDInterpolator(v, i)
            upper = p[:, 1].mean() > MIDDLE[s][1] - 0.15
            n = 58 if upper else 26
            x = np.sort(rng.uniform(0.02, 0.98, n))
            g = np.linspace(0.0, 1, 6)[None] * rng.uniform(0.6, 0.95, (n, 1))
            train = x[:, None] + rng.normal(0, 0.018, (n, 1)) * g
            l = lin(np.stack([train.clip(0.01, 0.99), g.clip(0.01, 0.99)], -1))
            ok = np.isfinite(l).all((1, 2))
            nn = np.repeat(one(p.mean(0) - MIDDLE[s])[None], ok.sum(), 0)
            out.append(
                maps(None, l[ok], near(np.stack([x, 0 * x], 1))[ok] + a, nn, 0.022 if upper else 0.016, [7], 0.3, 0.12)
            )
    return together(out)


def together(parts):
    off = np.cumsum([0] + [len(e["p"]) for e in parts])
    o = {k: np.concatenate([e[k] for e in parts]) for k in parts[0] if k != "t"}
    o["t"] = np.concatenate([e["t"] + a for e, a in zip(parts, off)])
    return o


def every(k):
    h = Skin(k)
    return dict(beard=together([beard(h), moustache(h), fly(h), wreath(h)]), brows=brows(h), lashes=lashes(k))


if __name__ == "__main__":
    from PIL import Image
    from gaze import shot

    k = np.load("cache/faces/head.npz")
    o, h = every(k), Skin(k)
    for n, e in o.items():
        print(n, len(e["t"]), "triangles")
    everything = together(list(o.values()))
    p = np.concatenate([h.p, everything["p"]])
    t = np.concatenate([h.t, everything["t"] + len(h.p)])
    c = np.concatenate(
        [
            np.full((len(h.p), 3), [0.62, 0.42, 0.33]),
            everything["col"][:, [0, 0, 0]] * 0.8 * (0.7 + 0.5 * everything["col"][:, 2:3]),
        ]
    )
    n = np.concatenate([h.n, everything["n"]])
    Image.fromarray(np.concatenate([shot(p, t, y, (640, 1000), 27, (0, -3, 0), c, n) for y in (0, 40, 90)], 1)).save(
        "cache/faces/hairs.png"
    )
