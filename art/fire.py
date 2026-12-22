"""Simuliert das Lagerfeuer mit Mantaflow -> cache/fire_<tag>/"""

import sys, os

sys.path.insert(0, os.path.dirname(__file__))
import bpy
import numpy as np

from lib import perlin
from fire_common import logs

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
tag, res, f1, burn, vor, beta, fuel = sys.argv[sys.argv.index("--") + 1 :]
res = int(res)
f1 = int(f1)
burn, vor, beta, fuel = map(float, (burn, vor, beta, fuel))
bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene
sc.frame_start = 1
sc.frame_end = f1
sc.render.fps = 24
rn = np.random.RandomState(5)
bpy.ops.mesh.primitive_cube_add(size=1)
d = bpy.context.object
d.name = "FireDomain"
d.scale = (0.95, 0.95, 1.35)
d.location = (0, 0, 0.66)
bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
m = d.modifiers.new("Fluid", "FLUID")
m.fluid_type = "DOMAIN"
s = m.domain_settings
s.domain_type = "GAS"
s.resolution_max = res
s.use_adaptive_domain = False
s.vorticity = vor
s.alpha = 0.4
s.beta = beta
s.burning_rate = burn
s.flame_smoke = 0.35
s.flame_vorticity = 0.55
s.flame_ignition = 1.4
s.flame_max_temp = 2.6
s.use_dissolve_smoke = True
s.dissolve_speed = 22
s.time_scale = 0.85
s.cfl_condition = 4
s.timesteps_max = 3
s.timesteps_min = 1
s.use_collision_border_top = s.use_collision_border_front = s.use_collision_border_back = (
    s.use_collision_border_left
) = s.use_collision_border_right = False
s.cache_type = "ALL"
s.cache_directory = ROOT + "/cache/fire_" + tag
s.cache_frame_start = 1
s.cache_frame_end = f1
s.cache_data_format = "OPENVDB"
s.openvdb_cache_compress_type = "BLOSC"
s.openvdb_data_depth = "16"


def emitter(p, r, base):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=r, location=p)
    o = bpy.context.object
    q = o.modifiers.new("Fluid", "FLUID")
    q.fluid_type = "FLOW"
    f = q.flow_settings
    f.flow_type = "FIRE"
    f.flow_behavior = "INFLOW"
    f.temperature = 1.6
    f.surface_distance = 0.6
    f.use_initial_velocity = True
    f.velocity_factor = 0
    ph = rn.uniform(0, 50)
    for fr in range(1, f1 + 1, 5):
        n = float(perlin(np.array([[fr * 0.045 + ph, ph, 0.0]]))[0])
        f.fuel_amount = max(0.0, fuel * base * (1 + 1.9 * n))
        f.keyframe_insert("fuel_amount", frame=fr)
        f.velocity_coord = (n * 0.5, -n * 0.4, 0.12)
        f.keyframe_insert("velocity_coord", frame=fr)


for i in range(9):
    a = i * 2.4
    r = 0.17 * np.sqrt((i + 0.5) / 9)
    emitter((r * np.cos(a), r * np.sin(a), 0.05 + rn.uniform(0, 0.05)), rn.uniform(0.030, 0.05), 1.25)
for a, b, r in logs()[:7]:
    for t in (0.45, 0.72):
        emitter(a + (b - a) * t, r * 1.05, 0.75)
bpy.context.view_layer.objects.active = d
[o.select_set(o == d) for o in sc.objects]
bpy.ops.wm.save_as_mainfile(filepath=ROOT + "/cache/fire_%s.blend" % tag)
import time

t = time.time()
print("BAKE", bpy.ops.fluid.bake_all(), time.time() - t)
bpy.ops.wm.save_as_mainfile(filepath=ROOT + "/cache/fire_%s.blend" % tag)
