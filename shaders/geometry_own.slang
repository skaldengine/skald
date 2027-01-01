#pragma once
#include "geometry_resolve.slang"
#include "geometry_tree.slang"

static const uint LISTS = 3;

groupshared uint MINE[64];
groupshared uint START[LISTS];

static const uint LARGE = 1, LEAN = 2, BLOWN = 4;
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
    if ((pc.phase & LARGE) == 0) return false;
    if (!saves(f, T_MATERIALS_SLIM) || layered_at(m, px) || (i->flags >> 16 & 31) != 0) return true;
    if (i->skinned != nullptr) return false;
    return f->contact != nullptr && m->contact > 0 && (i->flags & I_WIND) == 0 || under_decal(f, px);
}
bool stays_free_of_snow(Frame* f, Instance* i, Material* m, uint2 px) {
    if ((m->flags & M_NO_SNOW) != 0) return true;
    if (i->snow > 0) return false;
    if ((f->air->on & AIR_WEATHER) == 0) return true;
    float z = T2[pc.level].Load(int3(px, 0)).x;
    return world_of(f, (float2(px) + .5) * f->res_inv, z).y - f->origin.y + 115 <= f->air->snow_line;
}
bool is_lean(Frame* f, Instance* i, Material* m, uint2 px) {
    if ((pc.phase & LEAN) == 0 || (m->flags & M_BARE) == 0 || !saves(f, T_MATERIALS_SLIM)) return false;
    uint apart = I_MOVED | I_TERRAIN | ((pc.phase & BLOWN) != 0 ? 0 : I_WIND);
    if ((i->flags & apart) != 0 || i->skinned != nullptr) return false;
    return i->scars == 0 && i->dirt == 0 && i->wet.x < 1 && stays_free_of_snow(f, i, m, px);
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
    Material* m = pc.f->materials + id;
    uint list = needs_large(pc.f, i, m, px) ? LARGE : at < pc.w->max_clusters && is_lean(pc.f, i, m, px) ? LEAN : 0;
    return id + 1 | list << 30;
}
Queue* own_queue(uint list) {
    return list == LEAN ? (Queue*)(pc.w->own_px + pc.size.x * pc.size.y * 2) : &pc.w->l->q[Q_OWN + list];
}
uint own_count(uint list) {
    return BARE ? pc.w->own_px[pc.size.x * pc.size.y * 2 + 3] : own_queue(list)->n;
}
uint own_place(uint k, uint list) {
    uint most = pc.size.x * pc.size.y;
    return list == LARGE ? most - 1 - k : list == LEAN ? most + k : k;
}
[shader("compute")] [numthreads(8, 8, 1)]
void own_gather(uint3 id: SV_DispatchThreadID, uint t: SV_GroupIndex) {
    uint key = own_key(id.xy);
    MINE[t] = key;
    GroupMemoryBarrierWithGroupSync();
    if (t == 0) {
        uint3 all = 0;
        for (uint k = 0; k < 64; k++) all[MINE[k] >> 30] += uint(MINE[k] != 0);
        for (uint l = 0; l < LISTS; l++) {
            uint n = all[l], at = 0;
            if (n == 0) continue;
            Queue* q = own_queue(l);
            InterlockedAdd(q->n, n, at);
            uint g = (at + n + 63) / 64;
            InterlockedMax(q->x, min(g, WIDE));
            InterlockedMax(q->y, (g - 1) / WIDE + 1);
            START[l] = at;
        }
    }
    GroupMemoryBarrierWithGroupSync();
    if (key == 0) return;
    uint list = key >> 30, before = START[list];
    for (uint k = 0; k < 64; k++) {
        uint o = MINE[k];
        before += uint(o != 0 && o >> 30 == list && (o < key || o == key && k < t));
    }
    pc.w->own_px[own_place(before, list)] = id.x | id.y << 16;
}
void own_pixel(uint3 g, uint t) {
    uint k = queue_index(g) * 64 + t, list = BARE ? LEAN : RICH ? LARGE : 0;
    if (k >= own_count(list)) return;
    uint p = pc.w->own_px[own_place(k, list)];
    pixel(uint3(p & 0xffff, p >> 16, 0));
}
