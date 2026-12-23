// Dreck, den ein Ding im Lauf des Spiels abbekommt: `dirt` und `dirt_color` am Ding. Er spritzt von unten hoch, sitzt in
// den Winkeln und liegt als Staub auf allem, was nach oben zeigt.
#pragma once
#include "material_pixel.slang"
#include "math.slang"
#include "noise.slang"

void dirty(inout Work w, VOut v) {
    float4 d = unpack_u8(w.i->dirt);
    float a = d.a;
    // Augen und Zähne bleiben rein
    if (a <= 0 || (w.m.flags & (M_EYE | M_TEETH)) != 0) return;
    float s = w.i->scale;
    float3 q = v.local * s;
    float high = v.world.y - (w.i->skinned != nullptr ? w.i->origin.y : w.i->m1.w);
    // Große Wolken, darin Spritzer, darin Krümel
    float cloud = vnoise(q * float3(1.9, 1.4, 1.9) + 5), blob = vnoise(q * 14 + 3), grit = vnoise(q * 95);
    float splash = saturate(1.25 - high / (.18 + 1.25 * a)) * (.55 + .45 * smoothstep(.25, -.35, w.n.y));
    float dust = smoothstep(.35, .95, w.n.y) * .42 + .16;
    float corner = saturate(1 - v.color.r * w.s.ao) * .5;
    float full = (max(splash, dust) + corner) * a * 1.9 + (cloud - .5) * .8 + (blob - .5) * .55 - .30;
    float k = saturate(full * 1.6 + (grit - .5) * .5 * smoothstep(12, 4, w.dist)) * saturate(a * 6);
    if (k <= .004) return;
    float3 c = d.rgb * d.rgb * (.72 + .55 * grit);
    // Dünn ist er ein Schleier, dick eine Kruste
    float veil = k * lerp(.62, .97, smoothstep(.45, .95, k));
    w.s.base = lerp(w.s.base, c, veil);
    w.s.rough = lerp(w.s.rough, .88, saturate(k * 1.5));
    if ((w.m.flags & M_BODY) != 0) return; // dort heißt Metall etwas anderes
    w.s.metal *= 1 - veil;
    if (k > .5) w.special = 0;
}
