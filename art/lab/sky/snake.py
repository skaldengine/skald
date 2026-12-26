import numpy as np
from snake_form import EYE_S, EYE_W, JOINT, LIMBS, JAW, NAPE, ROOT, area, pose, muzzle, upper, ss, bottom
from skraw import Part, write

F = np.float32
PI = np.pi
BONE, NR = [], {}


def bone(name, parents, place):
    e = NR.get(parents, -1)
    down = np.array(place, float)
    NR[name] = len(BONE)
    BONE.append(dict(name=name, parent=e, place=down))


def skeleton():
    for i in range(LIMBS):
        bone(f"spine_{i:02}", f"spine_{i - 1:02}", (0, 0, i * JOINT))
    bone("head", "spine_00", (0, 0, -0.1))
    bone("jaw", "head", (0, -0.18, JAW - NAPE))
    for s, x in (("l", -1), ("r", 1)):
        for k, a in enumerate((0.8, 3.4, 6.0)):
            bone(f"fin_{s}_{k}", f"fin_{s}_{k - 1}" if k else "spine_04", (x * a, -0.15, 3.6 + 0.9 * k))
        for k, a in enumerate((0.7, 2.2)):
            bone(f"keel_{s}_{k}", f"keel_{s}_{k - 1}" if k else "spine_27", (x * a, -0.25, 23.2 + 0.7 * k))
        for k in range(8):
            bone(f"whisker_{s}_{k}", f"whisker_{s}_{k - 1}" if k else "head", bartel(x, k / 8))
    for k in range(5):
        bone(f"plume_{k}", f"plume_{k - 1}" if k else f"spine_{LIMBS - 1}", (0, 0, 39.7 + 1.5 * k))
    out = []
    for b in BONE:
        rel = b["place"] - (BONE[b["parent"]]["place"] if b["parent"] >= 0 else 0)
        out.append(dict(name=b["name"], parent=b["parent"], pos=[float(q) for q in rel], rot=[0.0, 0.0, 0.0, 1.0]))
    return out


def bartel(x, t):
    t = np.asarray(t, float)
    off = 0.50 + 1.5 * np.sin(np.minimum(t * 1.5, PI / 2)) - 0.5 * t
    return np.stack([x * off, -0.16 - 0.9 * t**1.4, 0.55 - NAPE + 7.5 * t**1.15], -1)


def mesh(P):
    nu, nv = P.shape[:2]
    i = np.arange(nu * nv).reshape(nu, nv)
    a, b, c, d = i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]
    t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    p = P.reshape(-1, 3)
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    n = np.zeros_like(p)
    for k in range(3):
        np.add.at(n, t[:, k], f)
    return p, n, t


def chain(z, names, places):
    k = np.interp(z, places, np.arange(len(places))) - 0.5
    i = np.clip(np.floor(k), 0, len(places) - 1).astype(int)
    f = np.clip(k - i, 0, 1) * (i < len(places) - 1)
    nr = np.array([NR[n] for n in names])
    j = np.zeros((len(z), 4), np.uint8)
    w = np.zeros((len(z), 4), F)
    j[:, 0], j[:, 1] = nr[i], nr[np.minimum(i + 1, len(places) - 1)]
    w[:, 0], w[:, 1] = 1 - f, f
    return j, w


def back(z):
    return chain(z, [f"spine_{i:02}" for i in range(LIMBS)], np.arange(LIMBS) * JOINT)


def colour(n, ao, wind=0.0):
    return np.stack([np.broadcast_to(ao, n), np.zeros(n), np.full(n, 0.5), np.full(n, wind)], 1)


