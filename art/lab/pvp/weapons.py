import glob
import os
import sys

import numpy as np

import gltf
from flinte import FLINTE_STEM, FLINTE_CLASP, flinte, flinte_stem, flinte_clasp
from shapes import Weapon
from places import ROOT
from smg import SMG_MAGAZINE, SMG_CLASP, smg, smg_magazine, smg_clasp
from weapons_parts import BRASS, cartridge


def source(n):
    f = glob.glob(os.path.join(ROOT, "cache", "pvp_sources", n, "*.gltf"))[0]
    return {(a, b): (P, N, uv, T) for a, b, P, N, uv, T in gltf.lies(f)}


def take(w, q, names, textile, about, turn=lambda v: np.stack([v[:, 2], v[:, 1], -v[:, 0]], 1), only=""):
    for (a, b), (P, N, uv, T) in q.items():
        if a in names and (not only or b.endswith(only)):
            s = textile if isinstance(textile, str) else textile[b]
            w._extra(s, turn(P) - np.asarray(about, float), turn(N), T, uv=uv)


G = "bolt_action_rifle_7_62"
RIFLE = {G: "pvp_rifle", G + "_accesories": "pvp_rifle_accesories", G + "_accesories_glass": "pvp_weapon_glass"}
GRIP = np.array([0, -0.014, 0.352])
CASTLE = np.array([0, 0.0520, 0.225])
P3 = "service_pistol_"
PISTOL = np.array([0, 0.140, 0.018])


def rifle(w, parts=True):
    q = source(G)
    take(w, q, (G, G + "_scope", G + "_wrap", G + "_trigger"), RIFLE, GRIP)
    if parts:
        take(w, q, (G + "_bolt_a", G + "_bolt_b"), RIFLE, GRIP)


def pistol(w, parts=True):
    q = source("service_pistol")
    take(w, q, (P3 + "pistol_b", P3 + "hammer_b", P3 + "trigger_b"), "pvp_pistol", PISTOL)
    if parts:
        take(w, q, (P3 + "slide_b",), "pvp_pistol", PISTOL)
        take(w, q, (P3 + "magazine_empty",), "pvp_pistol", PISTOL + [0, 0, 0.0930])


def finished():
    w = Weapon()
    smg(w)
    w.emit("pvp_smg_ich")
    smg_clasp(w, SMG_CLASP)
    smg_magazine(w, SMG_MAGAZINE)
    w.emit("pvp_smg")
    w = Weapon()
    flinte(w)
    w.emit("pvp_flinte_ich")
    flinte_stem(w, FLINTE_STEM)
    flinte_clasp(w, FLINTE_CLASP)
    w.emit("pvp_flinte")
    for n, f in (
        ("smg_clasp", smg_clasp),
        ("smg_magazine", smg_magazine),
        ("flinte_stem", flinte_stem),
        ("flinte_clasp", flinte_clasp),
    ):
        w = Weapon()
        f(w)
        w.emit("pvp_" + n)
    w = Weapon()
    cartridge(w, np.zeros(3), np.eye(3))
    w.emit("pvp_cartridge")
    w = Weapon()
    w.turn(
        BRASS,
        [
            (0.0095, 0),
            (0.0095, 0.0049),
            (0.0085, 0.0049),
            (0.0080, 0.0042),
            (0.0070, 0.0049),
            (-0.0095, 0.0047),
            (-0.0095, 0.0040),
            (0.004, 0.0040),
            (0.004, 0),
        ],
        n=14,
    )
    w.emit("pvp_sleeve")
    for n, f in (("rifle", rifle), ("pistol", pistol)):
        for z, t in (("", True), ("_ich", False)):
            w = Weapon()
            f(w, t)
            w.emit("pvp_" + n + z)
    q = source(G)
    w = Weapon()
    take(w, q, (G + "_bolt_a", G + "_bolt_b"), RIFLE, CASTLE)
    w.emit("pvp_rifle_castle")
    print("lock at", CASTLE - GRIP)
    w = Weapon()
    take(w, q, (G + "_bullet_54mm",), RIFLE, np.array([0, -0.0545, 0.200]))
    w.emit("pvp_rifle_cartridge")
    q = source("service_pistol")
    w = Weapon()
    take(w, q, (P3 + "slide_b",), "pvp_pistol", PISTOL)
    w.emit("pvp_pistol_sled")
    w = Weapon()
    take(w, q, (P3 + "magazine_empty",), "pvp_pistol", PISTOL + [0, 0, 0.0930])
    w.emit("pvp_pistol_magazine")
    w = Weapon()
    take(
        w,
        source("machete"),
        ("machete",),
        "pvp_machete",
        [0, 0, 0.145],
        lambda v: np.stack([-v[:, 0], -v[:, 2], -v[:, 1]], 1),
    )
    w.emit("pvp_machete")
    w = Weapon()
    take(w, source("stick_grenade"), ("stick_grenade",), "pvp_granate", [0, 0.03, 0], lambda v: v)
    w.emit("pvp_granate")


if __name__ == "__main__":
    finished()
    if "--gaze" in sys.argv:
        import dotpicture

        for n in ("smg", "flinte", "pistol", "rifle", "machete"):
            dotpicture.picture(dotpicture.model("pvp_" + n), ("right", "links", "eye", "upper"), 330).save(
                "cache/pvp_w_%s.png" % n
            )
