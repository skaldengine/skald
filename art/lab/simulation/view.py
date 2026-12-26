import json, os, struct, sys
import numpy as np
from numba import njit
from PIL import Image
from form import P, TARGET

COLOUR = dict(brick=(0.55, 0.2, 0.12), slate=(0.3, 0.32, 0.36), reet=(0.5, 0.42, 0.28), rampart=(0.5, 0.48, 0.44),
             beam=(0.2, 0.13, 0.09), window=(0.1, 0.13, 0.17), door=(0.32, 0.2, 0.12), russ=(0.05, 0.05, 0.05),
             boards=(0.36, 0.28, 0.2), grain=(0.75, 0.6, 0.25), skin=(0.8, 0.55, 0.42), stone=(0.5, 0.48, 0.45))


def lies(name):
    b = open(os.path.join(TARGET, "models", P + name + ".skraw"), "rb").read()
    n = struct.unpack("<I", b[4:8])[0]
    k = json.loads(b[8 : 8 + n])
    o, v = 8 + n, k["verts"]
    pos = np.frombuffer(b, "<f4", v * 3, o).reshape(-1, 3)
    nrm = np.frombuffer(b, "<f4", v * 3, o + v * 12).reshape(-1, 3)
    col = np.frombuffer(b, np.uint8, v * 4, o + v * 32).reshape(-1, 4) / 255
    tri = np.frombuffer(b, "<u4", k["tris"] * 3, o + v * 36).reshape(-1, 3)
    m = np.frombuffer(b, "<u4", k["tris"], o + v * 36 + k["tris"] * 12)
    return pos, nrm, col, tri, m, k["materials"]


@njit(cache=True)
def male(picture, depth, S, N, C, F, T):
    H, W = depth.shape
    for t in range(len(T)):
        a, b, c = T[t]
        xa, ya, xb, yb, xc, yc = S[a, 0], S[a, 1], S[b, 0], S[b, 1], S[c, 0], S[c, 1]
        g = (xb - xa) * (yc - ya) - (xc - xa) * (yb - ya)
        if g >= 0:
            continue
        for y in range(max(int(min(ya, yb, yc)), 0), min(int(max(ya, yb, yc)) + 2, H)):
            for x in range(max(int(min(xa, xb, xc)), 0), min(int(max(xa, xb, xc)) + 2, W)):
                u = ((x - xa) * (yc - ya) - (xc - xa) * (y - ya)) / g
                v = ((xb - xa) * (y - ya) - (x - xa) * (yb - ya)) / g
                if u < 0 or v < 0 or u + v > 1:
                    continue
                z = S[a, 2] * (1 - u - v) + S[b, 2] * u + S[c, 2] * v
                if z < depth[y, x]:
                    depth[y, x] = z
                    n = N[a] * (1 - u - v) + N[b] * u + N[c] * v
                    l = max(n[0] * -0.5 + n[1] * 0.62 + n[2] * -0.6, 0) * 0.95 + 0.3 + 0.18 * n[1]
                    picture[y, x] = F[t] * l * (0.8 + 0.4 * C[a, 2]) * (C[a, 0] * 0.6 + 0.4)


def picture(names, target, yaw=35, pitch=24, wide=1700, high=900, spacing=None, columns=None):
    parts, x, z, line = [], 0.0, 0.0, 0.0
    for i, n in enumerate(names):
        pos, nrm, col, tri, m, mats = lies(n)
        lo, hi = pos.min(0), pos.max(0)
        if columns and i % columns == 0 and i:
            x, z = 0.0, z + (spacing or 3) + line
        p = pos + [x - lo[0], 0, z]
        x += hi[0] - lo[0] + (spacing or 3)
        line = hi[2] - lo[2]
        f = []
        for q in mats:
            k = q[len(P) :]
            f.append(
                COLOUR.get(k)
                or COLOUR.get(k.split("_")[0])
                or tuple(np.random.default_rng(sum(map(ord, k)) * 7).uniform(0.25, 0.8, 3))
            )
            if k.startswith("plaster"):
                f[-1] = tuple(np.random.default_rng(ord(k[-1])).uniform(0.6, 0.9, 3))
        parts.append((p, nrm, col, tri, np.array(f)[m]))
    pos = np.concatenate([t[0] for t in parts])
    o = np.cumsum([0] + [len(t[0]) for t in parts])
    tri = np.concatenate([t[3].astype(np.int64) + k for t, k in zip(parts, o)])
    a, b = np.radians(yaw), np.radians(pitch)
    before = np.array([np.sin(a) * np.cos(b), -np.sin(b), np.cos(a) * np.cos(b)])
    re = np.cross(before, [0, 1, 0])
    re /= np.linalg.norm(re)
    ho = np.cross(re, before)
    s = np.stack([pos @ re, -(pos @ ho), pos @ before], 1)
    lo, hi = s.min(0), s.max(0)
    k = min((wide - 40) / (hi[0] - lo[0]), (high - 40) / (hi[1] - lo[1]))
    s[:, 0] = (s[:, 0] - (lo[0] + hi[0]) / 2) * k + wide / 2
    s[:, 1] = (s[:, 1] - (lo[1] + hi[1]) / 2) * k + high / 2
    B, T = np.tile(np.array([0.62, 0.68, 0.72]), (high, wide, 1)), np.full((high, wide), 1e9)
    male(B, T, s, np.concatenate([t[1] for t in parts]).astype(float), np.concatenate([t[2] for t in parts]),
         np.concatenate([t[4] for t in parts]), tri)
    Image.fromarray((np.clip(B, 0, 1) ** 0.6 * 255).astype(np.uint8)).save(target)


if __name__ == "__main__":
    picture(sys.argv[2:], sys.argv[1])
