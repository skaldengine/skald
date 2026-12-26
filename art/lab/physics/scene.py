import os

import numpy as np
from scene_frame import HEAD, REST
from scene_lines import ding, lose, o, title

TARGET = os.path.join(
    os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "tests", "lab", "scenes", "physics.toml"
)
r = np.random.RandomState(4)

title("What is there to destroy")
stone = dict(shape="mesh", material="stone")
ding(name="tower", model="physics_tower", pos=(-2.6, 0, -5.6), collider=stone)
lose("physics_ground", "wood", "cylinder", (1.36, 0.075), (0, 0.075, 0), 180, (-2.6, 5.205, -5.6), name="floor")
ding(name="wall", model="physics_wall", pos=(5.6, 0, -2.2), rot=(-14, 0, 0), collider=stone)
ding(
    name="scaffold",
    model="physics_scaffold",
    pos=(1.7, 0, -5.3),
    rot=(4, 0, 0),
    collider=dict(shape="mesh", material="wood"),
)

title("Catapult: the arm hangs in a hinge, the script winds it up and lets go")
ding(
    name="catapult",
    model="physics_catapult",
    pos=(-0.6, 0, 7.2),
    rot=(8, 0, 0),
    collider=dict(shape="mesh", material="wood"),
)
lose("physics_arm", "wood", "box", (0.09, 0.08, 1.2), (0, 0, 0.9), 40, (-0.6, 1.35, 7.2), (8, 0, 0), name="arm")
ding(
    "joint",
    name="axle",
    kind="hinge",
    a="arm",
    b="catapult",
    axis=(1, 0, 0),
    limit=(-64, 7),
    target=6,
    stiffness=4000,
    damping=300,
)
for i, (x, z) in enumerate(((-2.35, 8.6), (-2.8, 8.75), (-2.5, 9.05), (-2.55, 8.8))):
    ding(
        name=f"ball{i}",
        model="physics_ball",
        pos=(x, 0.21 if i < 3 else 0.55, z),
        rot=(i * 77, i * 40, 0),
        body=dict(mass=70, fast=True),
        collider=dict(shape="sphere", size=(0.2,), material="stone"),
        tags=("ball",),
    )

title("Jars, barrels, crates")
JUG = ((0.2, 0.34, 11), (0.29, 0.415, 24), (0.135, 0.22, 4))


def jug(i, x, y, z, **k):
    wheel, h, m = JUG[i]
    lose(
        f"physics_jug{i}",
        "clay",
        "cylinder",
        (wheel, h),
        (0, h, 0),
        m,
        (x, y, z),
        (r.uniform(0, 360), 0, 0),
        tags=("jar",),
        **k,
    )


def barrel(x, y, z, **k):
    lose(
        "physics_barrel",
        "wood",
        "cylinder",
        (0.32, 0.46),
        (0, 0.46, 0),
        45,
        (x, y, z),
        (r.uniform(0, 360), 0, 0),
        tags=("barrel",),
        **k,
    )


def crate(x, y, z, w, **k):
    lose(
        "physics_crate",
        "wood",
        "box",
        (0.36, 0.375, 0.36),
        (0, 0.375, 0),
        30,
        (x, y, z),
        (w, 0, 0),
        tags=("crate",),
        **k,
    )


for i, x, z in (
    (1, 3.3, 2.7),
    (0, 3.95, 2.3),
    (0, 3.6, 3.35),
    (2, 4.15, 3.0),
    (2, 3.05, 3.4),
    (1, 4.6, 2.55),
    (2, 4.5, 3.4),
):
    jug(i, x, 0.012, z)
for x, z in ((-6.1, 3.4), (-5.4, 3.7), (-6.3, 4.2)):
    barrel(x, 0.01, z)
barrel(-5.85, 0.94, 3.75)
for x, y, z, w in ((6.9, 0.01, 1.2, 8), (7.75, 0.01, 1.35, -12), (7.3, 0.77, 1.25, 20), (6.3, 0.01, 2.2, 40)):
    crate(x, y, z, w)
