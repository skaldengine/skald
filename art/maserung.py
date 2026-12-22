"""Faserrichtung für Holz: Jeder Balken bekommt seine Maserung längs statt quer.
Die Normalen rund um einen Balken stehen alle quer zu seiner Achse, daraus ergibt sich die Richtung von selbst.
Ergebnis steckt in den UV (oktaedrisch, +3), Materialien mit `grain = true` lesen es.
python art/maserung.py haus0 …   trägt sie in fertige .skraw nach"""

import os, sys, json, struct, numpy as np
from scipy.spatial import cKDTree

HOLZ = {"blockholz", "balken", "altes_holz", "schnitzholz", "schindel"}


def _dirs():
    o = []
    for a, b in ((0, 1), (0, 2), (1, 2)):
        for k in range(18):
            v = np.zeros(3)
            v[a], v[b] = np.cos(np.radians(k * 10)), np.sin(np.radians(k * 10))
            o.append(v)
    o = np.unique(np.round(o, 6), axis=0)
    i = np.abs(o).argmax(1)
    return o * np.sign(o[np.arange(len(o)), i])[:, None]


DIRS = _dirs()


def oct(n):
    n = n / np.abs(n).sum(1, keepdims=True)
    e = n[:, :2].copy()
    m = n[:, 2] < 0
    e[m] = (1 - np.abs(n[m][:, [1, 0]])) * np.where(n[m][:, :2] >= 0, 1, -1)
    return e


def achsen(P, N, mat, vox=0.035):
    if mat == "schindel":
        g = N * N[:, 1:2] - [0, 1, 0]
        g = g / np.linalg.norm(g, axis=1, keepdims=True).clip(1e-3)
    else:
        q = np.floor(P / vox).astype(np.int64) + (1 << 20)
        key = (q[:, 0] << 42) | (q[:, 1] << 21) | q[:, 2]
        _, first, inv = np.unique(key, return_index=True, return_inverse=True)
        inv = inv.ravel()
        m = len(first)
        c = np.stack([np.bincount(inv, P[:, k], m) for k in range(3)], 1) / np.bincount(inv, minlength=m)[:, None]
        T = np.stack(
            [
                np.bincount(inv, N[:, a].astype(float) * N[:, b], m)
                for a, b in ((0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (2, 2))
            ],
            1,
        )
        T = T / (T[:, 0] + T[:, 3] + T[:, 5])[:, None].clip(1e-9)
        t = cKDTree(c)
        M = 0
        for k, r, w in ((24, 0.11, 1.0), (110, 0.42, 0.12)):
            for s in range(0, m, 60000):
                d, i = t.query(c[s : s + 60000], min(k, m), distance_upper_bound=r)
                ok = np.isfinite(d)
                i = np.where(ok, i, 0)
                v = (T[i] * (ok * np.exp(-((d.clip(0, 9) / r * 1.4) ** 2)))[..., None]).sum(1)
                v = v * w / (v[:, 0] + v[:, 3] + v[:, 5])[:, None].clip(1e-9)
                v = np.asarray(v)
                if s == 0:
                    A = [v]
                else:
                    A.append(v)
            M = M + np.concatenate(A)
        S = M[:, [0, 1, 2, 1, 3, 4, 2, 4, 5]].reshape(-1, 3, 3)
        g = np.linalg.eigh(S)[1][:, :, 0][inv]
    i = np.concatenate(
        [
            (np.abs(g[k : k + 400000] @ DIRS.T) + [0.02 if (np.abs(v) > 0.999).any() else 0 for v in DIRS]).argmax(1)
            for k in range(0, len(g), 400000)
        ]
    )
    return (oct(DIRS[i]) + 3).astype(np.float32)


DRAUSSEN = {
    "terrain",
    "mountain",
    "needles",
    "twig",
    "drygrass",
    "bann",
    "log",
    "wolle",
}  # hier entscheidet weiter allein die Neigung


def dach(P, C, z=0.07):
    """Unter Dächern liegt kein Schnee: Höhenkarte von oben, und wer mehr als 30 cm unter der höchsten Fläche liegt, ist
    geschützt. Steht in Grün (0–4/255), C in 0..1"""
    from scipy.ndimage import maximum_filter

    if np.ptp(P[:, 1]) < 1.2 or np.ptp(P[:, 0]) * np.ptp(P[:, 2]) / z / z > 4e7:
        return C
    lo = P[:, [0, 2]].min(0)
    q = ((P[:, [0, 2]] - lo) / z).astype(np.int64) + 4
    w = q.max(0) + 5
    o = np.full(w[0] * w[1], -1e9, np.float32)
    np.maximum.at(o, q[:, 0] * w[1] + q[:, 1], P[:, 1])
    o = maximum_filter(o.reshape(w), 3)
    s = np.zeros(len(P), np.float32)
    for dx in (-3, -1, 1, 3):
        for dy in (-3, -1, 1, 3):
            s += o[q[:, 0] + dx, q[:, 1] + dy] - P[:, 1] > 0.30
    s = np.clip(s / 16 * 1.5 - 0.35, 0, 1)
    C = C.copy()
    g = C[:, 1] * (1 - s)
    C[:, 1] = np.where(g < 0.021, s * 4 / 255, g)
    return C


def nachtragen(f):
    b = bytearray(open(f, "rb").read())
    n = struct.unpack("<I", b[4:8])[0]
    h = json.loads(b[8 : 8 + n])
    V, T, o = h["verts"], h["tris"], 8 + n
    if h["skinned"] or not HOLZ & set(h["materials"]) and (DRAUSSEN & set(h["materials"]) or len(sys.argv) < 2):
        return
    a = np.frombuffer(b, np.uint8)
    f32 = lambda at, k: np.frombuffer(b, "<f4", V * k, at).reshape(V, k)
    P, N = f32(o, 3), f32(o + 12 * V, 3)
    uv = f32(o + 24 * V, 2).copy()
    t = np.frombuffer(b, "<u4", T * 3, o + 36 * V).reshape(T, 3)
    m = np.frombuffer(b, "<u4", T, o + 36 * V + 12 * T)
    for k, name in enumerate(h["materials"]):
        if name in HOLZ:
            i = np.unique(t[m == k])
            uv[i] = achsen(P[i], N[i], name)
    c = np.frombuffer(b, np.uint8, V * 4, o + 32 * V).reshape(V, 4)
    c = c if DRAUSSEN & set(h["materials"]) else (dach(P, c / np.float32(255)) * 255 + 0.5).astype(np.uint8)
    del a
    out = bytes(b[: o + 24 * V]) + uv.astype("<f4").tobytes() + c.tobytes() + bytes(b[o + 36 * V :])
    open(f + ".tmp", "wb").write(out)
    os.replace(f + ".tmp", f)
    print(os.path.basename(f), "Maserung", flush=True)


if __name__ == "__main__":
    import leise

    D = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "cache", "art", "models")
    A = sys.argv[1:] or [x[:-6] for x in os.listdir(D) if x.endswith(".skraw")]
    for x in A:
        nachtragen(os.path.join(D, x + ".skraw"))
