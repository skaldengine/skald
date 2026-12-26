import glob, os, sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from form import WALL, F, rock
from sdf import ev, mesh, noise, st
from skraw import Part, write
import landform

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
M = ROOT + "/tests/lab/models/"
COARSE = float(sys.argv[1]) if len(sys.argv) > 1 else 1.0


def pieces(T, m):
    far = np.linalg.norm(np.ptp(m, 0)) / 2
    if len(T) <= 13200 and far < 8.3:
        yield T
        return
    a = np.ptp(m, 0).argmax()
    k = m[:, a] < (m[:, a].min() + m[:, a].max()) / 2 if far >= 8.3 else m[:, a] < np.median(m[:, a])
    yield from pieces(T[k], m[k])
    yield from pieces(T[~k], m[~k])


def emit(name, mat, P, N, T, C):
    n = 0
    for t in pieces(T, P[T].mean(1)):
        v, t = np.unique(t, return_inverse=True)
        write(M + f"{name}{n:02d}.skraw", [Part(mat, P[v], N[v], t.reshape(-1, 3), None, C[v])])
        n += 1
    return n


def ground_near(p):
    a, y = ground_near.chart
    i = np.clip((p[:, [2, 0]] + landform.HALF) / landform.RASTER, 0, len(a) - 1.001)
    k = i.astype(int)
    return y[k[:, 0], k[:, 1]]


def net():
    fine = mesh(rock, (-24, -5.2, -17.0), (26.5, 19.5, 38), 0.085 * COARSE, B=10, grow=2.6)
    coarse = mesh(rock, (-24, -5.2, -28.6), (26.5, 19.5, -15.8), 0.16 * COARSE, B=10, grow=2.6)
    P, N, T = [], [], []
    o = 0
    for (p, n, t), k in ((fine, 1), (coarse, -1)):
        z = p[t].mean(1)[:, 2]
        t = t[(z + 16.4) * k > -0.15]
        P, N, T = P + [p], N + [n], T + [t + o]
        o += len(p)
    return np.concatenate(P), np.concatenate(N), np.concatenate(T)


def rocks():
    P, N, T = net()
    m = P[T].mean(1)
    g = ground_near(m)
    way = (m[:, 1] < g - 0.5) | (m[:, 2] < -27.5) | (m[:, 1] < -5)
    n = N[T].mean(1)
    way |= (m[:, 2] < -18.5) & (n[:, 2] < 0.1) & (n[:, 1] < 0.8)
    way |= (m[:, 2] < -14.5) & (np.abs(m[:, 0] - 1) > 21) & (n[:, 2] < 0.1)
    T = T[~way]
    v, T = np.unique(T, return_inverse=True)
    T = T.reshape(-1, 3)
    P, N = P[v], N[v]
    print("Rock", len(P), len(T), flush=True)
    ao = np.ones(len(P), F)
    for R in (0.12, 0.4, 1.1, 2.6):
        ao *= 0.55 + 0.45 * np.clip(ev(rock, P + N * R) / R, 0, 1) ** 0.8
    moss = st(0.55, 0.9, N[:, 1]) * st(-0.25, 0.35, noise(P, 0.6, 4, 0.55, 81))
    moss = np.maximum(moss, st(0.8, 0.3, ao) * 0.5 * st(0, 0.4, noise(P, 0.9, 3, 0.5, 83)))
    C = np.stack([ao.clip(0.15, 1), 0 * ao, 0.5 + 0.5 * noise(P, 0.5, 3, 0.5, 85), moss.clip(0, 1)], 1)
    m = P[T].mean(1)
    wall = np.ones(len(T), bool)
    for k, (lo, hi) in enumerate(WALL):
        wall &= (m[:, k] > lo) & (m[:, k] < hi)
    wall &= N[T].mean(1)[:, 2] > 0.35
    CW = C.copy()
    lime = st(0.10, 0.35, noise(P, (1.3, 2.6, 1.3), 2, 0.5, 51)) * st(-0.1, 0.3, noise(P, 2.2, 2, 0.5, 87))
    CW[:, 3] = lime * 0.9
    for f in glob.glob(M + "climbing_rock[0-9]*.skraw") + glob.glob(M + "climbing_wall[0-9]*.skraw"):
        os.remove(f)
    a = emit("climbing_rock", "climbing_rock", P, N, T[~wall], C)
    b = emit("climbing_wall", "climbing_wall", P, N, T[wall], CW)
    return a, b


def scene(a, b):
    sys.path.insert(0, ROOT + "/art")
    import scenery

    t = "# Rock pieces, written by art/lab/climbing/rock.py\n"
    for name, n, more in (("rock", a, ""), ("wall", b, "climb = true\n")):
        t += f'[[place]]\ntags = ["rock"]\ncollider = {{ shape = "mesh" }}\n{more}columns = "model x y z"\nrows = """\n'
        t += "".join(f"climbing_{name}{k:02d} 0 0 0\n" for k in range(n)) + '"""\n\n'
    scenery.emit(ROOT + "/tests/lab", "climbing", t.rstrip("\n") + "\n", part="rock")


def ground():
    F_ = landform.fields()
    a, y = F_[0], F_[3]
    ground_near.chart = (a, y)
    landform.emit_heights(ROOT + "/tests/lab/climbing_ground.hgt", a, y)
    write(M + "climbing_ground.skraw", [t for _, t in landform.mesh(*F_)])


if __name__ == "__main__":
    ground()
    n = rocks()
    print("pieces:", *n)
    scene(*n)
