import os

import numpy as np
from PIL import Image

import human  # noqa: F401
from places import ROOT
from sdf import noise

Q = os.path.join(ROOT, "cache", "pvp_sources")
OUT = os.path.join(ROOT, "tests", "lab", "textures")


def lies(route, art="RGB"):
    return Image.open(route).convert(art)


def emit(name, base=None, norm=None, orm=None, height=None, edge=1024):
    for k, b in (("base", base), ("norm", norm), ("orm", orm), ("height", height)):
        if b is None:
            continue
        b = b if isinstance(b, Image.Image) else Image.fromarray(np.clip(b, 0, 255).astype(np.uint8))
        if b.size[0] > edge:
            b = b.resize((edge, edge), Image.LANCZOS)
        b.save(os.path.join(OUT, "pvp_%s_%s.png" % (name, k)), optimize=True)
    print("pvp_" + name, edge)


def green(b):
    a = np.asarray(b).copy()
    a[..., 1] = 255 - a[..., 1]
    return Image.fromarray(a)


AREAS = dict(
    concrete_floor_damaged_01=("ground", 2048), brick_wall_10=("brick", 2048), plastered_wall_04=("plaster", 1024),
    corrugated_iron_02=("corrugated", 1024), rusty_metal_04=("rust", 1024), metal_plate_02=("slab", 1024),
    green_metal_rust=("lacquer", 1024), blue_metal_plate=("lacquer2", 1024),
    concrete_wall_008=("concrete", 1024),
)  # fmt: skip


def areas():
    d = os.path.join(Q, "areas")
    for n, (z, k) in AREAS.items():
        p = os.path.join(d, n)
        h = np.asarray(Image.open(p + "_height.png")).astype(float)
        h = h if h.ndim == 2 else h[..., 0]
        h = (h - h.min()) / max(h.max() - h.min(), 1) * 255
        emit(
            z,
            lies(p + "_base.jpg"),
            lies(p + "_norm.jpg"),
            lies(p + "_orm.jpg"),
            Image.fromarray(h.astype(np.uint8)),
            k,
        )


def noisepicture(k, f, sowing, st=4):
    u, v = np.meshgrid(np.arange(k) / k * 2 * np.pi, np.arange(k) / k * 2 * np.pi)
    p = np.stack([np.cos(u) * f, np.sin(u) * f + np.cos(v) * f, np.sin(v) * f], -1).reshape(-1, 3).astype(np.float32)
    return noise(p, 1, st, seed=sowing).reshape(k, k)


def clothes():
    d = os.path.join(Q, "mh", "clothes")
    b = lies(os.path.join(d, "male_worksuit01", "male_worksuit01_diffuse.png")).resize((1024, 1024), Image.LANCZOS)
    a = np.asarray(b).astype(float)
    ao = np.asarray(
        lies(os.path.join(d, "male_worksuit01", "male_worksuit01_ao.png"), "L").resize((1024, 1024))
    ).astype(float)
    g = a.mean(-1)
    g = 120 + (g - 150) * 0.9
    r = noisepicture(1024, 1.6, 4)
    patch = np.clip(r * 2.2 + 0.1, 0, 1)
    colour = np.stack(
        [g * (1 - 0.25 * patch) + 22 * patch, g * (1 - 0.32 * patch) + 14 * patch, g * (1 - 0.45 * patch)], -1
    )
    orm = np.stack([ao, 205 + 25 * patch, ao * 0], -1)
    n = lies(os.path.join(d, "male_worksuit01", "male_worksuit01_normal.png")).resize((2048, 2048), Image.LANCZOS)
    emit("hose", colour, green(n), orm)
    f = [os.path.join(d, "shoes03", x) for x in os.listdir(os.path.join(d, "shoes03")) if "diffuse" in x][0]
    b = lies(f).resize((1024, 1024), Image.LANCZOS)
    a = np.asarray(b).astype(float)
    bright = a.mean(-1)
    dy, dx = np.gradient(bright)
    n = np.stack([128 - dx * 5, 128 - dy * 5, np.full_like(bright, 235)], -1)
    orm = np.stack([np.full_like(bright, 255), np.clip(150 - bright * 0.4 + 40 * r, 60, 240), bright * 0], -1)
    emit("boot", a * 0.9 + 14, n, orm)


MODELS = dict(
    old_gas_mask=("mask", 2048), bolt_action_rifle_7_62=("rifle", 2048), service_pistol=("pistol", 2048),
    machete=("machete", 1024), stick_grenade=("granate", 1024),
)  # fmt: skip


def leather(b):
    a = np.asarray(b).astype(float)
    bright = a @ [0.3, 0.45, 0.25]
    blue = np.clip((a[..., 2] - a[..., :2].max(-1) - 14) / 40, 0, 1)[..., None]
    return Image.fromarray(
        (a * (1 - blue) + (bright[..., None] * 1.3 + 10) * [0.95, 0.68, 0.48] * blue).astype(np.uint8)
    )


def models():
    for n, (z, k) in MODELS.items():
        d = os.path.join(Q, n, "textures")
        batch = {}
        for f in sorted(os.listdir(d)):
            for art, w in (("base", "_diff_"), ("norm", "_nor_gl_"), ("orm", "_arm_")):
                if w in f:
                    batch.setdefault(f.split(w)[0], {})[art] = lies(os.path.join(d, f))
        for s, x in batch.items():
            if z == "pistol":
                x["base"] = leather(x["base"])
            addition = "" if s == n or len(batch) == 1 else "_" + s.replace(n, "").strip("_")
            emit(z + addition, x["base"], green(x["norm"]), x["orm"], edge=k)


SMALL = {
    1024: "barrier_ overhead_crane_ covered_car_ flood_lights_ rifle_accesories_",
    512: "drill_press hand_truck ladder welding_cart trash_can extinguisher wall_lamp fluorescent_lights"
    " hanging_lamp utility_box power_box old_tyre trashbag cardboard_box cement_bag jerrycan shelves rack propane_tank"
    " tool_chest barrel_03",
}


def small():
    for k, names in SMALL.items():
        for f in os.listdir(OUT):
            if f.startswith(tuple("pvp_" + n for n in names.split())):
                b = Image.open(os.path.join(OUT, f))
                if b.size[0] > k:
                    b.resize((k, k), Image.LANCZOS).save(os.path.join(OUT, f))


def heights():
    for f in os.listdir(OUT):
        z = os.path.join(OUT, f.replace("_base.png", "_height.png"))
        if f.startswith("pvp_") and f.endswith("_base.png") and not os.path.exists(z):
            Image.new("L", Image.open(os.path.join(OUT, f)).size, 128).save(z, optimize=True)
            print(os.path.basename(z))


if __name__ == "__main__":
    areas()
    clothes()
    models()
    small()
    heights()
