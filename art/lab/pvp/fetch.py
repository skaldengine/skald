import hashlib
import json
import os
import sys
import urllib.request

TARGET = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../cache/pvp_sources"))
MODELS = {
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
AREAS = {
    "2k": "concrete_floor_damaged_01 brick_wall_10 corrugated_iron_02 rusty_metal_04 plastered_wall_04 metal_plate_02 "
    "rusty_metal_grid green_metal_rust blue_metal_plate concrete_wall_008",
}


def hole(u):
    r = urllib.request.Request(u, headers={"User-Agent": "asset-fetch/1.0"})
    return urllib.request.urlopen(r, timeout=300).read()


def load(file, target):
    if os.path.exists(target):
        return
    d = hole(file["url"])
    if hashlib.md5(d).hexdigest() != file["md5"]:
        raise SystemExit(f"{file['url']}: checksum differs")
    os.makedirs(os.path.dirname(target), exist_ok=True)
    with open(target, "wb") as f:
        f.write(d)


def safe(folder, part):
    p = os.path.abspath(os.path.join(folder, part))
    if not p.startswith(folder + os.sep):
        raise SystemExit(f"{part}: leaves its folder")
    return p


def model(name, stage):
    f = json.loads(hole(f"https://api.polyhaven.com/files/{name}"))["gltf"][stage]["gltf"]
    folder = os.path.join(TARGET, name)
    load(f, os.path.join(folder, name + ".gltf"))
    for part, d in f["include"].items():
        load(d, safe(folder, part))
    print(name, (f["size"] + sum(d["size"] for d in f["include"].values())) >> 20, "MB", flush=True)


def area(name, stage):
    f = json.loads(hole(f"https://api.polyhaven.com/files/{name}"))
    for art, short in {"Diffuse": "base", "nor_dx": "norm", "arm": "orm", "Displacement": "height"}.items():
        d = f[art][stage]
        d = d.get("png") if art == "Displacement" else d.get("jpg") or d.get("png")
        load(d, os.path.join(TARGET, "areas", f"{name}_{short}{os.path.splitext(d['url'])[1]}"))
    print(name, flush=True)


if __name__ == "__main__":
    only = sys.argv[1:]
    for was, listing in ((model, MODELS), (area, AREAS)):
        for stage, names in listing.items():
            for n in names.split():
                if not only or n in only:
                    try:
                        was(n, stage)
                    except (KeyError, OSError) as e:
                        print("FAILED", n, repr(e), flush=True)
