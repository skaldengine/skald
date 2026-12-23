"""Rechnet Rauch, Brand und Explosion mit Mantaflow und schreibt sie als Bilderfolge von Volumen.
-> cache/effekte_sim/<name>.vol, dieselbe Form wie cache/art/fire.vol: je Punkt Hitze und Ruß, je 1 Byte
blender -b --python art/labor/effekte/volumen.py -- <explosion|smoke|blaze> [Auflösung]"""

import json, os, struct, sys
import bpy
import numpy as np
import openvdb as vdb

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../.."))
art = sys.argv[sys.argv.index("--") + 1 :]
name, res = art[0], int(art[1]) if len(art) > 1 else 96
# Kasten in Metern (Breite, Höhe), Bilder: erstes, Anzahl, Schritt, Überblendung für die Schleife, Punkte im Ergebnis
ARTEN = {
    "explosion": dict(kasten=(2.4, 2.1), bilder=(2, 48, 1, 0), punkte=(72, 64)),
    "smoke": dict(kasten=(1.6, 4.2), bilder=(110, 48, 2, 14), punkte=(48, 128)),
    "blaze": dict(kasten=(1.5, 2.6), bilder=(70, 48, 1, 14), punkte=(56, 96)),
}
A = ARTEN[name]
B, H = A["kasten"]
F0, N, SCHRITT, X = A["bilder"]
ENDE = F0 + (N - 1) * SCHRITT + 1
ORDNER = os.path.join(ROOT, "cache", "effekte_sim", name)
rn = np.random.RandomState(11)


def bereich():
    bpy.ops.mesh.primitive_cube_add(size=1)
    d = bpy.context.object
    d.scale, d.location = (B, B, H), (0, 0, H / 2 - 0.02)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    m = d.modifiers.new("Fluid", "FLUID")
    m.fluid_type = "DOMAIN"
    s = m.domain_settings
    s.domain_type = "GAS"
    s.resolution_max = res
    s.use_adaptive_domain = False
    s.vorticity = {"explosion": 0.9, "smoke": 0.12, "blaze": 0.25}[name]
    s.alpha, s.beta = {"explosion": (0.0, 0.55), "smoke": (0.25, 1.3), "blaze": (0.3, 1.9)}[name]
    s.burning_rate = {"explosion": 1.1, "smoke": 2.2, "blaze": 0.75}[name]
    s.flame_smoke = {"explosion": 2.2, "smoke": 2.0, "blaze": 0.8}[name]
    s.flame_vorticity, s.flame_ignition, s.flame_max_temp = 0.6, 1.4, 2.8
    s.use_dissolve_smoke = name != "smoke"
    s.dissolve_speed = 60 if name == "explosion" else 40
    s.time_scale = {"explosion": 1.3, "smoke": 1.0, "blaze": 0.9}[name]
    s.cfl_condition, s.timesteps_max, s.timesteps_min = 4, 4, 1
    for seite in "top front back left right".split():
        setattr(s, "use_collision_border_" + seite, False)
    s.use_collision_border_bottom = name == "explosion"
    s.cache_type, s.cache_directory = "ALL", ORDNER
    s.cache_frame_start, s.cache_frame_end = 1, ENDE
    s.cache_data_format, s.openvdb_cache_compress_type, s.openvdb_data_depth = "OPENVDB", "BLOSC", "16"
    return d


def quelle(p, r, menge, tempo, kurz=None):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=r, location=p)
    q = bpy.context.object.modifiers.new("Fluid", "FLUID")
    q.fluid_type = "FLOW"
    f = q.flow_settings
    f.flow_type = "BOTH"
    f.flow_behavior = "INFLOW"
    f.temperature, f.density, f.surface_distance = 1.7, 0.7, 0.6
    f.use_initial_velocity, f.velocity_factor = True, 0
    ph = rn.uniform(0, 9)
    if kurz:
        f.velocity_coord = tempo
        for bild, an in ((1, True), (kurz, True), (kurz + 1, False)):
            f.use_inflow = an
            f.fuel_amount = menge
            f.keyframe_insert("use_inflow", frame=bild)
        return
    for bild in range(1, ENDE + 1, 5):
        w = np.sin(bild * 0.11 + ph) * 0.6 + np.sin(bild * 0.29 + ph * 2) * 0.4
        f.fuel_amount = max(0.0, menge * (1 + 0.7 * w))
        f.keyframe_insert("fuel_amount", frame=bild)
        f.velocity_coord = (tempo[0] + w * 0.35, tempo[1] - w * 0.3, tempo[2])
        f.keyframe_insert("velocity_coord", frame=bild)


