import numpy as np

F = np.float64


def edges(q):
    e = np.stack([q, np.roll(q, -1, 1)], -1).reshape(-1, 2)
    e.sort(1)
    u, inv = np.unique(e, axis=0, return_inverse=True)
    return u, inv.reshape(-1, 4)


def fine(p, q, lin=(), smooth=True):
    e, egg = edges(q)
    n, k = len(p), len(e)
    fp = p[q].mean(1)
    middle = p[e].mean(1)
    number = np.bincount(egg.ravel(), minlength=k)
    ep = middle.copy()
    new = p.copy()
    if smooth:
        s = np.zeros((k, 3))
        np.add.at(s, egg.ravel(), np.repeat(fp, 4, 0))
        inside = number == 2
        ep[inside] = (middle[inside] * 2 + s[inside]) / 4
        val = np.bincount(q.ravel(), minlength=n).astype(F)
        Q = np.zeros((n, 3))
        np.add.at(Q, q.ravel(), np.repeat(fp, 4, 0))
        R = np.zeros((n, 3))
        ne = np.zeros(n)
        for i in (0, 1):
            np.add.at(R, e[:, i], middle)
            np.add.at(ne, e[:, i], 1)
        rand = np.zeros(n, bool)
        rand[e[number != 2].ravel()] = True
        m = (val > 2) & ~rand
        v = val[m, None]
        new[m] = (Q[m] / v + 2 * R[m] / ne[m, None] + (v - 3) * p[m]) / v
        B = np.zeros((n, 3))
        nb = np.zeros(n)
        re = e[number == 1]
        for i in (0, 1):
            np.add.at(B, re[:, i], p[re[:, 1 - i]])
            np.add.at(nb, re[:, i], 1)
        m = nb == 2
        new[m] = p[m] * 0.75 + B[m] / 8
    P = np.concatenate([new, ep, fp])
    L = [np.concatenate([a, a[e].mean(1), a[q].mean(1)]) for a in lin]
    f = np.arange(len(q)) + n + k
    q2 = np.concatenate([np.stack([q[:, i], egg[:, i] + n, f, egg[:, i - 1] + n], 1) for i in range(4)])
    return P, q2, L


def fine_uv(t, tq):
    e, egg = edges(tq)
    n, k = len(t), len(e)
    T = np.concatenate([t, t[e].mean(1), t[tq].mean(1)])
    f = np.arange(len(tq)) + n + k
    return T, np.concatenate([np.stack([tq[:, i], egg[:, i] + n, f, egg[:, i - 1] + n], 1) for i in range(4)])


def only(q, *fields):
    i, j = np.unique(q, return_inverse=True)
    return j.reshape(q.shape), [f[i] for f in fields]


def three(q):
    t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    return t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]


def normals(p, t):
    n = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    o = np.zeros_like(p)
    for i in range(3):
        np.add.at(o, t[:, i], n)
    return o / np.linalg.norm(o, axis=1, keepdims=True).clip(1e-12)


def neighbours(q, n):
    from scipy.sparse import coo_matrix

    e, _ = edges(q)
    e = e[e[:, 0] != e[:, 1]]
    A = coo_matrix((np.ones(len(e) * 2), (np.r_[e[:, 0], e[:, 1]], np.r_[e[:, 1], e[:, 0]])), (n, n)).tocsr()
    from scipy.sparse import diags

    return diags(1 / np.asarray(A.sum(1)).ravel().clip(1)) @ A


def smoothen(p, q, rounded, k=0.5, firm=None):
    A = neighbours(q, len(p))
    for _ in range(rounded):
        d = (A @ p - p) * k
        p = p + (d if firm is None else d * (1 - firm)[:, None])
    return p


def corners(p, n, q, t, tq, fields=()):
    a = np.stack([q.ravel(), tq.ravel()], 1)
    u, inv = np.unique(a, axis=0, return_inverse=True)
    return p[u[:, 0]], n[u[:, 0]], t[u[:, 1]], three(inv.reshape(-1, 4)), [f[u[:, 0]] for f in fields]


