#pragma once
#include "common.slang"

static const float LONG = 24;

float frames_mirrored(Scene f, float3 p, float2 uv, float2 way, float rough) {
    float4 q = mul(f.vp_prev, float4(p, 1));
    if (q.w <= 0) return LONG * 2;
    float2 still = q.xy / q.w * .5 + .5 - uv + f.jitter * f.res_inv;
    float soft = (.0012 + 2.5 * rough * rough) * f.res.y;
    return soft / max(length((way - still) * f.res), 1e-3);
}
float outdated(float off, float wide, float before, float level, float moved) {
    float far = off / (sqrt(wide / 13 + before) + .02 * level + 1e-5);
    return smoothstep(0, 1, far - lerp(2.5, 1, saturate(moved / 8))) * saturate(moved * 1.05 - .05);
}
bool unbroken(uint normal, uint depth, int2 px, int2 most, float3 n, float z) {
    for (int i = 0; i < 4; i++) {
        int by = (i & 1) != 0 ? 2 : -2;
        int2 q = clamp(px + (i > 1 ? int2(0, by) : int2(by, 0)), int2(0), most);
        if (abs(T2[depth].Load(int3(q, 0)).x - z) > z * .1) return false;
        if (dot(oct_dec(T2[normal].Load(int3(q, 0)).zw * 2 - 1), n) < .9) return false;
    }
    return true;
}
float hurry(float frames, float share) {
    float n = lerp(LONG, clamp(frames, 0, LONG), share);
    return n >= 5 ? (LONG - n) / (LONG - 5) * .66 : lerp(1, .75, n / 5);
}
