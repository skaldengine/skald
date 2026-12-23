// Ein Baum von weitem: Einzelne Blätter gibt es dort nicht mehr, und ihre Normalen mitteln sich zu flachem Grün. Sonne
// und Schatten kommen dann von der Form der ganzen Krone.
#pragma once
#include "math.slang"
#include "material_pixel.slang"

void crown(inout Work w, VOut v) {
    Mesh* m = w.f->meshes + w.i->mesh;
    float4 s = m->sphere;
    float r = s.w * w.i->scale, k = smoothstep(35, 150, w.dist) * smoothstep(1.2, 2.5, r);
    if (k <= 0) return;
    float3 o = v.world - xform(w.i->m0, w.i->m1, w.i->m2, s.xyz);
    // Unten hängt die Krone über, oben liegt sie dem Himmel offen
    float high = saturate(o.y / r * .55 + .5), away = length(o.xz);
    float3 out_ = float3(o.xz / max(away, r * .22), lerp(-.25, .95, high)).xzy;
    w.s.n = normalize(lerp(w.s.n, normalize(out_), .62 * k));
    w.s.ao *= lerp(1, lerp(.55, 1, high) * lerp(.72, 1, saturate(away / (r * .3))), k);
}