def gaze(file, parts, views=("front", "side", "behind"), height=900, middle=None, span=None):
    from PIL import Image

    P = np.concatenate([x[0] for x in parts])
    off = np.cumsum([0] + [len(x[0]) for x in parts])
    T = np.concatenate([x[1] + o for x, o in zip(parts, off)]).astype(int)
    C = np.concatenate([np.tile(np.array(x[2], F), (len(x[1]), 1)) for x in parts])
    N = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    N /= np.linalg.norm(N, axis=1, keepdims=True).clip(1e-12)
    c = (P.min(0) + P.max(0)) / 2 if middle is None else np.array(middle, F)
    sp = (P.max(0) - P.min(0)).max() * 1.05 if span is None else span
    A = dict(
        front=([-1, 0, 0], [0, 1, 0]), behind=([1, 0, 0], [0, 1, 0]), side=([0, 0, -1], [0, 1, 0]),
        links=([0, 0, 1], [0, 1, 0]), upper=([1, 0, 0], [0, 0, -1]), bottom=([-1, 0, 0], [0, 0, -1]),
        slanted=([-0.8, 0, -0.6], [0.18, 0.95, -0.25]), eye=([1, 0, 0], [0, 0.97, -0.25]),
    )  # fmt: skip
    fields = []
    for a in views:
        r, o = (np.array(x, F) for x in A[a])
        o = o - r * (o @ r)
        o /= np.linalg.norm(o)
        v = np.cross(r, o)
        s = height / sp
        x = (P - c) @ r * s + height / 2
        y = height / 2 - (P - c) @ o * s
        z = (P - c) @ v
        ec = np.stack([x, y, z], 1)[T]
        g = np.maximum(np.abs(ec[:, 1] - ec[:, 0]), np.abs(ec[:, 2] - ec[:, 0]))[:, :2].max(1)
        L = 0.25 + 0.75 * np.clip(N @ (v * 0.6 + o * 0.6 - r * 0.5), 0, 1) + 0.1 * np.clip(N @ r, 0, 1)
        L = np.where(N @ v > 0, L, 0.05)
        picture, deep = np.full((height * height, 3), 0.16), np.full(height * height, -1e9)
        for lo, hi in ((0, 2), (2, 5), (5, 12), (12, 30), (30, 80), (80, 1e9)):
            m = np.where((g >= lo) & (g < hi))[0]
            if not len(m):
                continue
            k = int(min(hi, max(g[m].max(), 1)) * 1.5) + 1
            b = np.array([(i / k, j / k) for i in range(k + 1) for j in range(k + 1 - i)])
            for part in np.array_split(m, max(1, len(m) * len(b) // 4000000)):
                e = ec[part]
                pt = e[:, None, 0] + b[None, :, :1] * (e[:, None, 1] - e[:, None, 0])
                pt = pt + b[None, :, 1:] * (e[:, None, 2] - e[:, None, 0])
                pt = pt.reshape(-1, 3)
                f = np.repeat(part, len(b))
                i, j = pt[:, 0].astype(int), pt[:, 1].astype(int)
                ok = (i >= 0) & (j >= 0) & (i < height) & (j < height)
                ix, tz, f = (j * height + i)[ok], pt[ok, 2], f[ok]
                od = np.argsort(tz, kind="stable")
                ix, tz, f = ix[od], tz[od], f[od]
                better = tz > deep[ix]
                ix, tz, f = ix[better], tz[better], f[better]
                deep[ix] = tz
                picture[ix] = C[f] * L[f, None]
        fields.append(picture.reshape(height, height, 3))
    Image.fromarray((np.concatenate(fields, 1).clip(0, 1) ** 0.6 * 255).astype(np.uint8)).save(file)
