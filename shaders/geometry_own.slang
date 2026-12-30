#pragma once
#include "geometry_resolve.slang"
#include "geometry_tree.slang"

groupshared uint MINE[64];
groupshared uint START[2];

static const uint LARGE = 1u << 31;
static const float ABOVE = .002;

bool under_decal(Frame* f, uint2 px) {
    if (f->decals_n == 0) return false;
    float z = T2[pc.level].Load(int3(px, 0)).x;
    RayQuery<RAY_FLAG_NONE> q;
    RayDesc r;
    r.Origin = world_of(f, (float2(px) + .5) * f->res_inv, z) - float3(0, ABOVE, 0);
    r.Direction = float3(0, 1, 0);
    r.TMin = 0;
    r.TMax = ABOVE * 2;
    q.TraceRayInline(RaytracingAccelerationStructure(f->decal_world), RAY_FLAG_NONE, 0xff, r);
    return q.Proceed();
}
bool needs_large(Frame* f, Instance* i, Material* m, uint2 px) {
    if (pc.phase == 0) return false;
    if (!saves(f, T_MATERIALS_SLIM) || (m->flags & M_RICH) != 0 || (i->flags >> 16 & 31) != 0) return true;
    if (i->skinned != nullptr) return false;
    return f->contact != nullptr && m->contact > 0 && (i->flags & I_WIND) == 0 || under_decal(f, px);
}
uint own_key(uint2 px) {
    if (any(px >= pc.size)) return 0;
    uint n = TU[pc.vis].Load(int3(px, 0)), at = (n - 1) >> 7;
    if (n == 0 || at >= pc.w->max_clusters + pc.w->max_patches) return 0;
    uint2 c = pc.w->visible[at];
    Instance* i = pc.f->instances + thing_of(c);
    if ((i->flags & (I_LAND | I_OWN)) != I_OWN) return 0;
    c.x = thing_of(c);
    Cluster k;
    if (at >= pc.w->max_clusters)
        k = open_patch(pc.f, pc.w->visible[at]).s.c;
    else
        k = slab_drawn(pc.f, pc.f->meshes + i->mesh, pc.w->visible[at]).c;
    if (!owned(i, k)) return 0;
    uint id = i->materials[k.counts >> 16];
    return id + 1 | (needs_large(pc.f, i, pc.f->materials + id, px) ? LARGE : 0);
}
uint own_place(uint k, bool large) { return large ? pc.size.x * pc.size.y - 1 - k : k; }
[shader("compute")] [numthreads(8, 8, 1)]
void own_gather(uint3 id: SV_DispatchThreadID, uint t: SV_GroupIndex) {
    uint key = own_key(id.xy);
    MINE[t] = key;
    GroupMemoryBarrierWithGroupSync();
    if (t == 0) {
        uint2 all = 0;
        for (uint k = 0; k < 64; k++) all[MINE[k] >> 31] += uint(MINE[k] != 0);
        for (uint l = 0; l < 2; l++) {
            uint n = all[l], at = 0;
            if (n == 0) continue;
            Queue* q = &pc.w->l->q[Q_OWN + l];
            InterlockedAdd(q->n, n, at);
            uint g = (at + n + 63) / 64;
            InterlockedMax(q->x, min(g, WIDE));
            InterlockedMax(q->y, (g - 1) / WIDE + 1);
            START[l] = at;
        }
    }
    GroupMemoryBarrierWithGroupSync();
    if (key == 0) return;
    uint large = key >> 31, before = START[large];
    for (uint k = 0; k < 64; k++) {
        uint o = MINE[k];
        before += uint(o != 0 && o >> 31 == large && (o < key || o == key && k < t));
    }
    pc.w->own_px[own_place(before, large != 0)] = id.x | id.y << 16;
}
void own_pixel(uint3 g, uint t) {
    uint k = queue_index(g) * 64 + t;
    if (k >= pc.w->l->q[Q_OWN + uint(RICH)].n) return;
    uint p = pc.w->own_px[own_place(k, RICH)];
    pixel(uint3(p & 0xffff, p >> 16, 0));
}
