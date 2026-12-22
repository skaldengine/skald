"""Baut Scheite, Steine und Pflanzen aus dem Paket nature, legt sie als cache/blend/assets_<art>.blend ab. In Blender"""

import sys, os

sys.path.insert(0, os.path.dirname(__file__))
import bpy
import numpy as np

from lib import capped, fbm, ico, merge, mesh_obj, new_coll, spline, sstep, tube
from nature import (
    align_x,
    bark_mat,
    grass,
    grass_mat,
    join,
    log_mesh,
    needle_mat,
    needles,
    rock_mat,
    rock_mesh,
    shrub,
    snow_mat,
    split_mesh,
    sprig,
    twig_mat,
)
from fire_common import logs

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
what = sys.argv[-1]
bpy.ops.wm.read_factory_settings(use_empty=True)
S = snow_mat()


def place(name, m, v, f, A, mat, coll, snow=0.0, mask=None, seed=0):
    o = mesh_obj(name, v, f, mat, A, coll=coll)
    o.matrix_world = m
    if snow:
        R = np.array(m.to_3x3())
        w = (v @ R.T + np.array(m.translation)).astype(np.float32)
        c = capped(w, f[0], snow, seed, 30, mask=1.0 if mask is None else mask)
        mesh_obj(name + "_snow", c, f, S, coll=coll)


if what == "logs":
    B = bark_mat()
    C = new_coll("CAMPFIRE")
    for i, (a, b, r) in enumerate(logs()):
        L = float(np.linalg.norm(b - a))
        c0 = (L * 0.80, L * 0.42) if i < 7 else (0.0, 0.24) if i < 9 else (L * 0.5, 0.24)
        v, f, A = log_mesh(L, r, 20 + i, c0, bare_amt=0.12 if i % 3 else 0.3, dens=0.62)
        place(
            "FireLog%d" % i,
            align_x(a, b, i * 1.3),
            v,
            f,
            A,
            B,
            C,
            0.020 if i >= 7 else 0,
            sstep(0.25, 0.0, A["char"]) * sstep(0.12, 0.30, np.abs(v[:, 0] - c0[0])),
            i,
        )
    C = new_coll("WOODPILE")
    for i, (a, b, ro) in enumerate(
        [
            ((-0.20, 0.0, 0.02), (0.20, 0.05, 0.02), 0.1),
            ((-0.22, 0.14, 0.02), (0.18, 0.18, 0.02), 1.2),
            ((-0.16, 0.07, 0.10), (0.24, 0.10, 0.11), 0.5),
            ((0.22, -0.14, 0.015), (-0.10, -0.24, 0.02), 2.6),
            ((-0.05, 0.30, 0.02), (0.30, 0.34, 0.02), 0.3),
        ]
    ):
        v, f, A = split_mesh(0.40, 0.095, 40 + i)
        place("Split%d" % i, align_x(a, b, ro), v, f, A, B, C, 0.014, None, i)
    C = new_coll("FALLEN")
    v, f, A = log_mesh(1.7, 0.115, 71, None, 0.10, 0.36)
    place("Fallen", align_x((0, 0, 0.05), (1.55, 0.55, 0.10)), v, f, A, B, C, 0.045, None, 3)
elif what == "rocks":
    R = rock_mat()
    C = new_coll("ROCKS")
    for i, st in enumerate([(1, 0.8, 0.62), (1, 0.9, 0.7), (0.9, 1, 0.55), (1, 0.7, 0.75), (1, 0.85, 0.5)]):
        v, f, c = rock_mesh(10 + i, 7 if i < 4 else 6, st)
        a = mesh_obj("r", v, f, R, dict(cav=c), coll=C)
        b = mesh_obj("c", capped(v, f, 0.20, i, 45, fq=1.3), f, S, dict(cav=c * 0), coll=C)
        join([a, b], "Rock%d" % i)
    C = new_coll("PEBBLES")
    for i in range(4):
        v, f, c = rock_mesh(50 + i, 5, (1, 0.85, 0.7))
        mesh_obj("Peb%d" % i, v, f, R, dict(cav=c), coll=C)
    C = new_coll("CLODS")
    for i in range(5):
        v, f = ico(4)
        rn = i * 3.3
        q = (
            v
            * (1 + 0.55 * fbm(v * 1.3 + rn, 4) + 0.34 * fbm(v * 3.1 + rn, 5, gain=0.62, mode="billow"))[:, None]
            * np.array([1, 0.9, 0.75])
        )
        mesh_obj("Clod%d" % i, q, f, S, coll=C)
else:
    mats = (twig_mat(), needle_mat(), S)
    C = new_coll("SPRIGS")
    for i in range(4):
        join(sprig("sp%d" % i, i + 2, C, mats, 0.34 + 0.03 * i, 0.5 + 0.08 * (i % 3)), "Sprig%d" % i)
    C = new_coll("SHRUBS")
    for i in range(3):
        join(shrub("sh%d" % i, 6 + i, C, mats, 0.26 + 0.03 * i), "Shrub%d" % i)
    C = new_coll("GRASS")
    [grass("Grass%d" % i, 30 + i, C, grass_mat()) for i in range(3)]
    C = new_coll("BITS")
    rn = np.random.RandomState(1)
    for i in range(6):
        k_ = rn.normal(size=(5, 3)) * [0.0, 0.0022, 0.0012]
        k_[:, 0] = np.linspace(-0.5, 0.5, 5) * rn.uniform(0.018, 0.045)
        q = spline(k_, 26)
        w_ = rn.uniform(0.0004, 0.0008)
        a_ = q[14]
        d_ = np.array([0.006, rn.choice([-1, 1]) * 0.006, 0.001])
        mesh_obj(
            "Bit%d" % i,
            *merge(
                [
                    tube(q, np.linspace(w_ * 1.3, w_ * 0.6, 26) * (1 + 0.12 * rn.normal(size=26)), 7),
                    tube(
                        spline([a_, a_ + d_ * 0.6, a_ + d_ * [1.6, 1, 1]], 10), np.linspace(w_ * 0.8, w_ * 0.35, 10), 6
                    ),
                ]
            ),
            mats[0],
            coll=C,
        )
    n = 26
    mesh_obj(
        "Bit9",
        *needles(
            rn.uniform(-0.02, 0.02, (n, 3)) * [1, 1, 0.05],
            rn.normal(size=(n, 3)) * [1, 1, 0.08],
            np.full(n, 0.013),
            np.full(n, 0.0007),
            rn,
        ),
        mats[1],
        dict(rnd=np.full(n * 12, 0.9)),
        coll=C,
    )
os.makedirs(ROOT + "/cache/blend", exist_ok=True)
bpy.ops.wm.save_as_mainfile(filepath=ROOT + "/cache/blend/assets_%s.blend" % what)
