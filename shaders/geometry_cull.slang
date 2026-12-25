#pragma once
#include "cluster_grow.slang"
#include "geometry_tree.slang"
#include "material_pixel.slang"

bool is_fading(Cluster c, uint2 v) { return c.grow == 0 && level_of(v) != 0; }
bool is_cut(Instance* i, Cluster c, uint2 v) {
    if (is_fading(c, v)) return true;
    if ((i->flags & (I_CUT | I_HOLES)) != I_CUT) return (i->flags & I_HOLES) != 0;
    return (pc.f->materials[i->materials[c.counts >> 16]].flags & (M_CUT | M_PIERCED)) != 0;
}
uint bin_of(Instance* i, Cluster c) {
    float d = length(obj_center(i, c.sphere) - pc.f->cam);
    return uint(clamp(log2(max(d, .01)) * 4 + 16, 0, 63));
}
void emit_to(uint2 v, uint tris, bool cut, uint bin) {
    uint q = (cut ? Q_CUT : Q_SOLID), at = append(q + (second() ? 1 : 0), 1, 1);
    if (second()) at += pc.w->l->q[q].n;
    uint last = pc.w->max_clusters - 1;
    if (cut && !second() && saves(pc.f, T_GEOMETRY_ORDER)) {
        uint k = append(Q_ORDER, 1, 64);
        if (k < pc.w->max_nodes) {
            pc.w->nodes[0][k] = v;
            pc.w->nodes[1][k].x = bin;
            uint was;
            InterlockedAdd(pc.w->l->bins[bin], 1, was);
        }
    } else if (at < (cut ? last + 1 - pc.w->max_solid : pc.w->max_solid)) pc.w->visible[cut ? last - at : at] = v;
    uint n = WaveActiveSum(tris);
    if (WaveIsFirstLane()) InterlockedAdd(pc.w->l->q[Q_TRIS].n, n);
}
float relief_at(Instance* i, Cluster c, float3 at) {
    if (i->skinned != nullptr || (i->flags & I_LAND) != 0) return 0;
    float h = pc.f->materials[i->materials[c.counts >> 16]].relief;
    if (h <= 0) return 0;
    return length(at - pc.f->cam) - c.sphere.w * i->scale < relief_end(pc.f, h) ? h : 0;
}
void emit(Instance* i, Cluster c, uint2 v, bool raised) {
    uint tris = c.counts >> 8 & 0xff;
    bool cut = is_cut(i, c, v);
    uint leaving = WaveActiveSum(uint(is_fading(c, v) && level_of(v) >= LEAVING));
    if (WaveIsFirstLane() && leaving > 0) InterlockedAdd(pc.w->l->q[Q_LEAVING].n, leaving);
    if (raised) {
        if (c.grow != 0) v = level_pack(thing_of(v), v.y, 0);
        uint at = append(Q_DICE + (second() ? 1 : 0), 1, 1);
        if (second()) at += pc.w->l->q[Q_DICE].n;
        if (at < pc.w->max_dice) pc.w->dice[at] = v;
    } else if (cut)
        emit_to(v, tris, true, bin_of(i, c));
    else
        emit_to(v, tris, false, 0);
}
uint right_level(Instance* i, Mesh* m, Cluster c, uint2 v) {
    uint page = c.child == FINEST || c.child == HERE ? c.child : pc.f->pages->table[m->page_first + c.child];
    if (c.grow != 0) {
        float own = err_px(i, c.lod_sphere, c.lod_error), next = 511.0 / float(max(v.x >> 23, 1u));
        if (next <= 1 || own > 1 && page != NONE) return NONE;
        if ((c.grow & (GROW_CARDS | GROW_BLADES)) == 0 || (pc.f->tests & T_JUMP) != 0) return 0;
        return uint(growth(own, next) * 255 + .5);
    }
    uint there = i->skinned != nullptr ? AT_BOTH : page_ends(page);
    uint finer = there == 0 ? 0 : too_coarse(i, c.lod_sphere, c.lod_error) & there;
    uint ends = v.x >> 21 & 3 & ~finer;
    return ends == 0 ? NONE : fade_state(pc.f, ends);
}
bool turned_away(Instance* i, Cluster c, float3 at, float r) {
    if ((pc.f->materials[i->materials[c.counts >> 16]].flags & M_TWO_SIDED) != 0) return false;
    int4 q = (int4(uint4(c.cone, c.cone >> 8, c.cone >> 16, c.cone >> 24) & 255) ^ 128) - 128;
    float3 ax = normalize(float3(.00001, 0, 0) + float3(q.xyz)), w = at - pc.f->cam;
    float3 r0 = cross(i->m1.xyz, i->m2.xyz), r1 = cross(i->m2.xyz, i->m0.xyz), r2 = cross(i->m0.xyz, i->m1.xyz);
    float det = dot(i->m0.xyz, r0);
    if (q.w >= 127 || abs(det) < 1e-20) return false;
    float3 v = (r0 * w.x + r1 * w.y + r2 * w.z) * (i->scale / det);
    return dot(v, ax) >= q.w / 127.0 * length(v) + r;
}

[shader("compute")] [numthreads(64, 1, 1)]
void cull_clusters(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = queue_index(g) * 64 + t;
    if (k >= min(pc.w->l->q[Q_CLUSTERS + (second() ? 1 : 0)].n, pc.w->max_clusters)) return;
    uint2 v = pc.w->clusters[k];
    Instance* i = pc.f->instances + thing_of(v);
    Mesh* m = pc.f->meshes + i->mesh;
    Cluster c = slab(pc.f, m, v.y).c;
    uint state = right_level(i, m, c, v);
    if (state == NONE) return;
    v = level_pack(thing_of(v), v.y, state);
    if ((i->flags & I_GLASS) != 0 && (pc.f->materials[i->materials[c.counts >> 16]].flags & M_GLASS) != 0) return;
    float h = 0;
    if (i->skinned == nullptr) {
        float3 at = obj_center(i, c.sphere);
        h = relief_at(i, c, at);
        float r = c.sphere.w * i->scale + slack(i, m) + h;
        if (!in_frustum(at, r)) return;
        if ((i->flags & (I_TERRAIN | I_WIND | I_MOVED)) == 0 && turned_away(i, c, at, r)) return;
        if (second() ? occluded(at, r, false) : was_hidden(i, c.sphere, r)) {
            if (!second()) {
                uint n = append(Q_RETRY, 1, 64);
                if (n < pc.w->max_clusters) pc.w->retry[n] = v;
            }
            return;
        }
    }
    emit(i, c, v, h > 0);
}

[shader("compute")] [numthreads(64, 1, 1)]
void cull_again(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint k = queue_index(g) * 64 + t;
    if (k >= min(pc.w->l->q[Q_RETRY].n, pc.w->max_clusters)) return;
    uint2 v = pc.w->retry[k];
    Instance* i = pc.f->instances + thing_of(v);
    Mesh* m = pc.f->meshes + i->mesh;
    Cluster c = slab(pc.f, m, v.y).c;
    float3 at = obj_center(i, c.sphere);
    float h = relief_at(i, c, at), r = c.sphere.w * i->scale + slack(i, m) + h;
    if (!occluded(at, r, false)) emit(i, c, v, h > 0);
}
