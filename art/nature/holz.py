"""Stämme mit Rinde und gespaltene Scheite"""

import numpy as np
from mathutils import Matrix, Vector

from lib import fbm, grid_faces, sstep, worley


# ---------------------------------------------------------------- logs
def log_mesh(L, R, seed, char0=None, bare_amt=0.12, dens=1.0, taper=0.12, wall=0.0):
    """bark log along +X, x in [0,L]. char0 = (x centre, falloff) of the burnt zone. returns verts, faces, attrs"""
    rn = np.random.RandomState(seed)
    nu = int(L / 0.0011 * dens)
    nv = int(2 * np.pi * R / 0.0011 * dens)
    u = np.linspace(0, L, nu)
    th = np.linspace(0, 2 * np.pi, nv, endpoint=False)
    U, T = np.meshgrid(u, th, indexing="ij")
    c, s = np.cos(T), np.sin(T)
    q = np.stack([U, c * R, s * R], -1) + seed * 3.7
    base = R * (1 - taper * U / L) * (1 + 0.05 * fbm(np.stack([U * 5, c * 0.8, s * 0.8], -1) + seed, 3))
    for _ in range(rn.randint(1, 4)):  # knots
        ku, kt = rn.uniform(0.15, 0.85) * L, rn.uniform(0, 6.28)
        d = np.hypot((U - ku), R * np.angle(np.exp(1j * (T - kt))))
        kr = R * rn.uniform(0.22, 0.4)
        base += 0.28 * R * np.exp(-((d / kr) ** 2)) - 0.22 * R * np.exp(-((d / (kr * 0.42)) ** 2))
    warp = np.stack([fbm(q * 22, 3), fbm(q * 22 + 9, 3), fbm(q * 22 + 19, 3)], -1)
    pl = np.stack([q[..., 0] * 11, q[..., 1] * 74, q[..., 2] * 74], -1) + warp * np.array([0.55, 0.95, 0.95])
    F1, F2, cr = worley(pl)
    ed = F2 - F1
    plate = sstep(0.015, 0.20, ed)
    F1b, F2b, crb = worley(pl * np.array([3.4, 2.1, 2.1]) + warp * 0.6 + 4)
    flake = sstep(0.0, 0.12, F2b - F1b)
    stri = fbm(np.stack([q[..., 0] * 16, q[..., 1] * 420, q[..., 2] * 420], -1) + warp * 1.5, 3, mode="ridge")
    bark = (
        0.0058 * plate * (0.72 + 0.40 * cr)
        + plate * (0.0013 * flake + 0.0016 * crb)
        + 0.0011 * stri
        + 0.0010 * fbm(q * np.array([150, 330, 330]), 4)
    )
    bark *= np.clip(R / 0.06, 0.4, 1.1)
    bm = fbm(np.stack([U * 6, c * 1.1, s * 1.1], -1) + seed * 7, 5)
    bare = sstep(0.30 - bare_amt, 0.33 - bare_amt, bm)
    woodh = 0.0009 * fbm(
        np.stack([q[..., 0] * 5, q[..., 1] * 260, q[..., 2] * 260], -1), 4, mode="ridge"
    ) - 0.0045 * np.exp(-((fbm(np.stack([U * 2.5, c * 2.2, s * 2.2], -1) + seed, 3) / 0.018) ** 2))
    r = base + bark * (1 - bare) + woodh * bare - 0.0010 * bare
    fis = np.where(bare > 0.5, 1, plate)
    ch = np.zeros_like(U)
    if char0:
        ch = np.clip(1.25 - np.abs(U - char0[0]) / char0[1], 0, 1.15)
        ck = worley(q * np.array([50, 85, 85]))
    if char0:
        r = r - ch * (0.0055 * (1 - sstep(0, 0.16, ck[1] - ck[0])) + 0.10 * R) + ch * 0.002
    jag = lambda e: (
        0.012 * fbm(np.stack([c * 3, s * 3, 0 * c + e + seed], -1)[0], 4) + 0.10 * R * np.cos(th - rn.uniform(0, 6))
    )
    x = U.copy()
    w0 = np.clip(1 - u / 0.03, 0, 1)[:, None]
    w1 = np.clip(1 - (L - u) / 0.03, 0, 1)[:, None]
    j0, j1 = jag(1), jag(7)
    x += w0 * j0[None] + w1 * j1[None]
    V = [np.stack([x, r * c, r * s], -1).reshape(-1, 3)]
    F = [grid_faces(nu, nv, wrap_v=True, flip=True)]
    A = {k: [a.ravel()] for k, a in dict(fis=fis, bare=bare, char=ch, endr=0 * U, cellr=cr).items()}
    off = nu * nv
    nr = max(12, int(R / 0.0013 * dens))
    k = np.linspace(1, 0.002, nr)[:, None]
    for e in (0, -1):  # end faces: polar grid with radial splits
        rr = k * (r[e][None] * k**5 + r[e].mean() * (1 - k**5))
        TT = np.broadcast_to(th, rr.shape)
        y, z = rr * np.cos(TT), rr * np.sin(TT)
        jj = (j0 if e == 0 else j1)[None] * k
        sg = 1 if e == 0 else -1
        dep = 0 * rr
        for _ in range(5):
            a0 = rn.uniform(0, 6.28)
            ln = rn.uniform(0.5, 1.0)
            dd = np.abs(np.angle(np.exp(1j * (TT - a0 - 0.25 * np.sin(k * 7))))) * rr
            dep += 0.010 * np.exp(-((dd / (0.0011 + 0.0012 * k)) ** 2)) * sstep(1 - ln, 1 - ln + 0.25, k)
        dep += 0.0009 * fbm(np.stack([0 * rr, y * 260, z * 260], -1) + seed, 4)
        V.append(np.stack([(u[e] + jj + sg * dep * (k < 0.999)), y, z], -1).reshape(-1, 3))
        F.append(grid_faces(nr, nv, wrap_v=True, off=off, flip=e != 0))
        off += nr * nv
        edge = (k > 0.93) * np.ones_like(rr)
        for nm, val in dict(
            fis=0 * rr + 0.6 * edge, bare=1 - edge, char=np.broadcast_to(ch[e], rr.shape), endr=1 - edge, cellr=0 * rr
        ).items():
            A[nm].append(np.asarray(val).ravel())
    return np.vstack(V).astype(np.float32), [np.vstack(F)], {k: np.concatenate(v) for k, v in A.items()}


