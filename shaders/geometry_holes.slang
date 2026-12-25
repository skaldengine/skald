#pragma once
#include "cluster.slang"
#include "common.slang"
#include "noise.slang"

uint2 only_leaf(Scene f, InstanceView i, Cluster c, uint2 v) {
    bool fades = c.grow == 0 && level_of(v) != 0;
    bool aside = seen_through(f, i.flags) > 0 && !given(i.skinned) && (i.flags & I_TERRAIN) == 0;
    if (!saves(f, T_GEOMETRY_LEAF) || fades || aside || i.dissolve != 0 || (i.flags & I_LAND) != 0) return NONE;
    MaterialView m = view(f.materials, i.materials[c.counts >> 16]);
    if ((m.flags & (M_CUT | M_PIERCED)) != M_CUT) return NONE;
    return uint2(m.a.base, asuint(m.a.tile));
}
float dither(Scene f, float2 p) {
    return frac(52.9829189 * frac(dot(p + 5.588238 * (f.number % 8), float2(.06711056, .00583715))));
}
bool dissolved(Scene f, InstanceView i, float3 local, float2 px) {
    if (i.dissolve < 0) return dither(f, px) < -i.dissolve;
    return i.dissolve > 0 && fbm3(local * 26, 4) * 1.15 < i.dissolve;
}
bool see_through(Scene f, InstanceView i, bool both, float3 world, float2 px, bool front) {
    float far = seen_through(f, i.flags);
    if (far <= 0 || given(i.skinned) || (i.flags & I_TERRAIN) != 0) return false;
    float3 fw = -f.view[2].xyz, o = world - f.cam;
    float along = dot(o, fw), side = length(o - fw * along);
    float gone = smoothstep(1.15, .55, side) * smoothstep(far - .8, far - 1.3, along) * .94;
    bool inner = !front && !both && along < 6;
    gone = max(gone, inner ? 1 : smoothstep(1.5, .8, length(o)));
    return gone > 0 && dither(f, px) < gone;
}
