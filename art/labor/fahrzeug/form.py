"""Karosserieflächen als B-Splines und Bleche, die daraus geschnitten werden. Koordinaten der Engine: x rechts, y oben,
-z vorn, Meter. Ein Blech bekommt umgelegte Kanten, so entstehen echte Spaltmaße statt aufgemalter Linien."""

import numpy as np

A = np.asarray


def basis(n, t):
    """Kubische B-Spline-Gewichte mit eingespannten Enden: (len(t), n)"""
    i, w = local(n, np.atleast_1d(t))
    b = np.zeros((len(w), n))
    for x in range(4):
        b[np.arange(len(w)), i + x] = w[:, x]
    return b


def local(n, t):
    """Nur die vier Gewichte, die nicht 0 sind, und das erste, zu dem sie gehören"""
    k = np.concatenate([[0] * 3, np.linspace(0, 1, n - 2), [1] * 3])
    t = np.clip(A(t, float), 0, 1 - 1e-9)
    i = np.minimum((t * (n - 3)).astype(int), n - 4) + 3
    i += (t >= k[i + 1]).astype(int) - (t < k[i]).astype(int)
    w = np.zeros((len(t), 4))
    w[:, 0] = 1
    for d in range(1, 4):
        keep = np.zeros(len(t))
        for r in range(d):
            hi, lo = k[i + r + 1], k[i + r + 1 - d]
            q = w[:, r] / (hi - lo)
            w[:, r] = keep + (hi - t) * q
            keep = (t - lo) * q
        w[:, d] = keep
    return i - 3, w


def curve(pts, t):
    pts = A(pts, float)
    return basis(len(pts), t) @ pts


def through(xs, ys):
    """Weiche Funktion durch die Punkte (monotone Hermite-Stücke, kein Überschwingen)"""
    xs, ys = A(xs, float), A(ys, float)
    h = np.diff(xs)
    d = np.diff(ys) / h
    m = np.zeros_like(ys)
    m[0], m[-1] = d[0], d[-1]
    for i in range(1, len(xs) - 1):
        if d[i - 1] * d[i] > 0:
            a, b = 2 * h[i] + h[i - 1], h[i] + 2 * h[i - 1]
            m[i] = (a + b) / (a / d[i - 1] + b / d[i])

    def f(x):
        x = np.clip(A(x, float), xs[0], xs[-1])
        i = np.clip(np.searchsorted(xs, x) - 1, 0, len(xs) - 2)
        t = (x - xs[i]) / h[i]
        t2, t3 = t * t, t * t * t
        return (
            (2 * t3 - 3 * t2 + 1) * ys[i]
            + (t3 - 2 * t2 + t) * h[i] * m[i]
            + (3 * t2 - 2 * t3) * ys[i + 1]
            + (t3 - t2) * h[i] * m[i + 1]
        )

    return f


class Surface:
    """net: (n, m, 3). u läuft über n, v über m. `warp(p)` verschiebt Punkte, für Sicken, Lippen, Hutzen.
    `flip`: Normale nach der anderen Seite"""

    def __init__(s, net, flip=False, warp=None):
        s.net, s.flip, s.warp, s.grids = A(net, float), flip, warp, {}

    def raw(s, u, v):
        (i, a), (j, b) = local(s.net.shape[0], u), local(s.net.shape[1], v)
        p = np.zeros((len(a), 3))
        for x in range(4):
            row = np.zeros_like(p)
            for y in range(4):
                row += b[:, y : y + 1] * s.net[i + x, j + y]
            p += a[:, x : x + 1] * row
        return p if s.warp is None else p + s.warp(p)

    def at(s, u, v, normal=True):
        u, v = A(u, float).ravel(), A(v, float).ravel()
        if not normal:
            return s.raw(u, v)
        e = 2e-4
        a, b = np.clip(u - e, 0, 1), np.clip(u + e, 0, 1)
        c, d = np.clip(v - e, 0, 1), np.clip(v + e, 0, 1)
        n = np.cross(s.raw(b, v) - s.raw(a, v), s.raw(u, d) - s.raw(u, c))
        n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-14)
        return s.raw(u, v), -n if s.flip else n

    def grid(s, box, size):
        """Punkte eines Rasters, gemerkt für das nächste Blech"""
        key = (box, size)
        if key not in s.grids:
            (u0, u1), (v0, v1) = box
            U, V = np.meshgrid(np.linspace(u0, u1, size[0] + 1), np.linspace(v0, v1, size[1] + 1), indexing="ij")
            uv = np.stack([U.ravel(), V.ravel()], -1)
            made = (uv, *s.at(uv[:, 0], uv[:, 1]))
            # Merken lohnt nur für das Übersichtsraster, die anderen liegen jedes Mal woanders
            if size != (270, 165) and size != (540, 330):
                return made
            s.grids[key] = made
        return s.grids[key]

    def inner(s, by):
        """Dieselbe Fläche, `by` Meter weiter innen"""
        o = Surface(s.net, s.flip)

        def at(u, v, normal=True):
            p, n = s.at(u, v)
            return (p - n * by, n) if normal else p - n * by

        o.at = at
        return o


