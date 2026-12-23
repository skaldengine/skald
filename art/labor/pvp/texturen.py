"""Texturen der Arena aus den geholten Bildern: Flächen von Poly Haven, Hose und Stiefel von MakeHuman, Gasmaske und
Waffen. Schreibt games/labor/textures/pvp_*.png   python art/labor/pvp/texturen.py"""

import os

import numpy as np
from PIL import Image

import mensch  # noqa: F401
from orte import ROOT
from sdf import noise

Q = os.path.join(ROOT, "cache", "pvp_quellen")
OUT = os.path.join(ROOT, "games", "labor", "textures")


def lies(pfad, art="RGB"):
    return Image.open(pfad).convert(art)


def schreibe(name, base=None, norm=None, orm=None, height=None, kante=1024):
    for k, b in (("base", base), ("norm", norm), ("orm", orm), ("height", height)):
        if b is None:
            continue
        b = b if isinstance(b, Image.Image) else Image.fromarray(np.clip(b, 0, 255).astype(np.uint8))
        if b.size[0] > kante:
            b = b.resize((kante, kante), Image.LANCZOS)
        b.save(os.path.join(OUT, "pvp_%s_%s.png" % (name, k)), optimize=True)
    print("pvp_" + name, kante)


def gruen(b):
    """Normalen mit Grün nach oben umdrehen"""
    a = np.asarray(b).copy()
    a[..., 1] = 255 - a[..., 1]
    return Image.fromarray(a)


FLAECHEN = dict(
    concrete_floor_damaged_01=("boden", 2048), brick_wall_10=("ziegel", 2048), plastered_wall_04=("putz", 1024),
    corrugated_iron_02=("wellblech", 1024), rusty_metal_04=("rost", 1024), metal_plate_02=("platte", 1024),
    green_metal_rust=("lack", 1024), blue_metal_plate=("lack2", 1024),
    concrete_wall_008=("beton", 1024),
)  # fmt: skip


def flaechen():
    d = os.path.join(Q, "flaechen")
    for n, (z, k) in FLAECHEN.items():
        p = os.path.join(d, n)
        h = np.asarray(Image.open(p + "_height.png")).astype(float)
        h = h if h.ndim == 2 else h[..., 0]
        h = (h - h.min()) / max(h.max() - h.min(), 1) * 255
        schreibe(
            z,
            lies(p + "_base.jpg"),
            lies(p + "_norm.jpg"),
            lies(p + "_orm.jpg"),
            Image.fromarray(h.astype(np.uint8)),
            k,
        )


def rauschbild(k, f, saat, st=4):
    """Nahtloses Rauschen auf einer Doppelschleife"""
    u, v = np.meshgrid(np.arange(k) / k * 2 * np.pi, np.arange(k) / k * 2 * np.pi)
    p = np.stack([np.cos(u) * f, np.sin(u) * f + np.cos(v) * f, np.sin(v) * f], -1).reshape(-1, 3).astype(np.float32)
    return noise(p, 1, st, seed=saat).reshape(k, k)


