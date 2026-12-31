#pragma once
#include "land_types.slang"
#include "material_pixel.slang"
#include "noise.slang"

static const float TUFTS = .9;

struct Turf {
    float share, cover, down;
};
float turf_paints(View<LandLook> l, uint k) { return float(l.paints[k >> 2] >> ((k & 3) * 8) & 255) / 255; }
Turf turf_at(Work w, View<LandLook> l, uint k) {
    Turf t = {};
    float far = l.ground[k].w;
#ifdef FAR_MIRROR
    if (far <= 0) return t;
    float stands = 0;
#else
    if (far <= 0 || w.dist <= far * .29) return t;
    float x = w.dist / far, end = l.turf_end;
    float stands = saturate(1.35 - 1.2 * x) * saturate((1.18 * end - x) / (.48 * end));
#endif
    t.down = clamp(dot(w.n, w.view), .05, 1);
    t.cover = 1 - exp(-length(float2(l.leaf[k].x, l.turf[k].w * sqrt(1 - t.down * t.down) / t.down)));
    t.share = t.cover * (1 - stands) * smoothstep(.70, .79, w.n.y) * turf_paints(l, k);
    return t;
}
void turf_onto(inout Surf s, Work w, Turf t, float3 color, float ao, float light, float tuft) {
    float even = lerp(.5, 1, t.cover);
    float shows = lerp(clamp(light, .4, 1.8), 1, t.cover) * tuft;
    s.base = lerp(s.base, color * lerp(.95, .72, t.down) * shows, t.share);
    s.rough = lerp(s.rough, .85, t.share * even);
    s.metal *= 1 - t.share;
    s.ao = lerp(s.ao, ao, t.share * even);
    s.n = normalize(lerp(s.n, normalize(w.n + float3(0, .3, 0)), t.share * even * .75));
}
float far_turf(inout Surf s, Work w, float3 p, View<LandLook> l, uint k, float light) {
    Turf t = turf_at(w, l, k);
    if (t.share <= 0) return 0;
    float4 leaf = l.leaf[k];
    float uneven = vnoise_seen(float3(p.xz * TUFTS, 4), foot_of(w.wx, w.wy) * TUFTS) - .5;
    turf_onto(s, w, t, l.turf[k].rgb, leaf.z, light, 1 + uneven * .8 * leaf.w);
    return t.share;
}