class Mesh:
    """Ecken mit Normale, Dreiecke, Rohbau eines Teils"""

    def __init__(s, pos, nrm, tri, uv=None):
        s.pos, s.nrm, s.tri = A(pos, float).reshape(-1, 3), A(nrm, float).reshape(-1, 3), A(tri, int).reshape(-1, 3)
        s.uv = np.zeros((len(s.pos), 2)) if uv is None else A(uv, float)

    def __add__(s, o):
        n = len(s.pos)
        return Mesh(np.r_[s.pos, o.pos], np.r_[s.nrm, o.nrm], np.r_[s.tri, o.tri + n], np.r_[s.uv, o.uv])

    def mirror(s):
        f = A([-1, 1, 1])
        return Mesh(s.pos * f, s.nrm * f, s.tri[:, ::-1], s.uv)

    def both(s):
        return s + s.mirror()

    def moved(s, by=(0, 0, 0), rot=np.eye(3), scale=1.0):
        rot = A(rot, float)
        return Mesh(s.pos * scale @ rot.T + A(by, float), s.nrm @ rot.T, s.tri, s.uv)

    def back(s):
        """Rückseite dazu, für alles, was man auch von innen sieht"""
        return Mesh(s.pos, -s.nrm, s.tri[:, ::-1], s.uv)


def cut(surface, region, step=0.012, box=((0, 1), (0, 1)), size=None, wrap=0.0025, depth=0.014, gap=0.0, edge=True):
    """Blech: alle Stellen von `surface`, an denen `region(p, n)` < -gap ist. Die Kante wird mit Radius `wrap` umgelegt
    und reicht `depth` nach innen. `step`: Maschenweite in Metern"""
    if box == ((0, 1), (0, 1)):
        # Nur der Teil der Fläche, in dem die Region liegt
        near, q, m = surface.grid(box, (270, 165))
        near = near[region(q, m) < 0.03]
        if not len(near):
            return Mesh(np.zeros((0, 3)), np.zeros((0, 3)), np.zeros((0, 3), int))
        lo, hi = np.clip(near.min(0) - 0.008, 0, 1), np.clip(near.max(0) + 0.008, 0, 1)
        box = (float(lo[0]), float(hi[0])), (float(lo[1]), float(hi[1]))
    (u0, u1), (v0, v1) = box
    if size is None:
        t = np.linspace(0, 1, 60)
        way = lambda p: np.linalg.norm(np.diff(p, axis=0), axis=1).sum()
        side = (0.1, 0.5, 0.9)
        lu = max(way(surface.at(u0 + (u1 - u0) * t, np.full(60, v0 + (v1 - v0) * q), False)) for q in side)
        lv = max(way(surface.at(np.full(60, u0 + (u1 - u0) * q), v0 + (v1 - v0) * t, False)) for q in side)
        size = max(int(lu / step), 4), max(int(lv / step), 4)
    nu, nv = size
    uv, p, n = surface.grid(box, size)
    region = true_gap(region)
    f = region(p, n) + gap
    i = np.arange((nu + 1) * (nv + 1)).reshape(nu + 1, nv + 1)
    a, b, c, d = i[:-1, :-1].ravel(), i[1:, :-1].ravel(), i[1:, 1:].ravel(), i[:-1, 1:].ravel()
    even = (np.add.outer(np.arange(nu), np.arange(nv)) % 2 == 0).ravel()
    tri = np.r_[np.c_[a, b, c][even], np.c_[a, c, d][even], np.c_[a, b, d][~even], np.c_[b, c, d][~even]]
    if surface.flip:
        tri = tri[:, ::-1]
    uv, tri, rim = clip(surface, region, gap, uv, f, tri)
    if not len(tri):
        return Mesh(np.zeros((0, 3)), np.zeros((0, 3)), np.zeros((0, 3), int))
    p, n = surface.at(uv[:, 0], uv[:, 1])
    out = Mesh(p, n, tri, uv)
    if edge:
        out = out + roll(out, wrap, depth, rim)
    return out