def kleider():
    d = os.path.join(Q, "mh", "clothes")
    b = lies(os.path.join(d, "male_worksuit01", "male_worksuit01_diffuse.png")).resize((1024, 1024), Image.LANCZOS)
    a = np.asarray(b).astype(float)
    ao = np.asarray(
        lies(os.path.join(d, "male_worksuit01", "male_worksuit01_ao.png"), "L").resize((1024, 1024))
    ).astype(float)
    # Nur Webung und Nähte behalten, die Farbe kommt aus dem Material
    g = a.mean(-1)
    g = 120 + (g - 150) * 0.9
    r = rauschbild(1024, 1.6, 4)
    fleck = np.clip(r * 2.2 + 0.1, 0, 1)
    farbe = np.stack(
        [g * (1 - 0.25 * fleck) + 22 * fleck, g * (1 - 0.32 * fleck) + 14 * fleck, g * (1 - 0.45 * fleck)], -1
    )
    orm = np.stack([ao, 205 + 25 * fleck, ao * 0], -1)
    n = lies(os.path.join(d, "male_worksuit01", "male_worksuit01_normal.png")).resize((2048, 2048), Image.LANCZOS)
    schreibe("hose", farbe, gruen(n), orm)
    f = [os.path.join(d, "shoes03", x) for x in os.listdir(os.path.join(d, "shoes03")) if "diffuse" in x][0]
    b = lies(f).resize((1024, 1024), Image.LANCZOS)
    a = np.asarray(b).astype(float)
    hell = a.mean(-1)
    dy, dx = np.gradient(hell)
    n = np.stack([128 - dx * 5, 128 - dy * 5, np.full_like(hell, 235)], -1)
    orm = np.stack([np.full_like(hell, 255), np.clip(150 - hell * 0.4 + 40 * r, 60, 240), hell * 0], -1)
    schreibe("stiefel", a * 0.9 + 14, n, orm)


MODELLE = dict(
    old_gas_mask=("maske", 2048), bolt_action_rifle_7_62=("gewehr", 2048), service_pistol=("pistole", 2048),
    machete=("machete", 1024), stick_grenade=("granate", 1024),
)  # fmt: skip


def leder(b):
    """Das blaue Band am Griff wird braunes Leder"""
    a = np.asarray(b).astype(float)
    hell = a @ [0.3, 0.45, 0.25]
    blau = np.clip((a[..., 2] - a[..., :2].max(-1) - 14) / 40, 0, 1)[..., None]
    return Image.fromarray((a * (1 - blau) + (hell[..., None] * 1.3 + 10) * [0.95, 0.68, 0.48] * blau).astype(np.uint8))


def modelle():
    for n, (z, k) in MODELLE.items():
        d = os.path.join(Q, n, "textures")
        satz = {}
        for f in sorted(os.listdir(d)):
            for art, w in (("base", "_diff_"), ("norm", "_nor_gl_"), ("orm", "_arm_")):
                if w in f:
                    satz.setdefault(f.split(w)[0], {})[art] = lies(os.path.join(d, f))
        for s, x in satz.items():
            if z == "pistole":
                x["base"] = leder(x["base"])
            zusatz = "" if s == n or len(satz) == 1 else "_" + s.replace(n, "").strip("_")
            schreibe(z + zusatz, x["base"], gruen(x["norm"]), x["orm"], kante=k)


# Kantenlänge für alles, was größer hereinkommt, als man sieht
KLEIN = {
    1024: "barrier_ overhead_crane_ covered_car_ flood_lights_ gewehr_accesories_",
    512: "drill_press hand_truck ladder welding_cart trash_can extinguisher wall_lamp fluorescent_lights"
    " hanging_lamp utility_box power_box old_tyre trashbag cardboard_box cement_bag jerrycan shelves rack propane_tank"
    " tool_chest barrel_03",
}


def klein():
    """Was zu groß hereinkam, auf ein Maß bringen, das man noch sieht"""
    for k, namen in KLEIN.items():
        for f in os.listdir(OUT):
            if f.startswith(tuple("pvp_" + n for n in namen.split())):
                b = Image.open(os.path.join(OUT, f))
                if b.size[0] > k:
                    b.resize((k, k), Image.LANCZOS).save(os.path.join(OUT, f))


def hoehen():
    """Wer keine Höhe hat, ist eben"""
    for f in os.listdir(OUT):
        z = os.path.join(OUT, f.replace("_base.png", "_height.png"))
        if f.startswith("pvp_") and f.endswith("_base.png") and not os.path.exists(z):
            Image.new("L", Image.open(os.path.join(OUT, f)).size, 128).save(z, optimize=True)
            print(os.path.basename(z))


if __name__ == "__main__":
    flaechen()
    kleider()
    modelle()
    klein()
    hoehen()
