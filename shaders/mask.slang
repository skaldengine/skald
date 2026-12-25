#pragma once
#include "common.slang"
#include "math.slang"

struct Over {
    float4 color: SV_Target0;
    float4 mask: SV_Target1;
};
Over over(Frame* f, float4 c) {
    float l = lum(c.rgb) * f->exposure * 2;
    float a = min(max(c.a, l / (1 + l)), .9);
    Over o;
    o.color = c;
    o.mask = float4(a, 0, 0, a);
    return o;
}
float changed(float3 before, float3 after) {
    float a = lum(before), b = lum(after);
    return min(1 - min(a, b) / max(max(a, b), 1e-6), .9);
}
