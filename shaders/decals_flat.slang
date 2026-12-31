#pragma once
#include "decals.slang"

struct Flat {
    float3 base, glow;
    float rough, metal;
    float cover;
};
void press(inout Flat s, Dab o, Decal d) {
    s.base = lerp(s.base, o.s.base, o.a * d.color) * lerp(1, .5, o.a * d.wet);
    s.rough = lerp(lerp(s.rough, o.s.rough, o.a * d.rough), .1, o.a * d.wet);
    s.metal = lerp(s.metal, o.s.metal, o.a * d.metal);
    s.glow = s.glow * (1 - o.a * d.color) + o.glow * o.a;
    s.cover = lerp(s.cover, 1, o.a * d.color);
}
#ifdef OWN_DECALS
void under_ray(Scene f, Instance* i, bool local, Decal d, float3 across, float3 p, float3 n, float px) {
    if (d.own == 0) return;
    float3 x = normalize(d.m0.xyz), y = normalize(d.m1.xyz), t, b;
    if (local) {
        x = normalize(float3(dot(i.m0.xyz, x), dot(i.m1.xyz, x), dot(i.m2.xyz, x)));
        y = normalize(float3(dot(i.m0.xyz, y), dot(i.m1.xyz, y), dot(i.m2.xyz, y)));
    }
    basis(n, t, b);
    float3 eye = f.cam - p;
    float dist = max(length(eye), 1e-4);
    Under u = { p, n, eye / dist, x, y, across, metres_of(d, across, local, i.scale), t * px, b * px, dist, true };
    UNDER = u;
}
#endif
void decals_flat(Scene f, Instance* i, float3 p, float3 n, float3 lp, float3 ln, float px, inout Flat s) {
    Dab o;
    float3 t, b;
    uint own = i.flags >> 16 & 31;
    if (own > 0) {
        bool wide = (i.flags & I_STRETCHED) != 0;
        float k = wide ? px : px / max(i.scale, 1e-4);
        if (wide) {
            lp = p;
            ln = xform_n(i.m0, i.m1, i.m2, ln);
        }
        basis(ln, t, b);
        for (uint j = 0; j < own; j++) {
            Decal d = i.decals[j];
#ifdef OWN_DECALS
            float3 across = across_of(d);
#endif
            if (wide) d = in_world(d, i.m0, i.m1, i.m2);
#ifdef OWN_DECALS
            under_ray(f, i, !wide, d, across, p, n, px);
#endif
            if (dab(f, d, lp, ln, dot(ln, normalize(d.m2.xyz)), t * k, b * k, o)) press(s, o, d);
        }
    }
    if (f.decals_n == 0 || given(i.skinned)) return;
    uint id[STACK], c = decals_at(f, p, id);
    if (c == 0) return;
    basis(n, t, b);
    for (uint j = 0; j < c; j++) {
#ifdef OWN_DECALS
        under_ray(f, i, false, f.decals[id[j]], across_of(f.decals[id[j]]), p, n, px);
#endif
        Decal d = f.decals[id[j]];
        if (dab(f, d, p, n, dot(n, normalize(d.m2.xyz)), t * px, b * px, o)) press(s, o, d);
    }
}
