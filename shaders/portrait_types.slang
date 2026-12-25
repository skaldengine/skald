#pragma once
#include "math.slang"

static const uint PORTRAIT_SIDE = 8;
static const uint PORTRAIT_EDGE = 80;
static const uint PORTRAIT_MIPS = 5;
static const uint PORTRAIT_GROUP = 16;
static const float PORTRAIT_WIDE = 1.06;

struct Portrait {
    float4 ball;
    uint color;
    uint shape;
    uint inner;
    uint material;
};
float3 portrait_dir(uint pic) {
    float2 e = float2(pic % PORTRAIT_SIDE, pic / PORTRAIT_SIDE) / float(PORTRAIT_SIDE - 1) * 2 - 1;
    float2 q = float2(e.x + e.y, e.x - e.y) * .5;
    return normalize(float3(q.x, max(1 - abs(q.x) - abs(q.y), 0), q.y));
}
uint portrait_pick(float3 to_eye, float dice) {
    float3 v = to_eye;
    v.y = max(v.y, 0);
    v /= max(abs(v.x) + v.y + abs(v.z), 1e-6);
    float2 g = saturate(float2(v.x + v.z, v.x - v.z) * .5 + .5) * float(PORTRAIT_SIDE - 1);
    uint2 b = min(uint2(g), PORTRAIT_SIDE - 2);
    float2 r = g - float2(b);
    bool right = r.x > r.y;
    float3 w = right ? float3(1 - r.x, r.x - r.y, r.y) : float3(1 - r.y, r.y - r.x, r.x);
    w = w * w * w;
    dice *= w.x + w.y + w.z;
    uint2 k = b;
    if (dice >= w.x) k += dice < w.x + w.y ? (right ? uint2(1, 0) : uint2(0, 1)) : uint2(1, 1);
    return k.y * PORTRAIT_SIDE + k.x;
}
float2 portrait_uv(uint pic, float2 q, float mip) {
    float rim = .5 * exp2(ceil(mip)), edge = float(PORTRAIT_EDGE);
    float2 at = clamp((q * .5 + .5) * edge, rim, edge - rim);
    return (at + float2(pic % PORTRAIT_SIDE, pic / PORTRAIT_SIDE) * edge) / (edge * float(PORTRAIT_SIDE));
}
