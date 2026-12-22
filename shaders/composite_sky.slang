// Himmelskarte: der ganze Himmel als kleines Bild, damit Strahlen ihn billig nachschlagen können.
#pragma once
#include "composite_types.slang"
#include "math.slang"
#include "sky.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void sky(uint3 id: SV_DispatchThreadID) {
    float2 uv = (float2(id.xy) + .5) / float2(pc.sky_size);
    float a = (uv.x - .5) * 2 * PI, t = uv.y * PI;
    RW[pc.sky_out][id.xy] = float4(sky_full(pc.f, float3(sin(t) * cos(a), cos(t), sin(t) * sin(a)), false), 1);
}
