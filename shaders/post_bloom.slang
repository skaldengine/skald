#pragma once
#include "math.slang"
#include "post_types.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void down(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 uv = (float2(id.xy) + .5) / pc.size, t = 1 / pc.src_size;
    Texture2D<float4> s = T2[pc.src];
    float3 c = 0;
    float w = 0;
    if (pc.mode == 2) {
        for (int i = 0; i < 4; i++) {
            float2 at = uv + (float2(i & 1, i >> 1) * 2 - 1) * t;
            float3 q = min(s.SampleLevel(S_LINEAR, at, 0).rgb, 60 / pc.f->exposure);
            float g = 1 / (1 + lum(q) * pc.f->exposure * .25);
            c += q * g;
            w += g;
        }
        RW[pc.dst][id.xy] = float4(c / w, 1);
        return;
    }
    static const float2 o[13] = { float2(0, 0), float2(-1, -1), float2(1, -1), float2(-1, 1), float2(1, 1),
        float2(-2, 0), float2(2, 0), float2(0, -2), float2(0, 2), float2(-2, -2), float2(2, -2), float2(-2, 2),
        float2(2, 2) };
    static const float k[13] = { .125, .125, .125, .125, .125, .0625, .0625, .0625, .0625, .03125, .03125, .03125,
        .03125 };
    for (int i = 0; i < 13; i++) {
        float3 q = s.SampleLevel(S_LINEAR, uv + o[i] * t, 0).rgb;
        float g = k[i];
        if (pc.mode == 1) {
            q = min(q, 60 / pc.f->exposure);
            g /= 1 + lum(q) * pc.f->exposure * .25;
        }
        c += q * g;
        w += g;
    }
    RW[pc.dst][id.xy] = float4(c / w, 1);
}

[shader("compute")] [numthreads(8, 8, 1)]
void up(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 uv = (float2(id.xy) + .5) / pc.size, t = 1 / pc.src_size;
    Texture2D<float4> s = T2[pc.src];
    float3 c = s.SampleLevel(S_LINEAR, uv, 0).rgb * 4;
    for (int i = 0; i < 4; i++) {
        float2 o = float2((i & 1) * 2 - 1, (i >> 1) * 2 - 1);
        c += s.SampleLevel(S_LINEAR, uv + o * t, 0).rgb
            + 2 * s.SampleLevel(S_LINEAR, uv + (i < 2 ? float2(o.x, 0) : float2(0, o.x)) * t, 0).rgb;
    }
    c /= 16;
    float wide = pc.f->squeeze - 1;
    if (wide > 0) {
        float3 s0 = 0;
        for (int k = 1; k < 7; k++) {
            float2 o = float2(k * 1.9 * t.x, 0);
            s0 += (s.SampleLevel(S_LINEAR, uv + o, 0).rgb + s.SampleLevel(S_LINEAR, uv - o, 0).rgb) * (7 - k);
        }
        c = lerp(c, s0 / 42 * float3(.75, .95, 1.35), saturate(wide * .55));
    }
    RW[pc.dst][id.xy] = float4(lerp(T2[pc.aux].Load(int3(id.xy, 0)).rgb, c, pc.amount), 1);
}
