// Dreck, den ein Ding im Spiel abbekommt: `dirt` und `dirt_color` am Ding. Er spritzt von unten hoch, sitzt in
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
    float cloud = vnoise(q * float3(1.9, 1.4, 1.9) + 5), grit = vnoise(q * 95);
    float blob = vnoise_seen(q * 14 + 3, foot_of(w.lx, w.ly) * s * 14);
    grit = lerp(.5, grit, smoothstep(12, 4, w.dist));
    float splash = saturate(1.2 - high / (.25 + 1.1 * a)) * (.6 + .4 * smoothstep(.35, -.35, w.n.y));
    float dust = smoothstep(.35, .95, w.n.y) * .40 + .12;
    float corner = saturate(1 - v.color.r * w.s.ao) * .5;
    float where = saturate(max(splash, dust) + corner);
    // Schon wenig Dreck liegt als dünner Schleier überall, erst viel davon bildet Krusten
    float film = saturate(a * 1.3) * (.22 + .55 * where) * (.55 + .5 * cloud + .4 * blob);
    float uneven = cloud * .45 + blob * .33 + grit * .22;
    float crust = smoothstep(-.05, .40, where * (.35 + 1.15 * a) + a * .25 - uneven * 1.15) * saturate(a * 5);
    float k = saturate(max(film * (.8 + .4 * grit), crust));
    if (k <= .004) return;
    float3 c = d.rgb * d.rgb * (.72 + .55 * grit);
    // Dünn ist er ein Schleier, dick eine Kruste
    float veil = k * lerp(.62, .97, smoothstep(.45, .95, k));
    w.s.base = lerp(w.s.base, c, veil);
    w.s.rough = lerp(w.s.rough, .88, max(smoothstep(.22, .75, k), k * .18));
    if ((w.m.flags & M_BODY) != 0) return; // dort heißt Metall etwas anderes
    w.s.metal *= 1 - veil;
    if (k > .5) w.special = 0;
}
