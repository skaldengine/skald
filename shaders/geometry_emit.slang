#pragma once
#include "material_pixel.slang"

uint bin_of(InstanceView i, Cluster c) {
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
float relief_at(InstanceView i, Cluster c, float3 at) {
    if (given(i.skinned) || (i.flags & I_LAND) != 0) return 0;
    float h = pc.f->materials[i.materials[c.counts >> 16]].relief;
    if (h <= 0) return 0;
    return length(at - pc.f->cam) - c.sphere.w * i.scale < relief_end(pc.f, h) ? h : 0;
}
void emit(InstanceView i, Cluster c, uint2 v, bool raised) {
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
