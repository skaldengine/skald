import json, os, struct, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "..")]
import eye, hairs
from gaze import normals
from head import MIDDLE, soft
from torso import BONE, PLACE, off_head, capsule
from skraw import Part, write

ZW, TARGET = "cache/faces/", "tests/lab/models/faces_monk.skraw"
turn = lambda n: np.asarray(n) * [-1, 1, -1]
NAMES = [n for n, _, _ in BONE] + ["eye_l", "eye_r"]
NR = {n: i for i, n in enumerate(NAMES)}
FERN = 0xFFFFFFFF


def bone():
    places = PLACE | {"eye_" + s: off_head(MIDDLE[s]) for s in "lr"}
    parents = {n: p for n, p, _ in BONE} | {"eye_l": "head", "eye_r": "head"}
    out = []
    for n in NAMES:
        p = parents[n]
        rel = places[n] - (places[p] if p else 0)
        out.append(dict(name=n, parent=NR[p] if p else -1, pos=[float(v) for v in rel], rot=[0.0, 0.0, 0.0, 1.0]))
    return out


def weight(**w):
    n = max(np.size(v) for v in w.values())
    j = np.tile(([NR[k] for k in w] + [0] * 4)[:4], (n, 1)).astype(np.uint8)
    g = np.stack([np.broadcast_to(np.asarray(v, float), n) for v in w.values()] + [np.zeros(n)] * (4 - len(w)), 1)
    return j, g


def neck(p):
    y = p[:, 1] - np.interp(p[:, 2], [-8, 9], [-3.0, -8.6])
    head, chest = soft((y + 3.5) / 5.0), soft((-10.5 - y) / 5.0)
    return weight(head=head, neck=(1 - head) * (1 - chest), chest=(1 - head) * chest)


def feather(p, k=0.10, without=()):
    seg = {"hips": ("hips", "spine"), "spine": ("spine", "chest"), "chest": ("chest", "neck"), "neck": ("neck", "head")}
    for s in "lr":
        seg |= {
            "clav_" + s: ("clav_" + s, "arm_" + s),
            "arm_" + s: ("arm_" + s, "fore_" + s),
            "fore_" + s: ("fore_" + s, "hand_" + s),
        }
        seg |= {"leg_" + s: ("leg_" + s, "shin_" + s), "shin_" + s: ("shin_" + s, "foot_" + s)}
    seg = {a: b for a, b in seg.items() if a not in without}
    D = np.stack([capsule(p, PLACE[a], PLACE[b], 0, 0) for a, b in seg.values()], 1)
    w = np.clip(1 - (D - D.min(1, keepdims=True)) / k, 0, 1) ** 2
    o = np.argsort(-w, 1)[:, :4]
    w = np.take_along_axis(w, o, 1)
    return np.array([NR[a] for a in seg])[o].astype(np.uint8), w / w.sum(1, keepdims=True)


class Skin:
    def __init__(s, k):
        q = k["quads"]
        s.t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
        s.place, uv = s.t[..., 0], k["uv"][s.t[..., 1]]
        s.tileset = np.floor(uv[..., 0].mean(1)).astype(int)
        s.uv = uv - np.stack([s.tileset, 0 * s.tileset], 1)[:, None]
        s.uv[..., 1] = 1 - s.uv[..., 1]
        p, h, n = k["p"], np.zeros(len(k["p"])), np.zeros(len(k["p"]))
        for i, name in enumerate(("face", "head")):
            g = np.load(ZW + name + "_coarse.npz")["h"]
            m = s.tileset == i
            x = (s.uv[m] * g.shape[0]).astype(int).clip(0, g.shape[0] - 1)
            np.add.at(h, s.place[m], g[x[..., 1], x[..., 0]])
            np.add.at(n, s.place[m], 1)
        s.p = p + normals(p, s.place) * (h / n.clip(1))[:, None]
        s.n = normals(s.p, s.place)

    def part(s, tileset, mat):
        m = s.tileset == tileset
        lock = np.c_[s.place[m].reshape(-1, 1), np.round(s.uv[m].reshape(-1, 2) * 65536).astype(np.int64)]
        u, t = np.unique(lock, axis=0, return_inverse=True)
        o = u[:, 0]
        j, w = neck(s.p[o])
        inside = (np.abs(s.p[o, 0]) < 3.2) & (s.p[o, 1] < -1) & (s.p[o, 1] > -6) & (s.p[o, 2] < 8.4) & (s.p[o, 2] > 0.6)
        col = np.tile([1.0, 0, 0.5, 0], (len(o), 1))
        col[:, 0] = np.where(inside, 0.55, 1)
        return Part(mat, off_head(s.p[o]), turn(s.n[o]), t.reshape(-1, 3), u[:, 1:] / 65536, col, j, w), o


