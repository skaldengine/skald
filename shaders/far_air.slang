#pragma once
#include "common.slang"

float4 far_air(Scene f, float2 uv, float t) {
    uint w, h, n;
    volume(air(f).aerial).GetDimensions(w, h, n);
    float s = sqrt(saturate(t / 48000));
    float4 a = volume(air(f).aerial).SampleLevel(S_LINEAR, float3(uv, s - .5 / n), 0);
    float k = saturate(s * n);
    return float4(a.rgb * k, lerp(1, a.a, k));
}
