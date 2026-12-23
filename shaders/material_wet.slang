// Nässe: der Saum über dem Wasserspiegel und alles rund um einen Wasserfall.
#pragma once
#include "ground_maps.slang"
#include "material_pixel.slang"
#include "noise.slang"

/// Nasser Saum über dem Wasserspiegel, darunter grünlicher Belag
void wet_shore(inout Work w, VOut v) {
    float over = v.world.y - water_at(w.f, v.world.xz) - (vnoise(v.place * 2.7) - .3) * w.f->water_area.w;
    float wet = smoothstep(w.f->water_area.w, 0, over) * (w.sss > .3 ? .4 : 1);
    if (wet > .01) {
        w.s.base *= lerp(1, .42, wet);
        w.s.rough = lerp(w.s.rough, .20 + .3 * w.s.rough * w.s.rough, wet);
        w.sparkle *= 1 - wet;
        float alge = smoothstep(.05, -.35, over) * smoothstep(.35, .65, fbm3(v.place * 1.3, 3));
        w.s.base = lerp(w.s.base, w.s.base * float3(.75, .95, .45) + float3(.004, .007, .001), alge * .8);
    }
}
/// Rund um einen Wasserfall ist alles nass: im Vorhang selbst und wo die Gischt niedergeht
void wet_falls(inout Work w, VOut v) {
    for (uint k = 0; k < w.f->falls_n; k++) {
        Fall a = w.f->falls[k];
        float3 r = v.world - a.base;
        if (dot(r.xz, r.xz) > 400) continue;
        float u = abs(dot(r.xz, float2(-a.dir.y, a.dir.x))) - a.width * .5;
        float tief = abs(dot(r.xz, a.dir) + .4);
        float h = v.world.y - a.top.y;
        float z = (vnoise(v.place * float3(1.3, .25, 1.3)) - .5) * 2.4 + (vnoise(v.place * 4.1) - .5) * .8;
        float nass = max(smoothstep(1.7, .2, max(u, tief - 1.8) + z) * smoothstep(.6, -.2, h),
                         smoothstep(6.5, 2, length(r) + z) * .85)
            * (w.sss > .3 ? .35 : 1);
        if (nass <= .01) continue;
        w.s.base *= lerp(1, .40, nass);
        w.s.rough = lerp(w.s.rough, .10 + .28 * w.s.rough, nass);
        w.s.n = normalize(lerp(w.s.n, w.n, nass * .25));
        break;
    }
}
/// Wer aus dem Wasser kommt: Stoff saugt sich dunkel und glatt, auf Haut und Metall stehen Tropfen
/// Nässe einer Figur vom Regen, überall gleich
float rained(Instance* i) { return frac(i->wet.x); }
/// Nässe aus dem Wasser, bis zum Saum
float soaked(Instance* i) { return floor(i->wet.x) / 255; }
void wet_body(inout Work w, VOut v) {
    float saum = (vnoise(v.place * 9) - .5) * .10 + (vnoise(v.place * 31) - .5) * .03;
    float wet = soaked(w.i) * smoothstep(.05, -.07, v.world.y - w.i->wet.y + saum);
    if (wet <= .01) return;
    // Zuletzt trocknen Falten und tiefe Stellen
    wet = saturate(wet * 1.5 - (1 - wet) * v.color.r * .5);
    bool dicht = w.sss > .3 || w.s.metal > .5;
    w.s.base *= lerp(1, dicht ? .82 : .46, wet);
    w.s.rough = lerp(w.s.rough, dicht ? .16 + .22 * w.s.rough : .24 + .30 * w.s.rough, wet);
    w.sparkle *= 1 - wet;
    if (w.dist < 9) {
        float perle = smoothstep(.62, .74, vnoise(v.place * 150)) * wet * (dicht ? 1 : .35);
        w.s.rough = lerp(w.s.rough, .05, perle);
    }
    if (!dicht) w.special = 0;
}