def torso():
    t = np.linspace(0, 1, 1000)
    s = np.maximum(pose(t), 0.0006)
    w = np.linspace(-PI, PI, 129)
    S, W = np.meshgrid(s, w, indexing="ij")
    P = area(S, W)
    P[..., 2] -= NAPE
    p, n, tr = mesh(P)
    N = n.reshape(P.shape)
    N[:, 0] = N[:, -1] = N[:, 0] + N[:, -1]
    n = N.reshape(-1, 3)
    if (n[:, 1] * p[:, 1]).sum() < 0:
        n, tr = -n, tr[:, ::-1]
    uv = np.stack(np.broadcast_arrays((W / (2 * PI) + 0.5), t[:, None]), -1).reshape(-1, 2)
    j, g = back(p[:, 2])
    z = p[:, 2] + NAPE
    head = ss(3.5, 2.7, z)
    chin = ss(-0.02, 0.05, np.abs(W).ravel() - muzzle(z)) * ss(JAW, JAW - 0.5, z)
    g[:, :2] *= (1 - head)[:, None]
    j[:, 2], j[:, 3] = NR["head"], NR["jaw"]
    g[:, 2], g[:, 3] = head * (1 - chin), head * chin
    return Part("sky_snake", p, n, tr, uv, colour(len(p), 1.0), j, g)


def fin(root, rand, rays, weights, belly=0.0, nb=24, je=6, picture=8):
    a = np.linspace(0, 1, rays * je + 1)
    b = np.linspace(0, 1, nb)
    R, M = root(a), rand(a)
    fold = np.abs(np.sin(PI * rays * a))
    M = R + (M - R) * (1 - 0.07 * fold)[:, None]
    B = b[None, :, None]
    P = R[:, None] + (M - R)[:, None] * B
    across = np.gradient(R, axis=0)
    high = np.cross(across, M - R)
    high /= np.linalg.norm(high, axis=1)[:, None].clip(1e-6)
    P = P + high[:, None] * (belly * np.sin(PI * B * 0.9) + 0.05 * (fold - 0.5)[:, None, None] * ss(0, 0.3, B))
    p, n, t = mesh(P)
    A, C = np.meshgrid(a, b, indexing="ij")
    uv = np.stack([C, A * rays / picture], -1).reshape(-1, 2)
    j, g = weights(p, C.ravel())
    return Part("sky_fin", p, n, t, uv, colour(len(p), 0.55 + 0.45 * ss(0, 0.16, C.ravel())), j, g)


def bezier(a, *q):
    q = [np.array(x, float) for x in q]
    a = a[:, None]
    return (1 - a) ** 2 * q[0] + 2 * a * (1 - a) * q[1] + a * a * q[2]


def on_side(s, w):
    p = area(s, np.full_like(s, w)) * np.array([0.94, 0.94, 1])
    p[:, 2] -= NAPE
    return p


def sideways(name, x, places, joint):
    def g(p, b):
        j, w = back(p[:, 2] * 0 + joint * JOINT + 0.4)
        k, v = chain(np.abs(p[:, 0]), [f"{name}_{i}" for i in range(len(places))], places)
        on = ss(0, 0.14, b)[:, None]
        j[:, 2:], w[:, 2:] = k[:, :2], v[:, :2] * on
        w[:, :2] *= 1 - on
        return j, w

    return g


def fins():
    parts = []
    for s, x in (("l", -1), ("r", 1)):
        v = lambda *q, x=x: (x * q[0], q[1], q[2])
        w = x * np.radians(97)
        parts.append(
            fin(
                lambda a, w=w: on_side(6.2 + 3.5 * a, w),
                lambda a, v=v: bezier(a, v(10.2, 0.6, 9.6), v(5.6, 0.1, 7.2), v(2.1, -0.25, 10.4)),
                22,
                sideways(f"fin_{s}", x, [0.8, 3.4, 6.0], 4),
                belly=-x * 0.45,
                nb=40,
            )
        )
        parts.append(
            fin(
                lambda a, w=w: on_side(26.0 + 1.9 * a, w),
                lambda a, v=v: bezier(a, v(3.9, 0.0, 26.0), v(2.4, -0.2, 25.2), v(1.0, -0.3, 26.6)),
                12,
                sideways(f"keel_{s}", x, [0.7, 2.2], 27),
                belly=-x * 0.2,
            )
        )

    def crest(a):
        s = 3.7 + 36.0 * a
        h = (0.6 + 1.5 * ss(3.5, 10, s)) * ss(3.6, 4.6, s) * (1 - 0.55 * ss(20, 39, s)) * (1 + 0.10 * np.sin(s * 1.3))
        return on_side(s, 0.0) + np.stack([0 * h, h, 0.55 * h], -1)

    parts.append(fin(lambda a: on_side(3.7 + 36.0 * a, 0.0), crest, 72, lambda p, b: back(p[:, 2]), nb=14))

    def tail(a):
        s = 39.8 + 3.0 * (1 - np.abs(2 * a - 1))
        p = on_side(s, 0.0)
        p[:, 1] = np.where(a < 0.5, upper(s), -bottom(s)) * 0.9
        return p

    def flag(a):
        o = bezier(np.clip(a * 2, 0, 1), (0, 4.6, 47.4), (0, 1.3, 41.8), (0, 0.1, 42.3))
        u = bezier(np.clip(a * 2 - 1, 0, 1), (0, 0.1, 42.3), (0, -1.1, 41.8), (0, -3.6, 45.8))
        return np.where((a < 0.5)[:, None], o, u)

    places = [39.7 + 1.5 * k for k in range(5)]
    parts.append(
        fin(tail, flag, 30, lambda p, b: chain(p[:, 2], [f"plume_{k}" for k in range(5)], places), nb=30)
    )
    return parts


