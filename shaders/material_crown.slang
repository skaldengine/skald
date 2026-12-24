// Ein Baum von weitem: Einzelne Blätter gibt es dort nicht mehr, und ihre Normalen mitteln sich zu flachem Grün. Sonne
// und Schatten kommen dann von der Form der ganzen Krone. Gras und Kraut dagegen steht dann im Licht wie der Boden
// darunter, in den es weiter hinten übergeht, siehe land_turf.slang.
#pragma once
#include "math.slang"
#include "material_pixel.slang"

void crown(inout Work w, VOut v) {
    Mesh* m = w.f->meshes + w.i->mesh;
    float4 s = m->sphere;
    float r = s.w * w.i->scale, k = smoothstep(35, 150, w.dist) * smoothstep(1.2, 2.5, r);
    if (r < 1.2) {
        float low = smoothstep(35, 60, w.dist) * smoothstep(1.2, .7, r) * .7;
        float3 up = float3(w.i->m0.y, w.i->m1.y, w.i->m2.y);
        w.s.n = normalize(lerp(w.s.n, normalize(normalize(up) + float3(0, .3, 0)), low));
    }
    if (k <= 0) return;
    float3 o = v.world - xform(w.i->m0, w.i->m1, w.i->m2, s.xyz);
    // Unten hängt die Krone über, oben liegt sie dem Himmel offen
    float high = saturate(o.y / r * .55 + .5), away = length(o.xz);
    float3 out_ = float3(o.xz / max(away, r * .22), lerp(-.25, .95, high)).xzy;
    w.s.n = normalize(lerp(w.s.n, normalize(out_), .62 * k));
    w.s.ao *= lerp(1, lerp(.55, 1, high) * lerp(.72, 1, saturate(away / (r * .3))), k);
}
