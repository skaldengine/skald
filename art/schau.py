"""Modelle einzeln begutachten: python art/schau.py haus1 stand0 …   schreibt die Szene `schau` (Modelle nebeneinander
auf einer Schneefläche).
Danach: skald --game weltenflug dev --headless --scene schau, skald look --at stand0"""

import os, sys, json, struct, numpy as np
import skraw
from sdf import noise

W = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
D = os.path.join(W, "cache", "art", "models")


def masse(n):
    f = open(os.path.join(D, n + ".skraw"), "rb")
    f.read(4)
    k = struct.unpack("<I", f.read(4))[0]
    h = json.loads(f.read(k))
    p = np.frombuffer(f.read(h["verts"] * 12), "<f4").reshape(-1, 3)
    return p.min(0), p.max(0)


if __name__ == "__main__":
    A = sys.argv[1:]
    if not os.path.exists(os.path.join(D, "schauboden.skraw")):
        n = 400
        g = np.linspace(-150, 150, n)
        x, z = np.meshgrid(g, g, indexing="ij")
        f = lambda a, b: (
            0.10 * noise(np.stack([a, 0 * a, b], -1).reshape(-1, 3).astype(np.float32), 0.25, 4).reshape(a.shape)
        )
        y = f(x, z)
        e = 0.1
        N = np.stack(
            [(f(x - e, z) - f(x + e, z)) / (2 * e), np.ones_like(x), (f(x, z - e) - f(x, z + e)) / (2 * e)], -1
        )
        N /= np.linalg.norm(N, axis=-1, keepdims=True)
        i = np.arange(n * n).reshape(n, n)
        a, b, c, d = i[:-1, :-1].ravel(), i[1:, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, 1:].ravel()
        C = np.zeros((n * n, 4), np.float32)
        C[:, 0] = 1
        C[:, 1] = 0
        C[:, 2] = 0.4
        skraw.write(
            os.path.join(D, "schauboden.skraw"),
            [
                skraw.Part(
                    "terrain",
                    np.stack([x, y, z], -1).reshape(-1, 3),
                    N.reshape(-1, 3),
                    np.concatenate([np.stack([a, c, b], 1), np.stack([b, c, d], 1)]),
                    None,
                    C,
                )
            ],
        )
    s = open(os.path.join(W, "games/weltenflug/scenes/weltenflug.toml"), encoding="utf8").read()
    env = s[s.index("[env]") : s.index("[camera]")]
    o = (
        "# Von art/schau.py erzeugt: Modelle zum Begutachten\n"
        + env
        + "[camera]\npos = [0, 3, 14]\ntarget = [0, 1, 0]\nfov = 45\n\n"
        '[[entity]]\nname = "schauboden"\nmodel = "schauboden"\n'
    )
    x = -60.0
    for n in A:
        a, b = masse(n)
        w = max(b[0] - a[0], b[2] - a[2])
        x += w / 2 + 3
        o += '\n[[entity]]\nname = "%s"\nmodel = "%s"\npos = [%.2f, %.2f, 0]\n' % (
            n,
            n,
            x - (a[0] + b[0]) / 2,
            0 if a[1] > -1 else 0,
        )
        x += w / 2 + 3
    open(os.path.join(W, "games/weltenflug/scenes/schau.toml"), "w", encoding="utf8", newline="\n").write(o)
    print("Breite", x + 60)
