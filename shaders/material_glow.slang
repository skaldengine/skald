// Was von selbst leuchtet: Runen, Glut und Edelsteine.
#pragma once
#include "material_pixel.slang"
#include "math.slang"
#include "noise.slang"

/// Gravur: Maske steckt im zweiten Satz, Glühen läuft die Klinge entlang
void runes(inout Work w, VOut v) {
    float4 e = T2[NonUniformResourceIndex(w.m.b.base)].SampleGrad(S_ANISO, v.uv, w.ux, w.uy);
    w.s.base = lerp(w.s.base, float3(.95, .66, .28), e.r);
    w.s.metal = lerp(w.s.metal, 1, e.r);
    w.s.rough = lerp(w.s.rough, .22, e.r);
    w.s.base = lerp(w.s.base, float3(.02), e.b * .8);
    w.s.rough = lerp(w.s.rough, .6, e.b * .7);
    float run = saturate(w.i->glow * 1.6 - v.uv.x * .6);
    float pul = .75 + .25 * sin(w.f->time * 2.4 - v.uv.x * 14);
    w.emissive += float3(.10, .62, 1.7) * e.g * run * pul * 16;
}
/// Glut: Flecken, die langsam wandern
void ember(inout Work w, VOut v) {
    float e = pow(saturate(fbm3(v.local * 60 + float3(0, w.f->time * .25, 0), 4) * 1.9 - .55), 2) * v.color.b;
    w.emissive += float3(8, 1.55, .12) * e * w.i->glow * 2.4;
}
/// Edelstein: gebrochene Farbtiefe und innere Flächen
void gem(inout Work w, VOut v) {
    float3 r = refract(-w.view, w.s.n, 1 / 1.7);
    float3 q = v.local * 420 + r * 3.1;
    float c = vnoise(q) * .6 + vnoise(q * 2.3) * .4;
    w.s.base = lerp(float3(.004, .10, .13), float3(.02, .42, .40), c);
    w.s.rough = .03;
    w.s.metal = 0;
    w.emissive += float3(.02, .55, .62) * pow(c, 3) * (1.2 + 5 * w.i->glow);
}
