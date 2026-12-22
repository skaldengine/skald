// Feuer: aufgezeichnete Strömung als Volumen, durch das der Blick wandert.
#pragma once
#include "common.slang"
#include "noise.slang"

/// Hitze und Ruß an einer Stelle des Volumens, zwischen zwei Bildern gemischt
float2 flame(Frame* f, float3 q, float fr) {
    if (any(q <= 0) || any(q >= 1)) return 0;
    uint a = uint(fr) % f->fire_count, b = (a + 1) % f->fire_count;
    return lerp(T3[NonUniformResourceIndex(f->fire_first + a)].SampleLevel(S_LINEAR, q, 0).xy,
        T3[NonUniformResourceIndex(f->fire_first + b)].SampleLevel(S_LINEAR, q, 0).xy, frac(fr));
}
/// Rußflamme: dunkelrot außen, orange, hellgelber Kern
float3 fire_color(float t, float3 tint) {
    float3 c = lerp(float3(1, .10, .008), float3(1, .30, .035), smoothstep(.05, .40, t));
    c = lerp(c, float3(1, .55, .16), smoothstep(.40, .95, t));
    if (any(tint != 1)) c = lerp(tint * c.r, float3(1), smoothstep(.55, 1.1, t) * .6);
    return c * (t * t * 26 + t * 5);
}
/// Ein Feuer über die Farbe c legen. o, d: Strahl, tmax: Entfernung der Fläche dahinter, j: Zufall
void fire(Frame* f, uint k, float3 o, float3 d, float tmax, float j, inout float3 c) {
    Fire v = f->fires[k];
    // Maße des Volumens aus art/fire_export.py
    float3 e = float3(.278, .556, .278) * v.scale;
    float3 lo = v.pos + float3(-.2566, -.015, -.2794) * v.scale;
    float3 hi = lo + e * 2;
    float3 a = (lo - o) / d, b = (hi - o) / d;
    float t0 = max(max(min(a.x, b.x), min(a.y, b.y)), max(min(a.z, b.z), 0));
    float t1 = min(min(max(a.x, b.x), max(a.y, b.y)), min(max(a.z, b.z), tmax));
    if (t1 <= t0) return;
    // Weit weg reichen wenige Schritte
    int n = int(lerp(44, 12, saturate((t0 / v.scale - 6) / 30)));
    float st = (e.y * 2.6) / n;
    float3 em = 0;
    float tr = 1, fr = frac(f->time * 24 / max(f->fire_count, 1u) + k * .37) * f->fire_count;
    for (float t = t0 + j * st; t < t1 && tr > .02; t += st) {
        float3 p = o + d * t, q = (p - lo) / (hi - lo);
        float2 s = flame(f, q, fr);
        if (s.x + s.y < .004) continue;
        // Feine Zungen, die das grobe Volumen nicht auflöst
        float nz = vnoise(p * 34 / v.scale - float3(0, f->time * 9, 0)) * .6
            + vnoise(p * 71 / v.scale - float3(0, f->time * 15, 0)) * .4;
        float g = saturate(s.x * (1.25 * nz + .42) * v.heat - .035);
        em += tr * fire_color(g, v.tint) * st / v.scale * 7.0;
        tr *= exp(-(s.y * .9 + g * .8) * st / v.scale * 3);
    }
    c = c * tr + em * select(any(v.tint != 1), float3(1), float3(1, .95, .85)) / max(f->exposure, .01) * .62;
}
