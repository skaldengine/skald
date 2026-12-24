// Straßen, Höfe, Erz und Farbkarten einer Simulation auf dem Boden einer Landschaft. Gegenstück für Netze mit
// special = "terrain": ground_plan() und ground_second() in material_ground.slang
#pragma once
#include "ground_plan.slang"
#include "land_ground.slang"

void land_plan(inout Work w, VOut v) {
    if (w.f->plan == nullptr) return;
    VOut u = v;
    u.color = float4(1, 0, 0, 0);
    ground_plan(w, u);
    float under = w.s.height * .7 + .3;
    if (u.color.g > .01 && peeks(under, u.color.g, 4)) {
        Surf q = land_side(w.m.b, w, v.place, false);
        float k = height_blend(under, q.height, u.color.g, 4);
        w.s = mix_surf(w.s, q, k);
        w.sss *= 1 - k;
        w.sparkle *= 1 - k;
    }
    ground_colors(w, v);
}
