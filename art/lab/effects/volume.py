import json, os, struct, sys
import bpy
import numpy as np
import openvdb as vdb

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../.."))
art = sys.argv[sys.argv.index("--") + 1 :]
name, res = art[0], int(art[1]) if len(art) > 1 else 96
SORTS = {
    "explosion": dict(casing=(2.4, 2.1), pictures=(2, 48, 1, 0), points=(72, 64)),
    "smoke": dict(casing=(1.6, 4.2), pictures=(110, 48, 2, 14), points=(48, 128)),
    "blaze": dict(casing=(1.5, 2.6), pictures=(70, 48, 1, 14), points=(56, 96)),
}
A = SORTS[name]
B, H = A["casing"]
F0, N, STEP, X = A["pictures"]
FINISH = F0 + (N - 1) * STEP + 1
FOLDER = os.path.join(ROOT, "cache", "effects_sim", name)
rn = np.random.RandomState(11)


def extent():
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
    for side in "top front back left right".split():
        setattr(s, "use_collision_border_" + side, False)
    s.use_collision_border_bottom = name == "explosion"
    s.cache_type, s.cache_directory = "ALL", FOLDER
    s.cache_frame_start, s.cache_frame_end = 1, FINISH
    s.cache_data_format, s.openvdb_cache_compress_type, s.openvdb_data_depth = "OPENVDB", "BLOSC", "16"
    return d


def source(p, r, crowd, tempo, short=None):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=r, location=p)
    q = bpy.context.object.modifiers.new("Fluid", "FLUID")
    q.fluid_type = "FLOW"
    f = q.flow_settings
    f.flow_type = "BOTH"
    f.flow_behavior = "INFLOW"
    f.temperature, f.density, f.surface_distance = 1.7, 0.7, 0.6
    f.use_initial_velocity, f.velocity_factor = True, 0
    ph = rn.uniform(0, 9)
    if short:
        f.velocity_coord = tempo
        for picture, on in ((1, True), (short, True), (short + 1, False)):
            f.use_inflow = on
            f.fuel_amount = crowd
            f.keyframe_insert("use_inflow", frame=picture)
        return
    for picture in range(1, FINISH + 1, 5):
        w = np.sin(picture * 0.11 + ph) * 0.6 + np.sin(picture * 0.29 + ph * 2) * 0.4
        f.fuel_amount = max(0.0, crowd * (1 + 0.7 * w))
        f.keyframe_insert("fuel_amount", frame=picture)
        f.velocity_coord = (tempo[0] + w * 0.35, tempo[1] - w * 0.3, tempo[2])
        f.keyframe_insert("velocity_coord", frame=picture)


def sources():
    if name == "explosion":
        for _ in range(38):
            r = rn.normal(size=3)
            r /= np.linalg.norm(r)
            r[2] = abs(r[2]) * 1.1
            t = rn.uniform(4.5, 13)
            o = r * rn.uniform(0.10, 0.30) + (0, 0, 0.12)
            source(tuple(o), rn.uniform(0.05, 0.11), rn.uniform(1.5, 2.6), tuple(r * t), short=4)
        return
    for i in range(9):
        a, r = i * 2.4, (0.20 if name == "smoke" else 0.26) * np.sqrt((i + 0.5) / 9)
        p = (r * np.cos(a), r * np.sin(a), 0.06 + rn.uniform(0, 0.05))
        source(p, rn.uniform(0.05, 0.085), 0.7 if name == "smoke" else 1.3, (0, 0, 0.35))


def load():
    pictures = [F0 + (i - X) * STEP for i in range(N + X)]
    off, small = [], (A["points"][0], A["points"][0], A["points"][1])
    for b in pictures:
        file = os.path.join(FOLDER, "data", "fluid_data_%04d.vdb" % b)
        grid = {g.name: g for g in vdb.readAll(file)[0]}
        n = (round(res * B / max(B, H)), round(res * B / max(B, H)), round(res * H / max(B, H)))
        v = np.zeros((2, *n), np.float32)
        for k, g in enumerate(("flame", "density")):
            if g in grid:
                grid[g].copyToArray(v[k], ijk=(0, 0, 0))
        off.append(smaller(v, small).astype(np.float32))
    return np.stack(off)


def smaller(v, target):
    for axis, n in zip((-3, -2, -1), target):
        alt = v.shape[axis]
        rand = np.linspace(0, alt, n + 1)
        s = np.concatenate([np.zeros_like(np.take(v, [0], axis)), np.cumsum(v, axis)], axis)
        u = np.minimum(rand.astype(int), alt - 1)
        w = (rand - u).reshape([-1] + [1] * (-axis - 1))
        q = np.take(s, u, axis) * (1 - w) + np.take(s, u + 1, axis) * w
        v = np.diff(q, axis=axis) * n / alt
    return v


def emit():
    v = load()
    print("heat max", v[:, 0].max(), "soot p99.9", np.percentile(v[:, 1], 99.9), v.shape, flush=True)
    loop = v[X:].copy()
    for k in range(X):
        t = (k + 1) / (X + 1)
        w = np.sqrt([1 - t, t])
        w /= w.sum()
        loop[N - X + k] = loop[N - X + k] * w[0] + v[k] * w[1]
    loop[:, 0] = np.clip(loop[:, 0] / max(np.percentile(loop[:, 0], 99.95), 1e-3), 0, 1)
    loop[:, 1] = np.clip(loop[:, 1] / max(np.percentile(loop[:, 1], 99.8), 1e-3), 0, 1) ** 0.75
    e = np.transpose(loop, (0, 3, 4, 2, 1))[:, ::-1]
    b, h = B / 2, H
    head = json.dumps(dict(size=[A["points"][0], A["points"][1], A["points"][0]], frames=N, loop=X > 0,
                           min=[-b, -0.02, -b], max=[b, h - 0.02, b])).encode()
    target = os.path.join(ROOT, "cache", "effects_sim", name + ".vol")
    with open(target + ".tmp", "wb") as f:
        f.write(b"SKVL" + struct.pack("<I", len(head)) + head)
        f.write((np.ascontiguousarray(e) * 255 + 0.5).astype(np.uint8).tobytes())
    os.replace(target + ".tmp", target)
    print(target, os.path.getsize(target) >> 20, "MB", e.shape, flush=True)


if not os.path.exists(os.path.join(FOLDER, "data", "fluid_data_%04d.vdb" % (FINISH - 1))):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.frame_start, sc.frame_end, sc.render.fps = 1, FINISH, 24
    d = extent()
    sources()
    bpy.context.view_layer.objects.active = d
    for o in sc.objects:
        o.select_set(o == d)
    os.makedirs(FOLDER, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(FOLDER, name + ".blend"))
    print("BAKE", bpy.ops.fluid.bake_all(), flush=True)
emit()
