// Fahrbahn: Bahnen des Fertigers mit ihren Nähten, Flickstellen, vergossene Risse, ausgeblichene Flecken und der Gummi
// auf der Ideallinie. Alles aus `uv` in Metern (quer, längs), ohne eigene Bilder.
#pragma once
#include "material_object.slang"
#include "math.slang"
#include "noise.slang"

/// Gummi an einer Stelle der Strecke. `along`: so viel davon sieht ein Bildpunkt
float rubber(Frame* f, float2 uv, float along) {
    if (f->rubber.map == 0 || abs(uv.x) > f->rubber.half_width) return 0;
    Texture2D map = T2[NonUniformResourceIndex(f->rubber.map - 1)];
    float y = clamp((uv.x + f->rubber.half_width) / .05, .5, f->rubber.band - .5), sum = 0;
    uint wide, high;
    map.GetDimensions(wide, high);
    for (int k = 0; k < 4; k++) {
        float x = max(uv.y + (k - 1.5) * .25 * along, 0) / .10;
        float row = floor(x / 8192);
        sum += map.SampleLevel(S_LINEAR, float2(x - row * 8192, row * f->rubber.band + y) / float2(wide, high), 0).x;
    }
    return sum * .25;
}
/// Strich der halben Breite `thin` im Abstand `d`: Schmaler als ein Bildpunkt wird er blasser statt zu flimmern
float stroke(float d, float thin, float px) {
    float wide = max(thin, px * .7);
    return smoothstep(wide + px * .5 + thin * .3, wide - px * .3, abs(d)) * min(thin / wide, 1);
}
/// Vor der zweiten Lage: färbt den Asphalt und sagt in `v.color.a`, wie viel Gummi darauf liegt
void road(inout Work w, inout VOut v) {
    const float LANE = 4.1;
    float2 uv = v.uv, px = float2(abs(w.ux.x) + abs(w.uy.x), abs(w.ux.y) + abs(w.uy.y)) + 1e-4;
    float x = uv.x / LANE, lane = floor(x);
    // Jede Bahn ist zu einer anderen Stunde gefahren: eigener Ton, alle paar hundert Meter ein neuer Abschnitt
    float run = uv.y / 170 + hash31(float3(lane, 3, 1)) * 3, part = floor(run);
    float tone = lerp(.86, 1.12, hash31(float3(lane, part, 7)));
    float wide_ = vnoise(float3(uv * float2(.16, .045), 5)), spots = fbm3(float3(uv * float2(.7, .5), 9), 3);
    tone *= lerp(.72, 1.26, smoothstep(.2, .8, wide_)) * lerp(.80, 1.18, smoothstep(.25, .7, spots));
    float tar = 0, fresh = 0;
    // Nähte zwischen den Bahnen, leicht wackelig
    float seam = (x - round(x)) * LANE + (vnoise(float3(uv.y * .7, lane, 2)) - .5) * .03;
    tar = stroke(seam, .009, px.x) * smoothstep(.25, .5, vnoise(float3(uv.y * .11, round(x), 4)));
    tar = max(tar, stroke((run - round(run)) * 170, .014, px.y));
    // Flicken: ein Rechteck in manchen Feldern
    float2 cell = floor(float2(x, uv.y / 23));
    float h = hash31(float3(cell, 11));
    if (h > .86) {
        float2 size = float2(lerp(.5, 1.5, hash31(float3(cell, 12))), lerp(1.2, 6, hash31(float3(cell, 13))));
        float2 mid = float2(0, (hash31(float3(cell, 14)) - .5) * 8);
        float2 q = abs(float2((frac(x) - .5) * LANE, (frac(uv.y / 23) - .5) * 23) - mid) - size;
        float edge = max(q.x, q.y);
        fresh = smoothstep(max(px.x, .01), -max(px.x, .01), edge) * .8;
        tar = max(tar, stroke(edge, .03, max(px.x, px.y * step(q.x, q.y))) * .9);
    }
    // Risse, mit Bitumen vergossen
    float region = smoothstep(.50, .66, vnoise(float3(uv * float2(.12, .05), 21)));
    if (region > 0 && px.y < .5) {
        float2 p = uv + (float2(vnoise(float3(uv * 1.9, 3)), vnoise(float3(uv * 1.9, 8))) - .5) * .5;
        float n = vnoise(float3(p * float2(.55, .30), 31)) - .5;
        tar = max(tar, stroke(n, .006, length(px) * .35) * region * (1 - fresh));
    }
    w.s.base *= lerp(tone, .70, fresh);
    w.s.base = lerp(w.s.base, float3(.018, .018, .019), tar * .85);
    w.s.rough = lerp(w.s.rough, .66, tar * .8);
    w.s.n = normalize(lerp(w.s.n, w.n, tar * .6));
    // Gummi liegt in Streifen, nicht als Verlauf
    float streak = vnoise(float3(uv.x * 5.5, uv.y * .035, 41)) * .6 + vnoise(float3(uv.x * 17, uv.y * .08, 43)) * .4;
    float line_ = saturate(v.color.a * lerp(.5, 3.4, streak) * (1 - .5 * fresh));
    v.color.a = max(line_, rubber(w.f, uv, px.y));
}
