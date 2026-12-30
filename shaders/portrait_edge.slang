#pragma once
#include "portrait_look.slang"

static const float STEEP = .3;

struct Aim {
    float3 to, x, y;
    float dist, ahead;
    bool sways;
};
void portrait_axes(InstanceView i, float3 to, out float3 x, out float3 y) {
    float3 tall = float3(i.m0.y, i.m1.y, i.m2.y);
    x = cross(tall, to);
    float side = length(x);
    if (side < .02 * length(tall)) {
        basis(to, x, y);
        return;
    }
    x /= side;
    y = cross(to, x);
}
float portrait_blur(float mip) {
    float up = ceil(mip), more = max(mip - up + 1, .01);
    float dots = mip <= 0 ? 1.2 : max(.7, 1.6 - sqrt(4 * PORTRAIT_THERE / more));
    return dots * exp2(up) * 2 / float(PORTRAIT_EDGE);
}
float3 turned(InstanceView i, float3 v) { return float3(dot(i.m0.xyz, v), dot(i.m1.xyz, v), dot(i.m2.xyz, v)); }
bool portrait_edge(Scene f, InstanceView i, PortraitView p, Aim a, out float4 edge) {
    float3 eye = to_model(i, a.to), w;
    uint3 near = portrait_near(eye, w);
    eye = normalize(eye);
    float wide = p.ball.w * PORTRAIT_WIDE;
    float2 ends = a.sways ? SWAY_ENDS * sway_most(f, portrait_tall(f, i)) : 0;
    float mip = portrait_mip(f, i, p, a.dist), blur = portrait_blur(mip), pad = blur * wide / (a.dist - a.ahead);
    float rim = (1 - blur - exp2(ceil(mip)) / float(PORTRAIT_EDGE)) * wide;
    float2 lo = 1e9, hi = -1e9;
    edge = 0;
    for (uint n = 0; n < 3; n++) {
        float3 z = portrait_dir(near[n]), x, y;
        if (dot(z, eye) < STEEP) return false;
        basis(z, x, y);
        float3 u = turned(i, x), v = turned(i, y);
        float2 more = pad * float2(abs(dot(u, a.x)) + abs(dot(v, a.x)), abs(dot(u, a.y)) + abs(dot(v, a.y)));
        float3 mid = (p.low.xyz + p.high.xyz) * .5, half = (p.high.xyz - p.low.xyz) * .5;
        float deep = dot(mid, z), thick = dot(half, abs(z));
        for (uint c = 0; c < 8; c++) {
            float3 k = float3((c & 1) != 0 ? p.high.x : p.low.x, (c & 2) != 0 ? p.high.y : p.low.y,
                (c & 4) != 0 ? p.high.z : p.low.z);
            bool smeared = max(abs(dot(k, x)), abs(dot(k, y))) > rim;
            float3 depths = PORTRAIT_FIRST * wide;
            if (smeared) depths.yz = float2(deep - thick, deep + thick);
            k -= z * dot(k, z);
            for (uint s = 0; s < 6; s++) {
                float3 at = p.ball.xyz + k + z * depths[s >> 1];
                float3 o = xform(i.m0, i.m1, i.m2, at) - f.cam + SWAY_WAY * ends[s & 1];
                float2 q = float2(dot(o, a.x), dot(o, a.y)) / max(-dot(o, a.to), f.near);
                lo = min(lo, q - more);
                hi = max(hi, q + more);
            }
        }
    }
    edge = float4(lo, hi);
    return true;
}