def true_gap(region, e=5e-4):
    """Abstand auf der Fläche statt in der Projektion: Fugen bleiben überall gleich breit"""

    def f(p, n):
        a = np.cross(n, np.where(np.abs(n[:, :1]) < 0.7, A([[1.0, 0, 0]]), A([[0, 1.0, 0]])))
        a /= np.maximum(np.linalg.norm(a, axis=1, keepdims=True), 1e-9)
        b = np.cross(n, a)
        d = region(p, n)
        near = np.abs(d) < 0.03
        q, m, k = p[near], n[near], d[near]
        if len(q):
            u = (region(q + a[near] * e, m) - k) / e
            v = (region(q + b[near] * e, m) - k) / e
            d = d.copy()
            d[near] = k / np.clip(np.hypot(u, v), 0.2, 1.5)
        return d

    return f


def clip(surface, region, gap, uv, f, tri):
    """Dreiecke an der Nulllinie schneiden, die Schnittpunkte liegen genau auf ihr"""
    inside = f < 0
    k = inside[tri].sum(1)
    keep = tri[k == 3]
    part = tri[(k == 1) | (k == 2)]
    if len(part):
        e = np.sort(np.r_[part[:, [0, 1]], part[:, [1, 2]], part[:, [2, 0]]], 1)
        e = np.unique(e[inside[e[:, 0]] != inside[e[:, 1]]], axis=0)
        a, b = np.where(inside[e[:, :1]], e, e[:, ::-1]).T
        lo, hi = np.zeros(len(a)), np.ones(len(a))
        for _ in range(16):
            mid = (lo + hi) / 2
            q = uv[a] + (uv[b] - uv[a]) * mid[:, None]
            g = region(*surface.at(q[:, 0], q[:, 1])) + gap
            lo, hi = np.where(g < 0, mid, lo), np.where(g < 0, hi, mid)
        new = uv[a] + (uv[b] - uv[a]) * lo[:, None]
        at = {(int(x), int(y)): len(uv) + j for j, (x, y) in enumerate(zip(a, b))}
        extra = []
        for t in part:
            on = [q for q in range(3) if inside[t[q]]]
            if len(on) == 1:
                x, y, z = t[on[0]], t[(on[0] + 1) % 3], t[(on[0] + 2) % 3]
                extra.append((x, at[x, y], at[x, z]))
            else:
                off = ({0, 1, 2} - set(on)).pop()
                z, x, y = t[off], t[(off + 1) % 3], t[(off + 2) % 3]
                extra += [(x, y, at[y, z]), (x, at[y, z], at[x, z])]
        first = len(uv)
        uv = np.r_[uv, new]
        keep = np.r_[keep, A(extra, int).reshape(-1, 3)]
        on_rim = np.arange(len(uv)) >= first
    else:
        on_rim = np.zeros(len(uv), bool)
    used = np.unique(keep)
    to = np.full(len(uv), -1)
    to[used] = np.arange(len(used))
    keep = to[keep]
    keep = keep[(keep[:, 0] != keep[:, 1]) & (keep[:, 1] != keep[:, 2]) & (keep[:, 2] != keep[:, 0])]
    return uv[used], keep, on_rim[used]


def split(m, f):
    """Netz entlang f(p) = 0 teilen, ohne Kante: (innen, außen). Für Farbflächen"""
    v = f(m.pos)
    pos, nrm, uv = [m.pos], [m.nrm], [m.uv]
    n, seen, out = len(m.pos), {}, ([], [])

    def at(a, b):
        key = (min(a, b), max(a, b))
        if key not in seen:
            t = v[key[0]] / (v[key[0]] - v[key[1]])
            seen[key] = n + len(seen)
            for l, q in ((pos, m.pos), (nrm, m.nrm), (uv, m.uv)):
                l.append((q[key[0]] + (q[key[1]] - q[key[0]]) * t)[None])
        return seen[key]

    k = (v[m.tri] < 0).sum(1)
    whole = [m.tri[k == 3], m.tri[k == 0]]
    for t in m.tri[(k == 1) | (k == 2)]:
        inside = [v[q] < 0 for q in t]
        one = inside.index(True) if sum(inside) == 1 else inside.index(False)
        a, b, c = (int(t[(one + j) % 3]) for j in range(3))
        x, y = at(a, b), at(a, c)
        side = 0 if inside[one] else 1
        out[side].append((a, x, y))
        out[1 - side].extend([(x, b, c), (x, c, y)])
    P, N, U = np.concatenate(pos), np.concatenate(nrm), np.concatenate(uv)
    N = N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)
    done = []
    for w, extra in zip(whole, out):
        tri = np.r_[w, A(extra, int).reshape(-1, 3)]
        used = np.unique(tri)
        to = np.zeros(len(P), int)
        to[used] = np.arange(len(used))
        done.append(Mesh(P[used], N[used], to[tri], U[used]))
    return done


