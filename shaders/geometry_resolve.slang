#pragma once
#include "blunt.slang"
#include "geometry_corner.slang"
#include "geometry_lists.slang"
#include "material.slang"
#include "relief.slang"
#include "view.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void resolve(uint3 id: SV_DispatchThreadID) {
    RICH = false;
    STUCK = false;
    FINE = false;
    pixel(id);
}
[shader("compute")] [numthreads(8, 8, 1)]
void resolve_fine(uint3 id: SV_DispatchThreadID) {
    RICH = false;
    STUCK = false;
    pixel(id);
}
[shader("compute")] [numthreads(8, 8, 1)]
void resolve_rich(uint3 id: SV_DispatchThreadID) {
    RICH = true;
    STUCK = false;
    pixel(id);
}
[shader("compute")] [numthreads(8, 8, 1)]
void resolve_marked(uint3 id: SV_DispatchThreadID) {
    RICH = false;
    STUCK = true;
    pixel(id);
}
[shader("compute")] [numthreads(8, 8, 1)]
void resolve_rich_marked(uint3 id: SV_DispatchThreadID) {
    RICH = true;
    STUCK = true;
    pixel(id);
}
bool layered_at(Material* m, uint2 px) {
    if ((m->flags & M_RICH) == 0) return false;
    if (m->ends <= 0 || !saves(pc.f, T_MATERIALS_SLIM)) return true;
    return layered(view(pc.f), m->ends, T2[pc.level].Load(int3(px, 0)).x);
}
bool theirs(Material* m) {
    bool rich = (m->flags & M_RICH) != 0;
    return RICH ? !rich : rich && (!FINE || m->ends <= 0);
}
bool owned(Instance* i, Cluster c) {
    return (i->flags & I_OWN) != 0
        && (!saves(pc.f, T_MATERIALS_OWN) || (i->flags & I_MOVED) != 0
            || (pc.f->materials[i->materials[c.counts >> 16]].flags & M_OWN) != 0);
}
float2 blown(InstanceView i, float3 world, float3 local) {
    if ((i.flags & I_WIND) == 0 || !given(i.rays)) return 0;
    return blown_to(world - xform(i.m0, i.m1, i.m2, local));
}
static const uint SPLIT = 2;
void pixel(uint3 id) {
    if (any(id.xy >= pc.size)) return;
    uint n = TU[pc.vis].Load(int3(id.xy, 0));
#ifdef OWN
    if (n == 0) return;
#endif
    bool split = (pc.phase & SPLIT) != 0;
    if (n == 0) {
        if (split && RICH) return;
        RW[pc.dst[0]][id.xy] = 0;
        RW[pc.dst[1]][id.xy] = 0;
        RW[pc.dst[2]][id.xy] = 0;
        float2 uv = (float2(id.xy) + .5) * pc.f->res_inv;
        float4 h = mul(pc.f->vp_prev, float4(ray_dir(pc.f, uv), 0));
        float2 mv = h.w > 1e-6 ? h.xy / h.w * .5 + .5 - (uv - pc.f->jitter * pc.f->res_inv) : 0;
        RW[pc.dst[3]][id.xy] = float4(mv, 0, 0);
        RW[pc.dst[4]][id.xy] = 0;
        RW[pc.dst[5]][id.xy] = 0;
        return;
    }
    Frame* f = pc.f;
    uint at = (n - 1) >> 7;
    if (at >= pc.w->max_clusters + pc.w->max_patches) return;
    uint2 c = pc.w->visible[at];
    bool raised = !BARE && at >= pc.w->max_clusters;
    c.x = thing_of(c);
    InstanceView i = view(f->instances, c.x);
#ifndef OWN
    if ((i->flags & I_LAND) != 0) return;
#endif
    MeshView m = view(f->meshes, i->mesh);
    Slab sl;
    uint3 k = 0;
    Point e[3];
    float3 now[3], old[3];
#ifdef OWN
    float3 calm[3];
#endif
    if (raised) {
        Shard p = open_patch(f, pc.w->visible[at]);
        sl = p.s;
#ifndef OWN
        if (owned(i, sl.c)) return;
#endif
        if (split && theirs(f->materials + i->materials[sl.c.counts >> 16])) return;
        [loop]
        for (uint n0 = 0; n0 < 3; n0++) {
            e[n0] = patch_corner(p, grid_corner(n - 1 & 127, n0), now[n0], old[n0]);
#ifdef OWN
            calm[n0] = now[n0];
#endif
        }
    } else {
        sl = slab_drawn(f, m, pc.w->visible[at]);
#ifndef OWN
        if (owned(i, sl.c)) return;
#endif
        if (split && theirs(f->materials + i->materials[sl.c.counts >> 16])) return;
        k = slab_tri(m, sl, n - 1 & 127);
        [loop]
        for (uint n0 = 0; n0 < 3; n0++) {
            e[n0] = drawn_point(m, sl, k[n0]);
            if (BARE) {
                now[n0] = xform(i.m0, i.m1, i.m2, e[n0].pos);
                old[n0] = xform(i.p0, i.p1, i.p2, e[n0].pos);
#ifdef OWN_PAINTS
                blow(f, i, e[n0].color, f.time, now[n0], old[n0]);
#endif
            } else
                corner(f, i, m, sl, k[n0], e[n0].pos, e[n0].color, now[n0], old[n0]);
#ifdef OWN
            calm[n0] = OWN_FLAT;
#endif
        }
    }
    if (FINE && split) {
        Material* t = f->materials + i->materials[sl.c.counts >> 16];
        if (t->ends > 0 && layered_at(t, id.xy) != RICH) return;
    }
    Spread s;
    VOut v = surface_at(f, i, m, sl, c, k, id.xy, e, now, old, s);
    float3 windy = v.world;
#ifdef OWN
    OWN_SLOT = sl.c.counts >> 16;
    OWN_BASE = calm[0] * s.weight.x + calm[1] * s.weight.y + calm[2] * s.weight.z;
    windy = OWN_BASE;
#ifdef OWN_PAINTS
    if (BARE) windy = v.world;
#endif
#endif
    float2 away = raised || STILL ? 0 : blown(i, windy, v.local);
    GOut o = shade(v);
    float3 r1 = s.normal[1] - s.normal[0], r2 = s.normal[2] - s.normal[0];
    o.material.x = blunt(f, o.material.x, r1 * s.x.x + r2 * s.x.y, r1 * s.y.x + r2 * s.y.y);
    float3 al = o.albedo.rgb;
    al = select(al <= .0031308, al * 12.92, 1.055 * pow(max(al, 1e-5), 1 / 2.4) - .055);
    RW[pc.dst[0]][id.xy] = float4(al, o.albedo.a);
    RW[pc.dst[1]][id.xy] = o.normal;
    RW[pc.dst[2]][id.xy] = o.material;
    RW[pc.dst[3]][id.xy] = float4(o.motion.xy, away);
    RW[pc.dst[4]][id.xy] = o.emissive;
    RW[pc.dst[5]][id.xy] = o.motion.z;
}
