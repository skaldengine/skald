"""Begehbare Strecke der Klamm: Mittellinie mit freiem Raum links und rechts, aus der fertigen Szene gemessen.
-> games/klamm/werte/weg.toml.  python art/klamm_weg.py"""

import tomllib, sys
import os

import numpy as np
from scipy.ndimage import gaussian_filter

from klamm import MUND, SPIEL, UFER_P, felder, lade, pfad_x, spiegel, ufer


def linie():
    z = np.arange(75, -17.9, -0.1)
    A = np.stack([pfad_x(z), z], 1)
    B = UFER_P[UFER_P[:, 1] < -18.6][:, :2]
    P = np.vstack([A, B])
    P = np.stack([gaussian_filter(P[:, a], 6, mode="nearest") for a in (0, 1)], 1)
    s = np.r_[0, np.cumsum(np.hypot(*np.diff(P, axis=0).T))]
    t = np.arange(0, s[-1] - 1.5, 0.5)
    return np.stack([np.interp(t, s, P[:, a]) for a in (0, 1)], 1)


def messen():
    S = tomllib.load(open(SPIEL + "scenes/klamm.toml", "rb"))
    g = 0.1
    x0, z0 = -34, -66
    nx, nz = 460, 1440
    H = np.zeros((nx, nz), bool)
    C = {}
    gx, gz = np.meshgrid(x0 + g * (np.arange(nx) + 0.5), z0 + g * (np.arange(nz) + 0.5), indexing="ij")
    G = felder(gx, gz)[0]
    ud, uy = ufer(gx, gz)
    innen = (gz < MUND + 0.4) & (ud < 1.3)
    G = np.where(innen, uy, G)
    for e in S["entity"]:
        m = e.get("model")
        if not m or m in ("klamm", "pfad", "gipfel", "grotte") or abs(e["pos"][0]) > 60 or not -80 < e["pos"][2] < 90:
            continue
        if not os.path.exists(SPIEL + f"models/{m}.skraw"):
            continue
        if "tritt" in e.get("tags", []):  # darauf steigt der Held, sie engen den Weg nicht ein
            continue
        C.setdefault(m, lade(m)[0][::2])
        a, b, c = np.radians(e.get("rot", [0, 0, 0]))
        k = e.get("scale", 1)
        Ry = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
        Rx = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
        Rz = np.array([[np.cos(c), -np.sin(c), 0], [np.sin(c), np.cos(c), 0], [0, 0, 1]])
        P = C[m] * k @ (Ry @ Rx @ Rz).T + e["pos"]
        i = ((P[:, 0] - x0) / g).astype(int)
        j = ((P[:, 2] - z0) / g).astype(int)
        o = (i >= 0) & (i < nx) & (j >= 0) & (j < nz)
        P, i, j = P[o], i[o], j[o]
        h = P[:, 1] - G[i, j]
        o = (h > 0.45) & (h < 2.0)
        H[i[o], j[o]] = True
    from scipy.ndimage import binary_closing

    H = binary_closing(H, iterations=2)
    L = linie()
    T = np.gradient(L, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    N = np.stack([-T[:, 1], T[:, 0]], 1)
    raus = []
    for (x, z), n in zip(L, N):
        y0 = G[int((x - x0) / g), int((z - z0) / g)]
        w = []
        for s in (-1, 1):
            u = 0.0
            while u < 5.5:
                p = np.array([x, z]) + n * s * (u + 0.45)
                i, j = int((p[0] - x0) / g), int((p[1] - z0) / g)
                if (
                    H[max(i - 1, 0) : i + 2, max(j - 1, 0) : j + 2].any()
                    or abs(G[i, j] - y0) > 1.15
                    or G[i, j] < spiegel(p[1]) - 0.55
                ):
                    break
                u += 0.1
            w.append(u)
        raus.append(w)
    W = np.array(raus)
    W = np.stack(
        [
            gaussian_filter(np.minimum.reduce([np.roll(W[:, a], k) for k in (-1, 0, 1)]), 1.0, mode="nearest")
            for a in (0, 1)
        ],
        1,
    )
    innen = L[:, 1] < MUND + 0.2
    W[innen] = 0.75
    W = np.maximum(W, 0.25)
    os.makedirs(SPIEL + "werte", exist_ok=True)
    open(SPIEL + "werte/weg.toml", "w", newline="\n").write(
        "# Von art/klamm_weg.py gemessen: x, z, Platz zur einen und zur anderen Seite (links, rechts in Laufrichtung)\n"
        "weg = [\n" + "".join(f"  [{x:.2f}, {z:.2f}, {a:.2f}, {b:.2f}],\n" for (x, z), (a, b) in zip(L, W)) + "]\n"
    )
    print(
        len(L),
        "Stationen, eng:",
        [(round(float(z)), a.round(1).tolist()) for (x, z), a in zip(L, W) if a.sum() < 1.6 and z > MUND][:12],
    )


if __name__ == "__main__":
    messen()