def quellen():
    if name == "explosion":
        for _ in range(38):
            r = rn.normal(size=3)
            r /= np.linalg.norm(r)
            r[2] = abs(r[2]) * 1.1
            t = rn.uniform(4.5, 13)
            o = r * rn.uniform(0.10, 0.30) + (0, 0, 0.12)
            quelle(tuple(o), rn.uniform(0.05, 0.11), rn.uniform(1.5, 2.6), tuple(r * t), kurz=4)
        return
    for i in range(9):
        a, r = i * 2.4, (0.20 if name == "smoke" else 0.26) * np.sqrt((i + 0.5) / 9)
        p = (r * np.cos(a), r * np.sin(a), 0.06 + rn.uniform(0, 0.05))
        quelle(p, rn.uniform(0.05, 0.085), 0.7 if name == "smoke" else 1.3, (0, 0, 0.35))


def laden():
    """Bilder × (x, y, z) × 2: Hitze, Ruß. Fehlt ein Gitter in einem Bild, ist dort nichts"""
    bilder = [F0 + (i - X) * SCHRITT for i in range(N + X)]
    aus, klein = [], (A["punkte"][0], A["punkte"][0], A["punkte"][1])
    for b in bilder:
        datei = os.path.join(ORDNER, "data", "fluid_data_%04d.vdb" % b)
        gitter = {g.name: g for g in vdb.readAll(datei)[0]}
        n = (round(res * B / max(B, H)), round(res * B / max(B, H)), round(res * H / max(B, H)))
        v = np.zeros((2, *n), np.float32)
        for k, g in enumerate(("flame", "density")):
            if g in gitter:
                gitter[g].copyToArray(v[k], ijk=(0, 0, 0))
        aus.append(kleiner(v, klein).astype(np.float32))  # gleich hier, sonst reicht der Speicher nicht
    return np.stack(aus)


def kleiner(v, ziel):
    """Mittelt ein Volumen (…, x, y, z) auf die gewünschte Größe"""
    for achse, n in zip((-3, -2, -1), ziel):
        alt = v.shape[achse]
        rand = np.linspace(0, alt, n + 1)
        s = np.concatenate([np.zeros_like(np.take(v, [0], achse)), np.cumsum(v, achse)], achse)
        u = np.minimum(rand.astype(int), alt - 1)
        w = (rand - u).reshape([-1] + [1] * (-achse - 1))
        q = np.take(s, u, achse) * (1 - w) + np.take(s, u + 1, achse) * w
        v = np.diff(q, axis=achse) * n / alt
    return v


def schreiben():
    v = laden()
    print("Hitze max", v[:, 0].max(), "Ruß p99.9", np.percentile(v[:, 1], 99.9), v.shape, flush=True)
    schleife = v[X:].copy()
    for k in range(X):  # das Ende geht in die Bilder vor dem Anfang über
        t = (k + 1) / (X + 1)
        w = np.sqrt([1 - t, t])
        w /= w.sum()
        schleife[N - X + k] = schleife[N - X + k] * w[0] + v[k] * w[1]
    schleife[:, 0] = np.clip(schleife[:, 0] / max(np.percentile(schleife[:, 0], 99.95), 1e-3), 0, 1)
    schleife[:, 1] = np.clip(schleife[:, 1] / max(np.percentile(schleife[:, 1], 99.8), 1e-3), 0, 1) ** 0.75
    # nach Engine-Achsen: Vulkan liest (z, y, x), y oben, z = −y von Blender
    e = np.transpose(schleife, (0, 3, 4, 2, 1))[:, ::-1]
    b, h = B / 2, H
    kopf = json.dumps(dict(size=[A["punkte"][0], A["punkte"][1], A["punkte"][0]], frames=N, loop=X > 0,
                           min=[-b, -0.02, -b], max=[b, h - 0.02, b])).encode()
    ziel = os.path.join(ROOT, "cache", "effekte_sim", name + ".vol")
    with open(ziel + ".tmp", "wb") as f:
        f.write(b"SKVL" + struct.pack("<I", len(kopf)) + kopf)
        f.write((np.ascontiguousarray(e) * 255 + 0.5).astype(np.uint8).tobytes())
    os.replace(ziel + ".tmp", ziel)
    print(ziel, os.path.getsize(ziel) >> 20, "MB", e.shape, flush=True)


if not os.path.exists(os.path.join(ORDNER, "data", "fluid_data_%04d.vdb" % (ENDE - 1))):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.frame_start, sc.frame_end, sc.render.fps = 1, ENDE, 24
    d = bereich()
    quellen()
    bpy.context.view_layer.objects.active = d
    for o in sc.objects:
        o.select_set(o == d)
    os.makedirs(ORDNER, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(ORDNER, name + ".blend"))
    print("BAKE", bpy.ops.fluid.bake_all(), flush=True)
schreiben()
