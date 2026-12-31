#pragma once
#include "common.slang"

float3 world_of(Scene f, float2 uv, float z) {
    float4 p = mul(f.inv_vp, float4(uv * 2 - 1, max(z, 1e-7), 1));
    return p.xyz / p.w;
}
static const float USUAL_LENS = 2.1445;
static const float LAST = 1.02;
float sight(Scene f, float dist) { return dist * min(1, USUAL_LENS / length(f.vp_clean[1].xyz)); }
bool layered(Scene f, float ends, uint2 px, float z) {
    return sight(f, distance(world_of(f, (float2(px) + .5) * f.res_inv, z), f.cam)) < ends * LAST;
}
float drift_of(Scene f, float3 shift) { return mul(f.vp_prev, float4(shift, 0)).w; }
float was_deep(Scene f, float3 p, float drift) { return max(mul(f.vp_prev, float4(p, 1)).w + drift, f.near); }
float3 was_at(Scene f, float3 p, float2 pu, float drift) {
    float4 o = mul(f.inv_vp_prev, float4(pu * 2 - 1, f.near / was_deep(f, p, drift), 1));
    return o.xyz / o.w;
}
float3 ray_dir(Scene f, float2 uv) {
    float4 p = mul(f.inv_vp, float4(uv * 2 - 1, 1e-3, 1));
    return normalize(p.xyz / p.w - f.cam);
}
