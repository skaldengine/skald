#pragma once
#include "common.slang"
#include "math.slang"

struct LandLook {
    uint ids[8];
    float4 ground[8];
    float3 wood;
    float wood_from;
    float3 water;
    float water_from;
    float4 turf[8];
    float4 leaf[8];
    float turf_end;
    float pad;
    uint2 paints;
};

float land_morph(InstanceView i, float d) {
    return max(saturate((d - i.tint.x) / (i.tint.y - i.tint.x)), i.tint.z);
}
void land_corner(Scene f, InstanceView i, float coarse, inout float3 p, inout float3 pp) {
    float3 now = float3(i.m0.w, i.m1.w, i.m2.w) + p, old = float3(i.p0.w, i.p1.w, i.p2.w) + pp;
    p.y = lerp(p.y, coarse, land_morph(i, distance(now, f.cam)));
    pp.y = lerp(pp.y, coarse, land_morph(i, distance(old, f.cam_prev)));
}
static const uint LAND_SIDE = 57;
uint2 land_even(uint at) {
    uint2 p = uint2(at % LAND_SIDE, at / LAND_SIDE);
    if (p.y >= LAND_SIDE) return at;
    uint2 a = p & ~1u, b = p + 1 & ~1u;
    return uint2(a.y * LAND_SIDE + a.x, b.y * LAND_SIDE + b.x);
}
float3 land_coarse_n(float c) {
    float x = floor(c / 4096);
    return oct_dec(float2(x, c - x * 4096) / 4095 * 2 - 1);
}
float land_part(uint c, uint k) { return float(c >> (k * 4) & 15) / 15; }
uint land_first(uint c) {
    uint best = 0, most = 0;
    for (uint k = 0; k < 8; k++) {
        uint n = c >> (k * 4) & 15;
        if (n > most) {
            most = n;
            best = k;
        }
    }
    return best;
}
