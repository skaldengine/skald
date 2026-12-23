// Regentropfen auf der Linse: sie brechen das Bild, laufen hinunter und ziehen eine Spur.
#pragma once
#include "noise.slang"

/// Stehende Tropfen in einem Netz, jeder erscheint und trocknet zu seiner Zeit. Ergebnis: Neigung
float2 beads(float2 u, float t, float n, float amount, uint k) {
    float2 q = u * n, i = floor(q), f = q - i - .5;
    float r = hash31(float3(i, k)), r2 = hash31(float3(i.yx, k + 3.7));
    if (r > amount) return 0;
    float leben = frac(t * (.05 + .06 * r2) + r * 31), g = lerp(.10, .30, r2) * smoothstep(0, .08, leben);
    g *= smoothstep(1, .7, leben);
    float2 o = f - (float2(r2, frac(r * 97)) - .5) * .5;
    o.y *= .82;
    float l = length(o) / max(g, 1e-3);
    return l < 1 ? o / max(g, 1e-3) * (1 - sq(1 - l) * .6) : 0;
}
/// Läufer: Tropfen, die ruckartig hinabgleiten
float2 runners(float2 u, float t, float amount) {
    float2 q = u * float2(9, 2.2);
    float s = floor(q.x), r = hash1(s * 3.1 + 1);
    if (r > amount * .7) return 0;
    q.y -= t * (.22 + .2 * r) + .12 * sin(t * (1 + r) + r * 60) + r * 17;
    float z = floor(q.y);
    float2 f = float2(q.x - s, q.y - z) - .5;
    f.x -= (hash31(float3(s, z, 1)) - .5) * .4 + sin(u.y * 30 + r * 9) * .05;
    float2 o = f * float2(1 / 9., 1 / 2.2) * 9;
    float g = .19, l = length(o) / g;
    float2 n = l < 1 ? o / g : float2(0);
    // Spur aus kleinen Resttropfen
    if (f.y < 0 && abs(o.x) < .10) n += float2(o.x / .10, 0) * .30 * smoothstep(-.5, 0, f.y);
    return n;
}
/// Versatz des Bildes in Anteilen seiner Höhe
float2 lens(Frame* f, float2 uv, float aspect) {
    float a = f->air->lens;
    if (a <= .003) return 0;
    float2 u = uv * float2(aspect, 1);
    float2 n = beads(u, f->time, 13, a * .55, 1) + beads(u + 3.3, f->time, 27, a * .45, 2) * .7;
    if (a > .25) n += runners(u, f->time, a);
    return -n * float2(1 / aspect, 1) * .045;
}
