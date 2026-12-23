"""Schnelles Vorschaubild ohne Grafikkarte: Punkte auf den Dreiecken, das nächste zählt.
python art/labor/pvp/punktbild.py bild.png modell [modell …]"""

import sys

import numpy as np
from PIL import Image

import mensch  # noqa: F401
from skraw_lesen import lies

ANSICHT = {
    "rechts": np.array([[0, 0, -1], [0, 1, 0], [1, 0, 0]], float),
    "links": np.array([[0, 0, 1], [0, 1, 0], [-1, 0, 0]], float),
    "oben": np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]], float),
    "hinten": np.array([[1, 0, 0], [0, 1, 0], [0, 0, 1]], float),
}


def schraeg(a, b):
    a, b = np.radians(a), np.radians(b)
    h = np.array([np.sin(a) * np.cos(b), np.sin(b), np.cos(a) * np.cos(b)])
    x = np.cross([0, 1, 0], h)
    x /= np.linalg.norm(x)
    return np.stack([x, np.cross(h, x), h])


ANSICHT["schraeg"] = schraeg(60, 25)
ANSICHT["auge"] = schraeg(20, 25)
TON = np.array(
    [[0.75, 0.72, 0.68], [0.5, 0.36, 0.24], [0.9, 0.5, 0.2], [0.35, 0.5, 0.6], [0.6, 0.65, 0.5], [0.8, 0.3, 0.25]]
)


def bild(teile, ansichten, hoehe=420, dicht=5):
    """teile: Liste (P, T, Farbe)"""
    P = np.concatenate([t[0] for t in teile])
    out = []
    for a in ansichten:
        V = ANSICHT[a] if isinstance(a, str) else a
        q = P @ V.T
        lo, hi = q.min(0), q.max(0)
        k = min(hoehe / (hi[1] - lo[1]), 1500 / (hi[0] - lo[0])) * 0.94
        b, h = int((hi[0] - lo[0]) * k / 0.94) + 4, int((hi[1] - lo[1]) * k / 0.94) + 4
        B, Z = np.full((h * b, 3), 0.16), np.full(h * b, -1e9)
        rng = np.random.default_rng(1)
        for p, t, f in teile:
            e = p[t] @ V.T
            n = np.cross(e[:, 1] - e[:, 0], e[:, 2] - e[:, 0])
            fl = np.linalg.norm(n, axis=1) / 2
            n = n / (fl[:, None] * 2).clip(1e-15)
            m = n[:, 2] > 0
            z = np.minimum((fl[m] * k * k * dicht).astype(int) + 2, 40000)
            w = np.repeat(np.nonzero(m)[0], z)
            r = np.sqrt(rng.random(len(w)))[:, None]
            s = rng.random(len(w))[:, None]
            x = e[w, 0] * (1 - r) + e[w, 1] * r * (1 - s) + e[w, 2] * r * s
            L = np.clip(n[w] @ np.array([-0.4, 0.7, 0.6]), 0, 1) * 0.75 + 0.22
            i = ((hi[1] - x[:, 1]) * k + 2).astype(int).clip(0, h - 1) * b + ((x[:, 0] - lo[0]) * k + 2).astype(
                int
            ).clip(0, b - 1)
            o = np.argsort(x[:, 2])
            i, d, c = i[o], x[o, 2], (np.asarray(f) * L[:, None])[o]
            u = np.unique(i[::-1], return_index=True)
            j = len(i) - 1 - u[1]
            g = d[j] > Z[u[0]]
            Z[u[0][g]], B[u[0][g]] = d[j][g], c[j][g]
        out.append(B.reshape(h, b, 3) ** 0.6)
    w = max(o.shape[1] for o in out)
    out = [np.pad(o, ((0, 6), (0, w - o.shape[1]), (0, 0)), constant_values=0.1) for o in out]
    return Image.fromarray((np.concatenate(out) * 255).clip(0, 255).astype(np.uint8))


def modell(n):
    d = lies("games/labor/models/%s.skraw" % n)
    return [
        (d["P"], d["T"][d["M"] == i], TON[i % len(TON)]) for i in range(len(d["h"]["materials"])) if (d["M"] == i).any()
    ]


if __name__ == "__main__":
    bild([t for n in sys.argv[2:] for t in modell(n)], ("rechts", "links", "schraeg", "oben")).save(sys.argv[1])