def loops(tri):
    """Freie Kanten (a, b) in der Richtung ihrer Dreiecke"""
    e = np.r_[tri[:, [0, 1]], tri[:, [1, 2]], tri[:, [2, 0]]]
    both = {(int(a), int(b)) for a, b in e}
    return A([(a, b) for a, b in e if (int(b), int(a)) not in both], int).reshape(-1, 2)


def roll(m, wrap, depth, rim=None):
    """Umgelegte Kante entlang der freien Ränder"""
    e = loops(m.tri)
    if rim is not None and len(e):
        e = e[rim[e[:, 0]] & rim[e[:, 1]]]
    if not len(e):
        return Mesh(np.zeros((0, 3)), np.zeros((0, 3)), np.zeros((0, 3), int))
    ids = np.unique(e)
    to = np.full(len(m.pos), -1)
    to[ids] = np.arange(len(ids))
    a, b = to[e[:, 0]], to[e[:, 1]]
    d = m.pos[e[:, 1]] - m.pos[e[:, 0]]
    out = np.cross(d, m.nrm[e[:, 0]])
    side = np.zeros((len(ids), 3))
    np.add.at(side, a, out)
    np.add.at(side, b, out)
    side /= np.maximum(np.linalg.norm(side, axis=1, keepdims=True), 1e-9)
    p, n = m.pos[ids], m.nrm[ids]
    rows = [(0.0, 0.0, n), (0.7071, 0.2929, n + side), (1.0, 1.0, side)]
    pos = [p + side * wrap * x - n * wrap * y for x, y, _ in rows] + [p + side * wrap - n * depth]
    nrm = [q for _, _, q in rows] + [side]
    k = len(ids)
    tri = []
    for r in range(3):
        o, q = r * k, (r + 1) * k
        tri += [np.c_[a + o, q + a, b + o], np.c_[b + o, q + a, q + b]]
    nrm = np.concatenate(nrm)
    nrm /= np.linalg.norm(nrm, axis=1, keepdims=True)
    return Mesh(np.concatenate(pos), nrm, np.concatenate(tri))


# ---- Umrisse -------------------------------------------------------------------------------------------------------
def polygon(pts, r=0.0):
    """Abstand zu einem Vieleck in 2D, innen negativ, mit runden Ecken"""
    pts = A(pts, float)
    if r > 0:
        pts = inset(pts, r)
    q = np.roll(pts, -1, 0)

    def f(x, y):
        p = np.stack([A(x, float), A(y, float)], -1)
        d = np.full(p.shape[:-1], 1e9)
        w = np.zeros(p.shape[:-1])
        for a, b in zip(pts, q):
            e = b - a
            v = p - a
            t = np.clip((v @ e) / (e @ e), 0, 1)
            d = np.minimum(d, np.linalg.norm(v - t[..., None] * e, axis=-1))
            up = (a[1] <= p[..., 1]) & (b[1] > p[..., 1]) & (e[0] * v[..., 1] - v[..., 0] * e[1] > 0)
            down = (a[1] > p[..., 1]) & (b[1] <= p[..., 1]) & (e[0] * v[..., 1] - v[..., 0] * e[1] < 0)
            w += up.astype(int) - down.astype(int)
        return np.where(w != 0, -d, d) - r

    return f


def inset(pts, r):
    pts = A(pts, float)
    x, y = pts[:, 0], pts[:, 1]
    if np.sum(x * np.roll(y, -1) - np.roll(x, -1) * y) < 0:
        pts = pts[::-1]
    d = np.roll(pts, -1, 0) - pts
    d /= np.linalg.norm(d, axis=1, keepdims=True)
    n = np.stack([-d[:, 1], d[:, 0]], -1)
    before = np.roll(n, 1, 0)
    m = n + before
    return pts + m * (r / np.maximum((m * n).sum(1), 0.15))[:, None]


def disc(cx, cy, r):
    return lambda x, y: np.hypot(x - cx, y - cy) - r