def align_x(a, b, roll=0.0):
    d = Vector(b) - Vector(a)
    return (
        Matrix.Translation(Vector(a)) @ d.to_track_quat("X", "Z").to_matrix().to_4x4() @ Matrix.Rotation(roll, 4, "X")
    )


# ---------------------------------------------------------------- split firewood
def split_mesh(L, R, seed):
    """quarter log: two cleaved faces, one bark face"""
    v, fs, A = log_mesh(L, R, seed, bare_amt=-0.6, dens=0.55, taper=0.03)
    v = v.copy()
    y0, z0 = v[:, 1].copy(), v[:, 2].copy()
    cut = lambda a: (
        a
        - 0.10 * R * fbm(np.stack([v[:, 0] * 6, y0 * 20, z0 * 20], -1) + seed, 3)
        - 0.0016 * fbm(np.stack([v[:, 0] * 9, y0 * 300, z0 * 300], -1), 3, mode="ridge")
    )
    ly, lz = cut(np.full(len(v), -0.10 * R)), cut(np.full(len(v), -0.05 * R) + 0) + 0
    m1 = v[:, 1] < ly
    m2 = v[:, 2] < lz
    v[:, 1] = np.maximum(v[:, 1], ly)
    v[:, 2] = np.maximum(v[:, 2], lz)
    w = (m1 | m2) & (A["endr"] < 0.5)
    A["bare"] = np.where(w, 1, A["bare"])
    A["fis"] = np.where(w, 1, A["fis"])
    return v, fs, A
