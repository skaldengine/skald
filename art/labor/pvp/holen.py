"""Lädt die offenen Scans des Depots nach cache/pvp_quellen/<name>/.  python -I art/labor/pvp/holen.py [name …]
Poly Haven, alles CC0: Modelle als glTF, Oberflächen als einzelne Bilder."""

import hashlib
import json
import os
import sys
import urllib.request

ZIEL = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../cache/pvp_quellen"))
MODELLE = {
    "2k": "bolt_action_rifle_7_62 service_pistol machete stick_grenade old_gas_mask overhead_crane covered_car "
    "concrete_road_barrier garden_gloves_01",
    "1k": "modular_industrial_pipes_01 hanging_industrial_lamp industrial_wall_lamp caged_hanging_light "
    "portable_generator old_military_compressor wooden_military_crate old_military_crate ammo_box Barrel_01 Barrel_02 "
    "barrel_03 concrete_road_barrier_02 metal_tool_chest drill_press_01 worn_metal_rack steel_frame_shelves_01 "
    "hand_truck metal_jerrycan_green old_tyre cement_bag propane_tank power_box_01 utility_box_01 rollershutter_door "
    "modular_airduct_rectangular_01 modular_electric_cables trashbag cardboard_box_01 wooden_crate_02 "
    "ladder_sectioned_01 modular_chainlink_fence portable_welding_cart korean_fire_extinguisher_01 can_rusted "
    "mounted_fluorescent_lights metal_trash_can bench_vice_01 flood_lights",
}
FLAECHEN = {
    "2k": "concrete_floor_damaged_01 brick_wall_10 corrugated_iron_02 rusty_metal_04 plastered_wall_04 metal_plate_02 "
    "rusty_metal_grid green_metal_rust blue_metal_plate concrete_wall_008",
}


def hole(u):
    r = urllib.request.Request(u, headers={"User-Agent": "asset-fetch/1.0"})
    return urllib.request.urlopen(r, timeout=300).read()


def lade(datei, ziel):
    """Eine Datei mit Prüfsumme, nur wenn sie noch fehlt"""
    if os.path.exists(ziel):
        return
    d = hole(datei["url"])
    if hashlib.md5(d).hexdigest() != datei["md5"]:
        raise SystemExit(f"{datei['url']}: checksum differs")
    os.makedirs(os.path.dirname(ziel), exist_ok=True)
    with open(ziel, "wb") as f:
        f.write(d)


def sicher(ordner, teil):
    p = os.path.abspath(os.path.join(ordner, teil))
    if not p.startswith(ordner + os.sep):
        raise SystemExit(f"{teil}: leaves its folder")
    return p


def modell(name, stufe):
    f = json.loads(hole(f"https://api.polyhaven.com/files/{name}"))["gltf"][stufe]["gltf"]
    ordner = os.path.join(ZIEL, name)
    lade(f, os.path.join(ordner, name + ".gltf"))
    for teil, d in f["include"].items():
        lade(d, sicher(ordner, teil))
    print(name, (f["size"] + sum(d["size"] for d in f["include"].values())) >> 20, "MB", flush=True)


def flaeche(name, stufe):
    f = json.loads(hole(f"https://api.polyhaven.com/files/{name}"))
    for art, kurz in {"Diffuse": "base", "nor_dx": "norm", "arm": "orm", "Displacement": "height"}.items():
        d = f[art][stufe]
        d = d.get("png") if art == "Displacement" else d.get("jpg") or d.get("png")
        lade(d, os.path.join(ZIEL, "flaechen", f"{name}_{kurz}{os.path.splitext(d['url'])[1]}"))
    print(name, flush=True)


if __name__ == "__main__":
    nur = sys.argv[1:]
    for was, liste in ((modell, MODELLE), (flaeche, FLAECHEN)):
        for stufe, namen in liste.items():
            for n in namen.split():
                if not nur or n in nur:
                    try:
                        was(n, stufe)
                    except (KeyError, OSError) as e:
                        print("FAILED", n, repr(e), flush=True)
