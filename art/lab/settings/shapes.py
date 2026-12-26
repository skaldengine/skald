import numpy as np


def smooth(pos, tris):
    n = np.zeros_like(pos)
    f = np.cross(pos[tris[:, 1]] - pos[tris[:, 0]], pos[tris[:, 2]] - pos[tris[:, 0]])
    for k in range(3):
        np.add.at(n, tris[:, k], f)
    _, g = np.unique(np.round(pos, 5), axis=0, return_inverse=True)
    g = g.ravel()
    s = np.zeros((g.max() + 1, 3))
    np.add.at(s, g, n)
    n = s[g]
    return n / np.linalg.norm(n, axis=1, keepdims=True).clip(1e-12)


def together(parts):
    p, n, t, k = [], [], [], 0
    for a, b, c in parts:
        p.append(a), n.append(b), t.append(c + k)
        k += len(a)
    return np.concatenate(p), np.concatenate(n), np.concatenate(t)


def grid(p, shut_u=False, shut_v=False):
    u, v = p.shape[:2]
    i, j = np.meshgrid(np.arange(u - (not shut_u)), np.arange(v - (not shut_v)), indexing="ij")
    i2, j2 = (i + 1) % u, (j + 1) % v
    a, b, c, d = (x.ravel() for x in (i * v + j, i2 * v + j, i2 * v + j2, i * v + j2))
    return np.concatenate([np.stack([a, b, c], 1), np.stack([a, c, d], 1)]).astype(np.uint32)


def rotate(profile, n=64, edgy=None):
    r, y = np.array(profile, float).T
    w = np.linspace(0, 2 * np.pi, n, endpoint=False)
    k = np.ones(n)
    if edgy:
        s = np.pi / edgy
        k = np.cos(s) / np.cos((w + s) % (2 * s) - s)
    x = np.stack([np.cos(w) * k, np.zeros(n), np.sin(w) * k], -1)
    pos = x[None] * r[:, None, None]
    pos[..., 1] = y[:, None]
    t = grid(pos, shut_v=True)
    pos = pos.reshape(-1, 3)
    return pos, smooth(pos, t), t


def cuboid(middle, half, bevel, rng=None, wobble=0.0):
    h, f = np.array(half, float), bevel
    corners, areas = [], []
    v = np.array([[sx, sy, sz] for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)], float)
    if rng is not None:
        v_down = rng.uniform(-wobble, wobble, (8, 3))
    else:
        v_down = np.zeros((8, 3))
    for i, s in enumerate(v):
        for a in range(3):
            p = s * (h - f)
            p[a] = s[a] * h[a]
            corners.append(p + v_down[i])
    e = np.array(corners)
    nr = lambda i, a: i * 3 + a
    ix = lambda sx, sy, sz: (sx > 0) * 4 + (sy > 0) * 2 + (sz > 0)
    for a in range(3):
        b, c = (a + 1) % 3, (a + 2) % 3
        for s in (-1, 1):
            q = []
            for sb, sc in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                z = [0, 0, 0]
                z[a], z[b], z[c] = s, sb, sc
                q.append(nr(ix(*z), a))
            areas.append(q if s > 0 else q[::-1])
        for sb in (-1, 1):
            for sc in (-1, 1):
                z0, z1 = [0, 0, 0], [0, 0, 0]
                z0[a], z1[a] = -1, 1
                z0[b] = z1[b] = sb
                z0[c] = z1[c] = sc
                q = [nr(ix(*z0), b), nr(ix(*z1), b), nr(ix(*z1), c), nr(ix(*z0), c)]
                areas.append(q if sb * sc < 0 else q[::-1])
    t = []
    for q in areas:
        t += [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]
    for i, s in enumerate(v):
        q = [nr(i, 0), nr(i, 1), nr(i, 2)]
        t.append(q if s.prod() > 0 else q[::-1])
    t = np.array(t, np.uint32)
    m = e[t].mean(1)
    nf = np.cross(e[t[:, 1]] - e[t[:, 0]], e[t[:, 2]] - e[t[:, 0]])
    turn = (nf * m).sum(1) < 0
    t[turn] = t[turn][:, ::-1]
    pos = e[t].reshape(-1, 3)
    n = np.repeat(np.cross(pos[1::3] - pos[::3], pos[2::3] - pos[::3]), 3, axis=0)
    n /= np.linalg.norm(n, axis=1, keepdims=True).clip(1e-12)
    return pos + np.array(middle, float), n, np.arange(len(pos), dtype=np.uint32).reshape(-1, 3)


def hoop(r, wide, thick, bevel=0.006, n=160, notches=0, deep=0.004):
    b, d, f = wide / 2, thick / 2, bevel
    q = [(d, -b + f), (d, b - f), (d - f, b), (-d + f, b), (-d, b - f), (-d, -b + f), (-d + f, -b), (d - f, -b)]
    w = np.linspace(0, 2 * np.pi, n, endpoint=False)
    parts = []
    for i in range(len(q)):
        (r0, y0), (r1, y1) = q[i], q[(i + 1) % len(q)]
        p = np.zeros((2, n, 3))
        for k, (rr, yy) in enumerate(((r0, y0), (r1, y1))):
            p[k, :, 0], p[k, :, 1], p[k, :, 2] = np.cos(w) * (r + rr), yy, np.sin(w) * (r + rr)
        t = grid(p, shut_v=True)
        p = p.reshape(-1, 3)
        nn = np.zeros_like(p)
        nr, ny = y1 - y0, r0 - r1
        nn[:, 0], nn[:, 1], nn[:, 2] = np.cos(np.tile(w, 2)) * nr, ny, np.sin(np.tile(w, 2)) * nr
        nn /= np.linalg.norm(nn, axis=1, keepdims=True)
        f0 = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
        turn = (f0 * nn[t[:, 0]]).sum(1) < 0
        t[turn] = t[turn][:, ::-1]
        parts.append((p, nn, t))
    for k in range(notches):
        a = 2 * np.pi * k / notches
        long = b * (0.8 if k % 5 == 0 else 0.42)
        p, nn, t = cuboid((0, 0, 0), (deep, long * 0.5, 0.0035), 0.001)
        p = p + [r + d + deep * 0.6, b * 0.9 - long * 0.5, 0]
        c, s = np.cos(a), np.sin(a)
        m = np.array([[c, 0, -s], [0, 1, 0], [s, 0, c]])
        parts.append((p @ m.T, nn @ m.T, t))
    return together(parts)


def ball(r, n=64):
    v = np.linspace(0, np.pi, n // 2 + 1)
    pos, nrm, t = rotate([(r * np.sin(a), -r * np.cos(a)) for a in v], n)
    return pos, pos / np.linalg.norm(pos, axis=1, keepdims=True).clip(1e-9), t


def tip(part, yaw=0.0, nick=0.0, roll=0.0, about=(0, 0, 0)):
    p, n, t = part
    a, b, c = np.radians([yaw, nick, roll])
    y = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
    x = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
    z = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]])
    m = y @ x @ z
    return p @ m.T + np.array(about, float), n @ m.T, t
