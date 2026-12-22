"""Begehbare Strecke im Stollen der Höhle, aus der fertigen Szene gemessen. -> games/klamm/werte/stollen.toml.  python
art/hoehle_weg.py"""

import sys, os, tomllib, numpy as np
from hoehle_form import boden, weg_x
from scipy.ndimage import gaussian_filter, binary_closing

SPIEL = os.path.dirname(os.path.dirname(os.path.abspath(__file__))) + "/games/klamm/"


def netz(m):
    import klamm

    return klamm.lade(m)[0]


def messen():
    S = tomllib.load(open(SPIEL + "scenes/hoehle.toml", "rb"))
    g = 0.1
    x0, z0 = -20, 8
    nx, nz = 400, 960
    H = np.zeros((nx, nz), bool)
    C = {}
    gx, gz = np.meshgrid(x0 + g * (np.arange(nx) + 0.5), z0 + g * (np.arange(nz) + 0.5), indexing="ij")
    G = boden(gx, gz)
    for e in S["entity"]:
        m = e.get("model")
        if (
            not m
            or m.startswith(
                ("hoehle_grund", "hoehle_arena", "hoehle_ring", "hoehle_treppe", "hoehle_himmel", "hoehle_mantel")
            )
            or not os.path.exists(SPIEL + f"models/{m}.skraw")
        ):
            continue
        if m not in C:
            C[m] = netz(m)
        a, b, c = np.radians(e.get("rot", [0, 0, 0]))
        k = np.array(e.get("scale", 1), float)
        Ry = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
        Rx = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
        Rz = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]])
        P = (C[m] * k) @ (Ry @ Rx @ Rz).T + e["pos"]
        i = np.floor((P[:, 0] - x0) / g).astype(int)
        j = np.floor((P[:, 2] - z0) / g).astype(int)
        o = (i >= 0) & (i < nx) & (j >= 0) & (j < nz)
        P, i, j = P[o], i[o], j[o]
        h = P[:, 1] - G[i, j]
        o = (h > 0.4) & (h < 2.0)
        H[i[o], j[o]] = True
    H = binary_closing(H, iterations=3)
    z = np.arange(106, 11.9, -0.1)
    x = np.where(z > 27, weg_x(z), 0.0)
    L = np.stack([gaussian_filter(x, 8, mode="nearest"), z], 1)

    # Die Mitte weicht aus, wo etwas steht: zweimal in die Mitte des freien Streifens rücken
    def platz(L):
        T = np.gradient(L, axis=0)
        T /= np.linalg.norm(T, axis=1, keepdims=True)
        N = np.stack([-T[:, 1], T[:, 0]], 1)
        W = []
        for (x, z), n in zip(L, N):
            y0 = G[int(np.clip((x - x0) / g, 0, nx - 1)), int(np.clip((z - z0) / g, 0, nz - 1))]
            w = []
            for s in (-1, 1):
                u = 0.0
                while u < 4.5:
                    p = np.array([x, z]) + n * s * (u + 0.4)
                    i, j = int((p[0] - x0) / g), int((p[1] - z0) / g)
                    if (
                        not (1 <= i < nx - 1 and 1 <= j < nz - 1)
                        or H[i - 1 : i + 2, j - 1 : j + 2].any()
                        or abs(G[i, j] - y0) > 0.9
                    ):
                        break
                    u += 0.1
                w.append(u)
            W.append(w)
        return np.array(W), N

    for _ in range(3):
        W, N = platz(L)
        v = gaussian_filter((W[:, 1] - W[:, 0]) / 2, 8, mode="nearest")
        v[L[:, 1] < 30] = 0
        L = L + N * v[:, None]
    s = np.r_[0, np.cumsum(np.hypot(*np.diff(L, axis=0).T))]
    t = np.arange(0, s[-1], 0.5)
    L = np.stack([np.interp(t, s, L[:, a]) for a in (0, 1)], 1)
    W, _ = platz(L)
    W = np.stack(
        [
            gaussian_filter(np.minimum.reduce([np.roll(W[:, a], k) for k in (-1, 0, 1)]), 1.0, mode="nearest")
            for a in (0, 1)
        ],
        1,
    )
    W = np.maximum(W, 0.25)
    open(SPIEL + "werte/stollen.toml", "w", newline="\n").write(
        "# Von art/hoehle_weg.py gemessen: x, z, Platz zur einen und zur anderen Seite (links, rechts in "
        "Laufrichtung)\n"
        "weg = [\n" + "".join(f"  [{x:.2f}, {z:.2f}, {a:.2f}, {b:.2f}],\n" for (x, z), (a, b) in zip(L, W)) + "]\n"
    )
    print(
        len(L),
        "Stationen",
        round(s[-1], 1),
        "m, eng:",
        [(round(float(z)), a.round(1).tolist()) for (x, z), a in zip(L, W) if a.sum() < 1.6][:14],
    )
    print([(round(float(z)), round(float(x), 1), a.round(1).tolist()) for (x, z), a in list(zip(L, W))[::12]])


if __name__ == "__main__":
    messen()
