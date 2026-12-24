// Den Sehstrahl eines Bildpunkts gegen das Bild eines Baums: einmal für die Tiefe, dann dort, wo er wirklich trifft. So
// verschieben sich nahe Zweige gegen ferne, und die Tiefe stimmt für Schatten und für alles, was zwischen Bäumen steht.
#pragma once
#include "geometry_corner.slang"
#include "portrait_types.slang"

/// Was ein Bildpunkt dort sieht
struct Shot {
    float3 world, shift; // Ort, und sein Weg seit dem letzten Bild
    float2 uv; // Stelle im Bogen
    float mip;
    float cover; // Deckung, 0 = daneben
};
/// Höhe eines Baums, wie `place` in geometry_corner.slang sie nimmt
float portrait_tall(Frame* f, Instance* i) { return f->meshes[i->mesh].sphere.w * 2 * i->scale; }
/// Bewegt ihn der Wind um mehr als einen halben Bildpunkt? Dieselbe Grenze wie dort: Netz und Bild wiegen sich gleich
bool portrait_sways(Frame* f, Instance* i, float dist) {
    float tall = portrait_tall(f, i);
    return tall > 2.5 && f->wind * f->lod_px / max(dist, f->near) * tall * .012 > .5;
}
/// Von der Welt in das Modell, für Richtungen. Breite und Höhe dürfen verschieden sein
float3 to_model(Instance* i, float3 v) {
    float3 x = float3(i->m0.x, i->m1.x, i->m2.x), y = float3(i->m0.y, i->m1.y, i->m2.y);
    float3 z = float3(i->m0.z, i->m1.z, i->m2.z);
    return float3(dot(x, v) / dot(x, x), dot(y, v) / dot(y, y), dot(z, v) / dot(z, z));
}
/// Welches Bild dieser Bildpunkt nimmt
uint portrait_of(Frame* f, Instance* i, Portrait* p, float dice) {
    return portrait_pick(to_model(i, f->cam - xform(i->m0, i->m1, i->m2, p->ball.xyz)), dice);
}
Shot portrait_shot(Frame* f, Instance* i, Portrait* p, uint pic, float2 pixel) {
    Shot s = {};
    float4 h0 = mul(f->inv_vp, float4(pixel * f->res_inv * 2 - 1, 1e-3, 1));
    float3 dir = normalize(h0.xyz / h0.w - f->cam);
    float3 foot = float3(i->m0.w, i->m1.w, i->m2.w), mid = xform(i->m0, i->m1, i->m2, p->ball.xyz);
    float dist = length(mid - f->cam), wide = p->ball.w * PORTRAIT_WIDE;
    s.mip = clamp(log2(dist * pixel_size(f) * float(PORTRAIT_EDGE) / (2 * wide * i->scale)) - .3, 0,
        float(PORTRAIT_MIPS - 1));
    float3 z = portrait_dir(pic), x, y;
    basis(z, x, y);
    // Alles in halben Bildbreiten, gemessen an den Achsen des Bildes
    float3 o = to_model(i, f->cam - mid) / wide, d = to_model(i, dir) / wide;
    float3 a = float3(dot(o, x), dot(o, y), dot(o, z)), b = float3(dot(d, x), dot(d, y), dot(d, z));
    b.z = min(b.z, -.15 * length(b));
    // Die Krone wölbt sich nach vorn: Dort fängt die Suche an
    float deep = .3, t = (deep - a.z) / b.z;
    if (portrait_sways(f, i, dist)) {
        float3 w = f->cam + dir * t;
        float tall = portrait_tall(f, i);
        float3 now = sway(f, w, foot, tall, i->variation, f->time);
        s.shift = sway(f, w, foot, tall, i->variation, f->time - f->dt) - now;
        float3 by = to_model(i, now) / wide;
        a -= float3(dot(by, x), dot(by, y), dot(by, z));
        t = (deep - a.z) / b.z;
    }
    float2 uv = portrait_uv(pic, a.xy + b.xy * t, s.mip);
    float there = T2[NonUniformResourceIndex(p->color)].SampleLevel(S_LINEAR, uv, s.mip).a;
    if (there > .03) {
        deep = T2[NonUniformResourceIndex(p->shape)].SampleLevel(S_LINEAR, uv, s.mip).a / there * 2 - 1;
        t = (clamp(deep, -1, 1) - a.z) / b.z;
    }
    float2 q = a.xy + b.xy * t;
    s.uv = portrait_uv(pic, q, s.mip);
    s.world = f->cam + dir * t;
    if (all(abs(q) < 1)) s.cover = T2[NonUniformResourceIndex(p->color)].SampleLevel(S_LINEAR, s.uv, s.mip).a;
    return s;
}
