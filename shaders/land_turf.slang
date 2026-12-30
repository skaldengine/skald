#pragma once
#include "land_types.slang"
#include "material_pixel.slang"

static const float TURF_FLAT = .5;
static const float TURF_EVEN = .7;

float turf_cover(float lies, float stands, float down) {
    return 1 - exp(-length(float2(lies, stands * sqrt(1 - down * down) / down)));
}
float far_turf(inout Surf s, Work w, View<LandLook> l, uint k, float light) {
    float4 t = l.turf[k];
    float far = l.ground[k].w;
    if (far <= 0 || w.dist <= far * .29) return 0;
    float x = w.dist / far, end = l.turf_end;
    float stands = saturate(1.35 - 1.2 * x) * saturate((1.18 * end - x) / (.48 * end));
    float down = clamp(dot(w.n, w.view), .05, 1);
    float k1 = turf_cover(l.lies[k], t.w, down) * (1 - stands) * smoothstep(.70, .79, w.n.y);
    s.base = lerp(s.base, t.rgb * lerp(.95, .72, down) * lerp(clamp(light, .4, 1.8), 1, TURF_FLAT), k1);
    s.rough = lerp(s.rough, .85, k1 * TURF_EVEN);
    s.metal *= 1 - k1;
    s.ao = lerp(s.ao, .88, k1 * TURF_EVEN);
    s.n = normalize(lerp(s.n, normalize(w.n + float3(0, .3, 0)), k1 * TURF_FLAT));
    return k1;
}