def rest(k, tiles, mat):
    tiling = np.floor(k["rest_uv"][..., 0].mean(1))
    m = np.isin(tiling, tiles)
    uv = (k["rest_uv"][m] - np.floor(k["rest_uv"][m].mean(1, keepdims=True)) * [1, 0]).reshape(-1, 2)
    lock = np.c_[k["rest_t"][m].reshape(-1, 1), np.round(uv * 65536).astype(np.int64)]
    u, t = np.unique(lock, axis=0, return_inverse=True)
    n = normals(k["rest"], k["rest_t"][m])
    o, p = u[:, 0], k["rest"][u[:, 0]]
    j, w = weight(head=np.ones(len(o)))
    col = np.tile([1.0, 0, 0.5, 0], (len(o), 1))
    if mat != "faces_tear":
        col[:, 0] = 0.35 + 0.65 * soft((p[:, 2] - 6.5) / 3.5)
    q = u[:, 1:] / 65536
    return Part(mat, off_head(p), turn(n[o]), t.reshape(-1, 3), np.c_[q[:, 0], 1 - q[:, 1]], col, j, w), o


def correct(p, n, t):
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    return np.where(((f * n[t[:, 0]]).sum(1) < 0)[:, None], t[:, [0, 2, 1]], t)


def eyes():
    for s in "lr":
        p, n, uv, t, ao = eye.mesh(s)
        j, w = weight(**{"eye_" + s: np.ones(len(p))})
        col = np.tile([1.0, 0, 0.5, 0], (len(p), 1))
        yield Part("faces_eye", off_head(p), turn(n), correct(p, n, t), uv, col, j, w)


def hair(e, mat):
    p, y = e["p"], e["run"]
    if mat == "faces_beard":
        deep = soft((-9.0 - p[:, 1]) / 9.0) * soft(y * 1.5) * (p[:, 2] > 0) * 0.55
        nape = soft((-2.0 - p[:, 1]) / 6.0) * (p[:, 2] < 0) * 0.6
        j, w = weight(head=1 - deep - nape, chest=deep, neck=nape)
    else:
        j, w = weight(head=np.ones(len(p)))
    return Part(mat, off_head(p), turn(e["n"]), e["t"], e["uv"], e["col"], j, w)


def textile(d, name, mat, thick=0.0035, **kw):
    p, uv, (n, r) = d[name + "_p"], d[name + "_uv"], d[name + "_n"]
    i = np.arange(n * (r - 1)).reshape(r - 1, n)
    q = np.stack([i, np.roll(i, -1, 1), np.roll(i, -1, 1) + n, i + n], -1).reshape(-1, 4)
    t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    m = normals(p, t)
    off = np.sign((m * (p - p.mean(0)) * [1, 0.2, 1]).sum(1).mean()) or 1
    if off < 0:
        t, m = t[:, [0, 2, 1]], -m
    N = len(p)
    a, b = np.arange(n), np.roll(np.arange(n), -1)
    hem = []
    for z in (0, (r - 1) * n):
        u = np.stack([a + z, b + z, b + z + N, a + z + N], 1)
        hem.append(np.concatenate([u[:, [0, 1, 2]], u[:, [0, 2, 3]]]))
    P, T = np.concatenate([p + m * thick / 2, p - m * thick / 2]), np.concatenate([t, t[:, [0, 2, 1]] + N] + hem)
    col = np.tile([1.0, 0, 0.5, 0], (2 * N, 1))
    g = p.reshape(r, n, 3)
    smooth = sum(np.roll(g, k, 1) for k in range(-7, 8)) / 15
    deep = ((g - smooth) * m.reshape(r, n, 3)).sum(2).ravel()
    col[:, 0] = np.tile(np.clip(1 + deep / 0.02, 0.45, 1), 2) * np.r_[np.ones(N), np.full(N, 0.6)]
    col[:, 2] = np.tile(np.random.default_rng(1).random(1), 2 * N)
    j, w = feather(P, **kw)
    return Part(mat, P, np.concatenate([m, -m]), T, np.tile(uv, (2, 1)) * [2, 1], col, j, w)


