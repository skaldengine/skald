import json, os, struct, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np

from valley import GAME, brook

HEAD = """# Written by art/lab/geometry/scene.py. A valley with {n} scattered copies,
# {t:.0f} billion triangles in the source
# models. Scatter without `collide` costs the game nothing per frame: the GPU picks what is visible.
height = "geometry.hgt"
[env]
sun_angle = -105
sun_height = 46
sun_strength = 13.0
sun_color = [1.0, 0.86, 0.68]
sun_size = 1.0
moon = false
sky = 1.7
sky_image = "geometry_sunflowers"
sky_turn = 0.3922
fog = 0.00055
fog_height = 60
fog_far = 900
exposure = 1.05
contrast = 1.2
vignette = 0.2
snow_cover = 0
snowfall = 0
wind = 0.7

[camera]
pos = [{hx}, {cy}, 333]
target = [{hx}, {ty}, 318]
fov = 52

[[entity]]
name = "ground"
model = "geometry_valley"
[[entity]]
name = "hero"
character = "wanderer"
pos = [{hx}, 0, 325]
ground = true
"""
TREE = ["tree_small_02", "island_tree_01", "island_tree_02", "tree_small_02", "island_tree_01"]
LITTER = [
    dict(
        models=["jacaranda_tree"],
        count=4500,
        radius=[0, 1000],
        scale=[0.55, 1.15],
        sink=0.15,
        align=0,
        tilt=4,
        spacing=9.5,
        clump=0.62,
        max_slope=36,
        height=[-20, 230],
        wind=True,
        free=13,
    ),
    dict(
        models=TREE,
        count=17000,
        radius=[0, 1010],
        scale=[0.75, 2.1],
        sink=0.06,
        align=0.1,
        tilt=6,
        spacing=3.4,
        clump=0.5,
        max_slope=44,
        height=[-20, 330],
        wind=True,
        free=8,
    ),
    dict(
        models=["coastal_cliff_02", "namaqualand_cliff_01", "coastal_cliff_04"],
        count=420,
        radius=[120, 980],
        scale=[0.8, 2.4],
        sink=2.2,
        align=0.45,
        tilt=9,
        spacing=24,
        max_slope=58,
        height=[45, 480],
        free=40,
    ),
    dict(
        models=["namaqualand_boulder_02", "namaqualand_boulder_05", "boulder_01"],
        count=26000,
        radius=[0, 1000],
        scale=[0.4, 3.6],
        sink=0.16,
        align=0.6,
        tilt=20,
        spacing=1.7,
        clump=0.5,
        max_slope=56,
        free=2.4,
    ),
    dict(
        models=["namaqualand_boulder_05", "boulder_01"],
        count=9000,
        brookside=[0, 9],
        scale=[0.12, 0.8],
        sink=0.12,
        align=0.7,
        tilt=30,
        spacing=0.9,
        clump=0.35,
    ),
    dict(
        models=["dead_tree_trunk"],
        count=2600,
        radius=[0, 900],
        scale=[0.7, 2.2],
        sink=0.02,
        align=1,
        tilt=6,
        spacing=4,
        clump=0.6,
        max_slope=34,
        free=3,
    ),
    dict(
        models=["shrub_01_a", "shrub_04_0", "shrub_04_0"],
        count=60000,
        radius=[0, 900],
        scale=[0.7, 1.9],
        sink=0.02,
        align=0.7,
        tilt=6,
        spacing=1.3,
        clump=0.5,
        max_slope=46,
        wind=True,
        rt=False,
        free=5,
    ),
    dict(
        models=["fern_02_a", "fern_02_b", "fern_02_c", "fern_02_b"],
        count=130000,
        radius=[0, 760],
        scale=[0.8, 2.2],
        sink=0.02,
        align=0.6,
        tilt=10,
        spacing=0.8,
        clump=0.62,
        max_slope=50,
        wind=True,
        rt=False,
        free=5,
    ),
    dict(
        models=["meadow0", "meadow1", "meadow2"],
        count=250000,
        radius=[0, 700],
        scale=[0.9, 1.8],
        sink=0.02,
        align=1,
        tilt=3,
        spacing=0.9,
        clump=0.3,
        max_slope=46,
        wind=True,
        rt=False,
        free=4.6,
    ),
    dict(
        models=["meadow0", "meadow1", "meadow2"],
        count=42000,
        brookside=[4.6, 34],
        scale=[0.7, 1.5],
        sink=0.02,
        align=1,
        tilt=3,
        spacing=0.62,
        clump=0.18,
        wind=True,
        rt=False,
    ),
    dict(
        models=[
            "grass_medium_01_mid_a",
            "grass_medium_01_mid_b",
            "grass_medium_01_mid_c",
            "grass_medium_01_small_a",
            "grass_medium_02_a",
            "grass_medium_02_b",
            "grass_medium_02_c",
            "celandine_01_c",
            "celandine_01_d",
            "dandelion_01_c",
        ],
        count=520000,
        brookside=[3.4, 90],
        scale=[0.8, 2.0],
        sink=0.01,
        align=1,
        tilt=8,
        max_slope=50,
        wind=True,
        rt=False,
    ),
]


def triangles(name):
    with open(f"{GAME}models/geometry_{name}.skraw", "rb") as f:
        f.read(4)
        return json.loads(f.read(struct.unpack("<I", f.read(4))[0]))["tris"]


def value(v):
    return json.dumps(v).replace("NaN", "0")


if __name__ == "__main__":
    run = [[round(float(brook(z)), 1), int(z)] for z in range(-560, 641, 12)]
    short = [p for p in run if -300 <= p[1] <= 460]
    text, n, t = "", 0, 0
    for k, s in enumerate(LITTER):
        s = dict(s, seed=311 + k, models=["geometry_" + m for m in s["models"]])
        n += s["count"]
        t += s["count"] * np.mean([triangles(m[10:]) for m in s["models"]])
        free, near = s.pop("free", 0), s.pop("brookside", None)
        if near:
            s.update(along=short, radius=near)
        elif free:
            s.update(path=run, path_width=free)
        text += "\n[[scatter]]\n" + "".join(f"{a} = {value(b)}\n" for a, b in s.items())
    h = np.fromfile(GAME + "geometry.hgt", "<f4", offset=16)
    m = int(len(h) ** 0.5)
    y = lambda x, z: float(h.reshape(m, m)[int(x + 1024), int(z + 1024)])
    x = round(float(brook(325.0)), 2)
    head = HEAD.format(n=f"{n:,}", t=t / 1e9, hx=x, cy=round(y(x, 333) + 2.2, 2), ty=round(y(x, 318) + 1.4, 2))
    open(GAME + "scenes/geometry.toml", "w", encoding="utf8", newline="\n").write(head + text)
    print(f"{n:,} copies, {t / 1e9:.1f} billion triangles")