lose("physics_table", "wood", "box", (0.9, 0.39, 0.45), (0, 0.39, 0), 40, (-4.3, 0.01, 0.9), (22, 0, 0), name="table")
ding("cloth", name="tablecloth", model="physics_tablecloth", pos=(-4.3, 0.835, 0.9), rot=(22, 0, 0), settle=2.5)
jug(2, -4.05, 0.82, 0.85, name="jug")

title("Cloth in the wind")
for i, (x, z, w) in enumerate(((-6.6, -4.2, 28), (0.2, -8.3, 0), (8.4, -5.2, -24))):
    lose(
        "physics_bannermast",
        "wood",
        "cylinder",
        (0.055, 2.2),
        (0, 2.2, 0),
        60,
        (x, 0.0, z),
        (w, 0, 0),
        name=f"mast{i}",
        breaks=False,
    )
    c, s = np.cos(np.radians(w)), np.sin(np.radians(w))
    d = -0.14
    ding(
        "cloth",
        name=f"banner{i}",
        model="physics_banner",
        pos=(x + s * d, 4.08, z + c * d),
        rot=(w, 0, 0),
        pin=(dict(edge="top", radius=0.02, to=f"mast{i}"),),
    )
lose("physics_mast", "wood", "cylinder", (0.055, 2.3), (0, 2.3, 0), 60, (-2.6, 5.36, -5.6), (40, 0, 0), name="flagpole")
ding(
    "cloth",
    name="flag",
    model="physics_flag",
    pos=(-2.55, 9.3, -5.6),
    rot=(-20, 0, 0),
    pin=(dict(edge="left", radius=0.02, to="flagpole"),),
)
for i, (x, z) in enumerate(((-1.62, -1.95), (1.62, -1.95), (-1.62, 1.95), (1.62, 1.95), (0, -1.95), (0, 1.95))):
    h = 2.3 if x == 0 else 1.1
    ding(
        model="physics_pole_high" if x == 0 else "physics_pole",
        pos=(-7.6 + x, 0, -0.6 + z),
        collider=dict(shape="cylinder", size=(0.04, h / 2), offset=(0, h / 2, 0), material="wood"),
    )
ding(
    "cloth",
    name="tent",
    model="physics_tent",
    pos=(-7.6, 0.02, -0.6),
    settle=2.0,
    pin=(
        dict(edge="left", radius=0.02),
        dict(edge="right", radius=0.02),
        dict(name="ridge", at=(0, 2.3, -2.0), radius=0.12),
        dict(name="ridge", at=(0, 2.3, 2.0), radius=0.12),
    ),
)

for p, w in (((-4.2, 0.07, 2.9), (30, 90, 0)), ((-3.75, 0.11, 2.6), (100, 86, 0))):
    lose("physics_shield", "wood", "box", (0.4, 0.4, 0.03), (0, 0, -0.05), 5, p, w)

title("Straw sacks to land on, and a ball of leather: soft all the way through")
for i, (x, y, z, w) in enumerate(
    ((-5.9, 0.02, 4.6, 8), (-5.2, 0.02, 4.75, -6), (-5.55, 0.42, 4.7, 84), (-5.8, 0.82, 4.6, 12), (-4.3, 0.02, 5.3, 40))
):
    ding("cloth", name=f"sack{i}", model="physics_sack", pos=(x, y, z), rot=(w + 90, 0, 0), tags=("sack",))
ding("cloth", name="medicine_ball", model="physics_leather", pos=(-5.6, 3.2, 4.65))

