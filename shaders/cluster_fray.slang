#pragma once
#include "cluster.slang"

static const uint FRAYED = 1u << 28;
static const float FRAY_MOST = 1.5;
static const float FRAY_BLADES = 5;

float fray_more(Slab s) {
    if ((s.c.grow & FRAYED) == 0) return 0;
    return lerp(float(s.c.grow >> 16 & 63), float(s.c.grow >> 22 & 63), s.grown) * (FRAY_MOST / 63);
}
float3 fray_corner(MeshView m, Slab s, uint k) {
    uint at = s.c.vert_off + k * 5;
    return corner_pos(m, uint2(s.data[at], s.data[at + 1]));
}
float3 widen(MeshView m, Slab s, uint k, float3 was, float3 p) {
    float more = fray_more(s);
    if (more <= 0) return p;
    float3 beside = fray_corner(m, s, k ^ 1), across = was - beside;
    return p + across * ((dot(p - beside, across) / max(dot(across, across), 1e-18) - .5) * more);
}
float fray_depth(float more) {
    float lost = more / (1 + more);
    return lost * (1.5625 + .289 * lost * lost);
}
float4 fray_at(MeshView m, Slab s, uint k) {
    float more = fray_more(s);
    if (more <= 0) return 0;
    float3 a = fray_corner(m, s, k), end = fray_corner(m, s, k ^ 3), mid = (a + fray_corner(m, s, k ^ 2)) * .5;
    bool top = a.y == end.y ? (k & 2) != 0 : a.y > end.y;
    return float4((k + 1 & 2) != 0 ? 1 : -1, top ? 1 : 0, fray_depth(more), dot(mid, float3(31, 47, 61)));
}
bool fray_gap(float4 v) {
    if (v.z <= 0) return false;
    float at = (v.x * .5 + .5) * FRAY_BLADES, nr = clamp(floor(at), 0, FRAY_BLADES - 1), up = v.y * v.z;
    float high = .6 + .4 * frac(nr * .618034 + v.w), lean = frac(nr * .754878 + v.w * 7.3) * 1.8 - .9;
    return abs((at - nr) * 2 - 1 - lean * up) > 1 - up / high;
}
