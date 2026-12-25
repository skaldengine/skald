#pragma once
#include "common.slang"

bool other_side(uint pane, float2 px, float w) {
    uint side = pane & 3;
    if (side == 0) return false;
    float z = abs(T2[pane >> 2].Load(int3(px, 0)).x);
    return side == 1 ? z == 0 || w <= z : z > 0 && w > z;
}
bool other_side(Frame* f, uint pane, float3 p) {
    if ((pane & 3) == 0) return false;
    float4 q = mul(f->vp, float4(p, 1));
    return q.w > f->near && other_side(pane, (q.xy / q.w * .5 + .5) * f->res, q.w);
}
