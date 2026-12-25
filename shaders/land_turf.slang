#pragma once
#include "land_types.slang"
#include "material_pixel.slang"

float far_turf(inout Surf s, Work w, View<LandLook> l, uint k) {
    float4 t = l.turf[k];
    float far = l.ground[k].w;
    if (t.w <= 0 || w.dist <= far * .29) return 0;
    float x = w.dist / far, end = l.turf_end;
    float stands = saturate(1.35 - 1.2 * x) * saturate((1.18 * end - x) / (.48 * end));
    float down = max(dot(w.n, w.view), .05);
    float k1 = (1 - exp(-t.w / down)) * (1 - stands) * smoothstep(.70, .79, w.n.y);
    s.base = lerp(s.base, t.rgb * lerp(.95, .72, down), k1);
    s.rough = lerp(s.rough, .85, k1);
    s.metal *= 1 - k1;
    s.ao = lerp(s.ao, .88, k1);
    s.n = normalize(lerp(s.n, normalize(w.n + float3(0, .3, 0)), k1 * .75));
    return k1;
}
