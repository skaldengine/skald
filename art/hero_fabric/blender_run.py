import sys

import bpy
import numpy as np


def run(into, off):
    D = np.load(into)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.threads_mode = "FIXED"
    sc.render.threads = 6
    high = lambda p: np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1)
    to = lambda p: np.stack([p[:, 0], p[:, 2], -p[:, 1]], 1)

    def ding(n, P, T):
        m = bpy.data.meshes.new(n)
        m.from_pydata(high(P).tolist(), [], T.tolist())
        m.update()
        o = bpy.data.objects.new(n, m)
        sc.collection.objects.link(o)
        return o

    if len(D["KT"]):
        k = ding("body", D["KP"], D["KT"])
        k.modifiers.new("c", "COLLISION")
        k.collision.thickness_outer = 0.004
        k.collision.cloth_friction = float(D["friction"])
        k.collision.use_culling = False

    def fall(P, n, self):
        o = ding("textile", P, D["Q"])
        o.shape_key_add(name="Basis")
        r = o.shape_key_add(name="cut")
        r.data.foreach_set("co", high(D["S"]).astype(np.float32).ravel())
        r.value = 0
        g = o.vertex_groups.new(name="firm")
        for i, w in zip(np.nonzero(D["firm"])[0], D["firm"][D["firm"] > 0]):
            g.add([int(i)], float(w), "REPLACE")
        c = o.modifiers.new("t", "CLOTH")
        s = c.settings
        e = c.collision_settings
        s.quality = int(D["quality"])
        s.mass = float(D["mass"])
        s.tension_stiffness = s.compression_stiffness = float(D["stiff"])
        s.shear_stiffness = float(D["stiff"]) * 0.35
        s.bending_stiffness = float(D["bend"])
        s.bending_model = "ANGULAR"
        s.tension_damping = s.compression_damping = s.shear_damping = 8
        s.bending_damping = 0.8
        s.air_damping = 2.0
        s.vertex_group_mass = "firm"
        s.pin_stiffness = 1.0
        s.rest_shape_key = o.data.shape_keys.key_blocks["cut"]
        e.distance_min = 0.004
        e.collision_quality = 2
        e.use_self_collision = self
        e.self_distance_min = 0.0022
        c.point_cache.frame_start = 1
        c.point_cache.frame_end = n
        sc.frame_end = n
        sc.frame_set(1)
        for f in range(1, n + 1):
            sc.frame_set(f)
            (f % 10 == 0) and print("  Picture", f, flush=True)
        q = o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
        a = np.empty(len(q.vertices) * 3, np.float32)
        q.vertices.foreach_get("co", a)
        bpy.data.objects.remove(o)
        return to(a.reshape(-1, 3))

    P = fall(D["P"], int(D["pictures"]), False)
    if D["self"]:
        P = fall(P, int(D["after"]), True)
    np.savez(off, P=P)


if __name__ == "__main__":
    run(*sys.argv[sys.argv.index("--") + 1 :][:2])
    sys.exit()
