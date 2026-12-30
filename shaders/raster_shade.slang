#define RASTER
#include "blunt.slang"
#include "material.slang"
#include "raster_pixels.slang"
#include "raster_surface.slang"
#include "view.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void shade_plain(uint3 id: SV_DispatchThreadID) {
    RICH = false;
    STUCK = false;
    pixel(id.xy);
}
[shader("compute")] [numthreads(8, 8, 1)]
void shade_rich(uint3 id: SV_DispatchThreadID) {
    RICH = true;
    STUCK = false;
    pixel(id.xy);
}
[shader("compute")] [numthreads(8, 8, 1)]
void shade_marked(uint3 id: SV_DispatchThreadID) {
    RICH = false;
    STUCK = true;
    pixel(id.xy);
}
[shader("compute")] [numthreads(8, 8, 1)]
void shade_rich_marked(uint3 id: SV_DispatchThreadID) {
    RICH = true;
    STUCK = true;
    pixel(id.xy);
}

void behind_all(Scene f, uint2 px) {
    float2 uv = (float2(px) + .5) * f.res_inv;
    float3 d = ray_dir(f, uv);
    if (put_lamp(f, px, d, 1e5, 0)) return;
    float3 c = through_air(f, uv, backdrop(f, d), d, f.fog_far, true);
    put(px, c, float3(motion_of(f, uv, mul(f.vp_prev, float4(d, 0))), 0), float4(0));
}

bool is_rich(Scene f, InstanceView i, uint2 seen, uint2 px) {
    Cluster c = slab_drawn(f, mesh(f, i.mesh), seen).c;
    MaterialView m = material(f, i.materials[c.counts >> 16]);
    if ((m.flags & (M_RICH | M_OWN)) != M_RICH) return false;
    return m.ends <= 0 || !saves(f, T_MATERIALS_SLIM) || layered(f, m.ends, px, front_at(px));
}

void pixel(uint2 px) {
    Scene f = scene(pc.f);
    if (any(float2(px) >= f.res)) return;
    uint n = number_at(px);
    bool split = pc.split != 0;
    if (n == 0) {
        if (!split || !RICH) behind_all(f, px);
        return;
    }
    if ((n - 1) >> 7 >= AT_FAR) return;
    uint2 seen = visible_at((n - 1) >> 7);
    InstanceView i = instance(f, thing_of(seen));
    if ((i.flags & I_LAND) != 0) return;
    if (split && is_rich(f, i, seen, px) != RICH) return;
    CHANNELS = i.channels;
    PLANT = (i.flags & I_WIND) != 0;
    Spread s;
    VOut v = surface_seen(f, seen, (n - 1) & 127, px, s);
    v.ids.x = thing_of(seen);
    GOut o = shade(v);
    float3 r1 = s.normal[1] - s.normal[0], r2 = s.normal[2] - s.normal[0];
    o.material.x = blunt(f, o.material.x, r1 * s.x.x + r2 * s.x.y, r1 * s.y.x + r2 * s.y.y);
    put_lit(f, px, o, v.world);
}
