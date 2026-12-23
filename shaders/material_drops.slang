// Regentropfen, die auf Glattem stehen bleiben: Lack, später alles, was Wasser abweist.
#pragma once
#include "material_paint.slang"

/// Tropfen sind Kugeln in einem Gitter im Raum, die Fläche schneidet sie: Das passt auf jede Form ohne UV
void drops(inout Work w, VOut v, float wet) {
    float foot = max(length(w.lx), length(w.ly)) * w.i->scale;
    float near = smoothstep(.0035, .0010, foot);
    if (near <= .01) return;
    for (int k = 0; k < 2; k++) {
        float size = k == 0 ? .019 : .0075;
        float3 q = v.local * w.i->scale / size, c = floor(q);
        float3 r = random3(int3(c) + k * 71);
        // Je nasser, desto mehr und desto größere
        float rad = lerp(.16, .46, r.x * r.x) * smoothstep(1, .55, frac(r.y * 7.3) + (1 - wet) * .9);
        float3 d = q - c - .5 - (r - .5) * (.98 - 2 * rad);
        float h = dot(d, d) / max(rad * rad, 1e-4);
        if (h >= 1 || rad < .05) continue;
        float3 o = float3(dot(w.i->m0.xyz, d), dot(w.i->m1.xyz, d), dot(w.i->m2.xyz, d)) / (rad * w.i->scale);
        o -= w.n * dot(o, w.n);
        w.s.n = normalize(w.s.n + o * near * smoothstep(1, .8, h) * .75);
        return;
    }
}
