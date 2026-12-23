// Himmelskarte: der ganze Himmel als kleines Bild, damit Strahlen ihn billig nachschlagen können.
#pragma once
#include "air.slang"
#include "composite_types.slang"
#include "math.slang"
#include "sky.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void sky(uint3 id: SV_DispatchThreadID) {
    float2 uv = (float2(id.xy) + .5) / float2(pc.sky_size);
    float a = (uv.x - .5) * 2 * PI, t = uv.y * PI;
    float3 d = float3(sin(t) * cos(a), cos(t), sin(t) * sin(a));
    Air* air = pc.f->air;
    float3 c = (air->on & AIR_SKY) != 0 ? sky_air(pc.f, d) * pc.f->sky_intensity : sky_full(pc.f, d, false);
    if ((air->on & AIR_CLOUDS) != 0) {
        float4 w = T2[air->pano].SampleLevel(S_REPEAT, uv, 0);
        c = c * w.a + w.rgb;
    }
    RW[pc.sky_out][id.xy] = float4(c, 1);
}
