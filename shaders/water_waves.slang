#pragma once
#include "math.slang"
#include "water_types.slang"

struct Wave {
    float2 slope;
    float lap;
    float fold;
};
Wave waves_at(float2 p, float px, float amount) {
    Wave w = {};
    float3 amp = float3(.050, .075, .085) * amount;
    [unroll] for (int c = 0; c < 3; c++) {
        float lod = log2(max(px / PATCH[c] * N, 1));
        float2 uv = p / PATCH[c];
        float4 b = T2[NonUniformResourceIndex(pc.s->wave_b[c])].SampleLevel(S_REPEAT, uv, lod);
        w.slope += b.xy * amp[c];
        w.fold += (b.z + b.w) * amp[c];
        w.lap += T2[NonUniformResourceIndex(pc.s->wave_a[c])].SampleLevel(S_REPEAT, uv, lod).w * amp[c];
    }
    return w;
}
Wave waves_fine(float2 p, float px, float amount) {
    Wave w = {};
    float2 amp = float2(.075, .085) * amount;
    [unroll] for (int c = 1; c < 3; c++) {
        float lod = log2(max(px / PATCH[c] * N, 1));
        float2 uv = p / PATCH[c];
        float4 b = T2[NonUniformResourceIndex(pc.s->wave_b[c])].SampleLevel(S_REPEAT, uv, lod);
        w.slope += b.xy * amp[c - 1];
        w.fold += (b.z + b.w) * amp[c - 1];
        w.lap += T2[NonUniformResourceIndex(pc.s->wave_a[c])].SampleLevel(S_REPEAT, uv, lod).w * amp[c - 1];
    }
    return w;
}
Wave flow_waves(float2 p, float2 flow, float px, float amount) {
    float sp = length(flow);
    if (sp < .03) return waves_at(p, px, amount);
    float t = pc.f->time * .7, a = frac(t), b = frac(t + .5);
    float k = abs(a - .5) * 2;
    Wave u = waves_at(p - flow * (a - .5) / .7, px, amount), v = waves_at(p - flow * (b - .5) / .7 + 3.7, px, amount);
    float q = 1 / sqrt(sq(k) + sq(1 - k));
    Wave w;
    w.slope = lerp(u.slope, v.slope, k) * q;
    w.lap = lerp(u.lap, v.lap, k) * q;
    w.fold = lerp(u.fold, v.fold, k);
    return w;
}
float4 river_at(float2 xz, out float k) {
    k = 0;
    if (pc.s->river == NONE) return 0;
    float2 r = (xz - pc.s->ripple_pos) / pc.s->ripple_size + .5;
    float2 e = min(r, 1 - r) * 14;
    k = smoothstep(0, 1, min(e.x, e.y));
    if (k <= 0) return 0;
    return T2[pc.s->river].SampleLevel(S_LINEAR, r, 0) * float4(1, 1, 1, k);
}