def append(route, of, targets):
    b = open(route, "rb").read()
    n = struct.unpack("<I", b[4:8])[0]
    head, data = json.loads(b[8 : 8 + n]), b[8 + n :]
    head["morphs"] = [dict(name=a, count=len(s)) for a, s, _, _ in targets]
    c = json.dumps(head).encode()
    c += b" " * (-len(c) % 4)
    with open(route + ".tmp", "wb") as f:
        f.write(b"SKRW" + struct.pack("<I", len(c)) + c + data + of.astype("<u4").tobytes())
        for _, s, p, m in targets:
            f.write(s.astype("<u4").tobytes() + p.astype("<f4").tobytes() + m.astype("<f4").tobytes())
    os.replace(route + ".tmp", route)


def main():
    k = np.load(ZW + "head.npz")
    h, H = Skin(k), len(k["p"])
    parts, square = [], []
    for i, mat in enumerate(("faces_skin", "faces_head")):
        t, o = h.part(i, mat)
        parts.append(t)
        square.append(o)
    for tiling, mat in (([2], "faces_mouth"), ([3], "faces_tooth"), ([4, 5], "faces_tear")):
        t, o = rest(k, tiling, mat)
        parts.append(t)
        square.append(o + H)
    for t in eyes():
        parts.append(t)
        square.append(np.full(len(t.pos), FERN))
    fur = hairs.every(dict(k) | dict(p=h.p))
    for name, mat, down in (
        ("beard", "faces_beard", 0),
        ("brows", "faces_brow", 0),
        ("lashes", "faces_wimper", H),
    ):
        parts.append(hair(fur[name], mat))
        square.append(fur[name]["root"] + down)
    if os.path.exists(ZW + "robe.npz"):
        d = np.load(ZW + "robe.npz")
        for name, mat, kw in (
            ("rock", "faces_robe", {}),
            ("cloak", "faces_robe", dict(k=0.16)),
            ("collar", "faces_collar", dict(k=0.12)),
            ("cowl", "faces_collar", dict(k=0.08)),
        ):
            if name + "_p" in d:
                t = textile(d, name, mat, without=("neck", "clav_l", "clav_r") if name == "cloak" else (), **kw)
                parts.append(t)
                square.append(np.full(len(t.pos), FERN))
    of = np.concatenate(square).astype(np.int64)
    targets = []
    for i, name in enumerate(k["names"]):
        a, b = k["targets"][i].astype(float), k["targets_rest"][i].astype(float)
        dn = np.concatenate([normals(h.p + a, h.place) - h.n, np.zeros((len(b), 3))])
        d = np.concatenate([a, b])
        s = np.flatnonzero(np.linalg.norm(d, axis=1) > 0.002)
        targets.append((str(name), s, turn(d[s]) * 0.01, turn(dn[s])))
    used = np.zeros(H + len(k["rest"]), bool)
    for _, s, _, _ in targets:
        used[s] = True
    da = np.zeros_like(used)
    da[of[of != FERN]] = True
    used &= da
    targets = [(n, *(a[used[z[0]]] for a in z)) for n, *z in targets]
    new = np.where(used, np.cumsum(used) - 1, 0)
    firm = (of == FERN) | ~used[np.where(of == FERN, 0, of)]
    of = np.where(firm, FERN, new[np.where(firm, 0, of)])
    write(TARGET, parts, bone())
    append(TARGET, of, [(n, new[s], p, m) for n, s, p, m in targets])
    print("%d targets, %d places, %.1f MB" % (len(targets), used.sum(), os.path.getsize(TARGET) / 1e6))


if __name__ == "__main__":
    main()
