import os, sys

os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")
import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
import skraw

Part = skraw.Part
TARGET = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "tests", "lab", "models")


def emit(name, parts):
    skraw.write(os.path.abspath(os.path.join(TARGET, name + ".skraw")), parts)


def normals(p, t):
    n = np.zeros_like(p)
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    for k in range(3):
        np.add.at(n, t[:, k], f)
    return n / np.linalg.norm(n, axis=1)[:, None].clip(1e-9)


def colour(n, ao=1.0, b=0.5, a=0.0):
    c = np.zeros((n, 4), np.float32)
    c[:, 0], c[:, 2], c[:, 3] = ao, b, a
    return c


def grid(mat, p, shut=(False, False), turn=False, way=None, col=None, smooth=True):
    nv, nu = p.shape[:2]
    i = np.arange(nv * nu).reshape(nv, nu)
    if shut[0]:
        i = np.concatenate([i, i[:1]], 0)
    if shut[1]:
        i = np.concatenate([i, i[:, :1]], 1)
    a, b, c, d = i[:-1, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, 1:].ravel(), i[1:, :-1].ravel()
    t = np.concatenate([np.stack([a, b, c], 1), np.stack([a, c, d], 1)])
    if turn:
        t = t[:, ::-1]
    q = p.reshape(-1, 3).astype(np.float64)
    if way is not None:
        t = t[~way.ravel()[t].any(1)]
    n = normals(q, t)
    c = colour(len(q)) if col is None else col.reshape(-1, 4)
    used = np.unique(t)
    new = np.full(len(q), -1)
    new[used] = np.arange(len(used))
    return Part(mat, q[used], n[used], new[t], col=c[used])


def turn(mat, profile, n=32, rag=None, middle=(0, 0, 0), **k):
    pr = np.asarray(profile, float)
    w = np.linspace(0, 2 * np.pi, n, endpoint=False)
    f = np.ones(n) if rag is None else rag(w)
    r = pr[:, :1] * f[None]
    p = np.stack([r * np.cos(w), np.repeat(pr[:, 1:], n, 1), -r * np.sin(w)], -1) + np.asarray(middle, float)
    return grid(mat, p, shut=(False, True), **k)


def train(mat, way, profile, upper=(0, 1, 0), shut=False, **k):
    w, pr = np.asarray(way, float), np.asarray(profile, float)
    t = np.gradient(w, axis=0)
    if shut:
        t = np.roll(w, -1, 0) - np.roll(w, 1, 0)
    t /= np.linalg.norm(t, axis=1)[:, None]
    s = np.cross(t, np.broadcast_to(np.asarray(upper, float), t.shape))
    s /= np.linalg.norm(s, axis=1)[:, None].clip(1e-6)
    h = np.cross(s, t)
    p = w[:, None] + s[:, None] * pr[None, :, :1] + h[:, None] * pr[None, :, 1:]
    x, y = pr.T
    links = (x * np.roll(y, -1) - y * np.roll(x, -1)).sum() > 0
    return grid(mat, p, shut=(shut, True), turn=bool(links), **k)


def circle(r, n=10):
    w = np.linspace(0, 2 * np.pi, n, endpoint=False)
    return np.stack([np.cos(w) * r, np.sin(w) * r], 1)


def casing(mat, a, b, bevel=0.004):
    a, b = np.minimum(a, b).astype(float), np.maximum(a, b).astype(float)
    m, h = (a + b) / 2, (b - a) / 2
    f = min(bevel, h.min() * 0.45)
    ps, ts, k = [], [], 0
    corners = {}
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (-1, 1):
                s = np.array([sx, sy, sz])
                for ax in range(3):
                    q = s * (h - f)
                    q[ax] = s[ax] * h[ax]
                    corners[(sx, sy, sz, ax)] = k
                    ps.append(m + q)
                    k += 1
    e = lambda s, ax: corners[(*s, ax)]
    four = []
    for ax in range(3):
        u, v = (ax + 1) % 3, (ax + 2) % 3
        for sg in (-1, 1):
            r = []
            for du, dv in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                s = [0, 0, 0]
                s[ax], s[u], s[v] = sg, du, dv
                r.append(e(s, ax))
            four.append(r)
        for su in (-1, 1):
            for sv in (-1, 1):
                s0, s1 = [0, 0, 0], [0, 0, 0]
                s0[ax], s1[ax] = -1, 1
                s0[u] = s1[u] = su
                s0[v] = s1[v] = sv
                four.append([e(s0, u), e(s1, u), e(s1, v), e(s0, v)])
    ts = [t for q in four for t in ([q[0], q[1], q[2]], [q[0], q[2], q[3]])]
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (-1, 1):
                ts.append([e((sx, sy, sz), i) for i in range(3)])
    p, t = np.array(ps), np.array(ts)
    n = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    inside = (n * (p[t].mean(1) - m)).sum(1) < 0
    t[inside] = t[inside][:, ::-1]
    n[inside] *= -1
    q = p[t].reshape(-1, 3)
    n = np.repeat(n / np.linalg.norm(n, axis=1)[:, None].clip(1e-12), 3, 0)
    return Part(mat, q, n, np.arange(len(q)).reshape(-1, 3))


def moved(part, m=np.eye(3), v=(0, 0, 0)):
    return Part(
        part.mat, part.pos @ np.asarray(m).T + np.asarray(v), part.nrm @ np.asarray(m).T, part.tris, col=part.col
    )


def rotation(y=0, x=0):
    a, b = np.radians(y), np.radians(x)
    ry = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
    rx = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
    return ry @ rx


def noises(u, v, seed, n=64):
    g = np.random.default_rng(seed).uniform(-1, 1, (n, n))
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    a, b = u - i, v - j
    a, b = a * a * (3 - 2 * a), b * b * (3 - 2 * b)
    h = lambda x, y: g[x % n, y % n]
    return (h(i, j) * (1 - a) + h(i + 1, j) * a) * (1 - b) + (h(i, j + 1) * (1 - a) + h(i + 1, j + 1) * a) * b


def rampart(u, v, seed, high=0.42, long=(0.55, 1.05)):
    r = np.random.default_rng(seed)
    layers = int(np.ceil(v.max() / high)) + 3
    k = np.clip(np.floor(v / high).astype(int), 0, layers - 1)
    fv = v / high - k
    deep, ao, chance = np.zeros_like(u), np.ones_like(u), np.zeros_like(u)
    u0 = u.min()
    for i in range(layers):
        m = k == i
        if not m.any():
            continue
        edge = np.concatenate([[-r.uniform(0, 1)], r.uniform(*long, 90)]).cumsum() + u0
        j = np.searchsorted(edge, u[m]) - 1
        a, b = edge[j], edge[j + 1]
        d = np.minimum(np.minimum(u[m] - a, b - u[m]), np.minimum(fv[m], 1 - fv[m]) * high)
        joint = np.clip(d / 0.028, 0, 1)
        joint = joint * joint * (3 - 2 * joint)
        off, tilt = r.uniform(-0.012, 0.012, 91), r.uniform(-0.02, 0.02, (91, 2))
        deep[m] = off[j] + tilt[j, 0] * (u[m] - a) + tilt[j, 1] * fv[m] * high - 0.022 * (1 - joint)
        ao[m] = 0.45 + 0.55 * joint
        chance[m] = r.uniform(0, 1, 91)[j]
    deep += noises(u * 3, v * 3, seed + 1) * 0.006 + noises(u * 11, v * 11, seed + 2) * 0.0025
    return deep, ao, chance