def pipe(way, r, names, places):
    n, m = len(way), 10
    d = np.gradient(way, axis=0)
    d /= np.linalg.norm(d, axis=1)[:, None]
    q = np.cross(d, (0, 1, 0))
    q /= np.linalg.norm(q, axis=1)[:, None]
    h = np.cross(q, d)
    a = np.linspace(0, 2 * PI, m + 1)
    ring = q[:, None] * np.cos(a)[None, :, None] + h[:, None] * np.sin(a)[None, :, None]
    P = way[:, None] + ring * r[:, None, None]
    p, nn, t = mesh(P)
    if (nn * (P - way[:, None]).reshape(-1, 3)).sum() < 0:
        nn, t = -nn, t[:, ::-1]
    uv = np.stack(np.broadcast_arrays(0.5 + 0.02 * np.cos(a)[None], np.linspace(0.12, 0.2, n)[:, None]), -1)
    j, w = chain(np.repeat(np.linspace(0, 1, n), m + 1), names, places)
    return Part("sky_snake", p, nn, t, uv.reshape(-1, 2), colour(len(p), 1.0), j, w)


def eye(x):
    p = area(np.array([EYE_S]), np.array([x * EYE_W]))[0] * np.array([0.90, 0.95, 1])
    p[2] -= NAPE
    u, v = np.meshgrid(np.linspace(0, PI, 25), np.linspace(0, 2 * PI, 37), indexing="ij")
    gaze = np.array([x * 0.93, 0.18, -0.32])
    gaze /= np.linalg.norm(gaze)
    q = np.cross(gaze, (0, 1, 0))
    q /= np.linalg.norm(q)
    h = np.cross(q, gaze)
    k = np.sin(u)[..., None] * (np.cos(v)[..., None] * q + np.sin(v)[..., None] * h) + np.cos(u)[..., None] * gaze
    P, n, t = mesh(p + 0.165 * k)
    if (n * k.reshape(-1, 3)).sum() < 0:
        t = t[:, ::-1]
    uv = np.stack([0.5 + u / PI * 0.5 * np.cos(v), 0.5 - u / PI * 0.5 * np.sin(v)], -1).reshape(-1, 2)
    j = np.zeros((len(P), 4), np.uint8)
    j[:, 0] = NR["head"]
    return Part("sky_eye", P, k.reshape(-1, 3), t, uv, colour(len(P), 1.0), j)


if __name__ == "__main__":
    bonelist = skeleton()
    parts = [torso(), *fins()]
    t = np.linspace(0, 1, 60)
    for s, x in (("l", -1), ("r", 1)):
        names = [f"whisker_{s}_{k}" for k in range(8)]
        parts.append(pipe(bartel(x, t), 0.042 * (1 - t) ** 0.7 + 0.006, names, np.arange(8) / 8))
        parts.append(eye(x))
    write(f"{ROOT}/tests/lab/models/sky_snake.skraw", parts, bonelist)