title("Chain bridge, bell and lamps")
P = dict(shape="box", size=(0.96, 1.1, 1.0), offset=(0, 1.1, 0), material="stone")
ding(name="pier0", model="physics_pillar", pos=(4.2, 0, 7.4), collider=P)
ding(name="pier1", model="physics_pillar", pos=(9.6, 0, 7.4), rot=(180, 0, 0), collider=P)
ding(
    "rope",
    name="bridge",
    model="physics_plank0",
    a="pier0",
    b="pier1",
    **{"from": (0.98, 2.14, 0)},
    to=(0.98, 2.14, 0),
    link=0.3,
    slack=1.05,
    box=(0.135, 0.025, 0.75),
    mass=9,
    pair=1.2,
    damping=0.9,
    strength=16000,
    material="wood",
)
ding(
    name="belfry",
    model="physics_gallows",
    pos=(7.6, 0, 4.4),
    rot=(-32, 0, 0),
    collider=dict(shape="mesh", material="wood"),
)
lose("physics_bell", "bell", "cylinder", (0.24, 0.24), (0, -0.33, 0), 90, (7.6, 2.36, 4.4), (-32, 0, 0), name="bell")
ding("joint", name="yoke", kind="ball", a="bell", b="belfry", strength=9000)
for i, x in enumerate((-1.71, 0.09, 1.89)):
    g = np.radians(4)
    p = (1.7 + x * np.cos(g) + 0.99 * np.sin(g), 3.40, -5.3 - x * np.sin(g) + 0.99 * np.cos(g))
    long = (0.72, 0.95, 0.6)[i]
    lose(
        "physics_lamp",
        "metal",
        "cylinder",
        (0.1, 0.17),
        (0, -0.2, 0),
        3,
        (p[0], p[1] - long, p[2]),
        name=f"lamp{i}",
        light=dict(color=(1.0, 0.55, 0.2), power=2.5, radius=0.05, range=7, pos=(0, -0.22, 0)),
    )
    ding(
        "rope",
        name=f"chain{i}",
        model="physics_joint",
        a="scaffold",
        b=f"lamp{i}",
        **{"from": (x, 3.40, 0.99)},
        to=(0, 0, 0),
        link=0.118,
        slack=1.0,
        radius=0.02,
        mass=0.35,
        twist=90,
        material="metal",
        strength=2500,
    )

title("Hand cart on sprung wheels: push it")
CART = dict(shape="box", size=(0.54, 0.27, 0.96), offset=(0, 0.7, 0), material="wood")
ding(
    name="cart",
    model="physics_cart",
    pos=(3.2, 0.05, 11.2),
    rot=(62, 0, 0),
    body=dict(mass=70),
    collider=CART,
    vehicle=dict(power=700, brake=900, travel=0.06, stiffness=70, damping=0.6),
)
for i, (x, z) in enumerate(((-0.66, -0.62), (0.66, -0.62), (-0.66, 0.62), (0.66, 0.62))):
    ding(
        name=f"cart/wheel{i + 1}",
        model="physics_wheel",
        pos=(x, 0.36, z),
        rot=(0 if x < 0 else 180, 0, 0),
        wheel=dict(radius=0.36),
    )

title("Those who will fly")
DRESS = (dict(cloak="physics_cloak_blue"), dict(cloak="physics_cloak_ochre"), {}, dict(cloak="physics_cloak_blue"))
for i, (x, y, z, w) in enumerate(
    (
        (3.4, 0.0, -4.0, 185),
        (6.3, 0.0, -0.6, 160),
        (6.9, 2.2, 7.4, 90),
        (-1.7, 0.0, -2.6, 178),
        (0.9, 1.8, -5.2, 180),
        (2.7, 3.55, -5.3, 170),
        (-5.0, 0, -1.8, 200),
    )
):
    ding(
        name=f"soldier{i}",
        character="physics_soldier",
        pos=(x, y, z),
        rot=(w, 0, 0),
        paint=DRESS[i % 4],
        tags=("soldier",),
    )
ding(name="hero", character="wanderer", pos=(1.6, 0, 9.2), rot=(12, 0, 0), ground=True)

title("Around the yard")
if __name__ == "__main__":
    text = HEAD + "\n".join(o) + "\n" + REST
    with open(TARGET, "w", encoding="utf8", newline="\n") as f:
        f.write(text)
    print(len(o), "Lines")
