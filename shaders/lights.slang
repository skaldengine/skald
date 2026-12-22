// Lokale Lichter: eines je Bildpunkt auswählen, statt alle zu rechnen.
#pragma once
#include "common.slang"
#include "math.slang"
#include "noise.slang"

/// Ein Licht nach Stärke auswählen, dessen Beitrag hochrechnen
bool pick_light(
    Frame* f, float3 p, float3 n, inout uint s, out Light l, out float3 dir, out float dist, out float3 e, float2 u) {
    float sum = 0, best = 0;
    uint id = 0;
    float3 be = 0;
    for (uint k = 0; k < f->light_count; k++) {
        Light c = f->lights[k];
        float3 d = c.pos - p;
        float d2 = dot(d, d);
        if (d2 > c.range * c.range) continue;
        float di = sqrt(d2);
        d /= di;
        float w = saturate((dot(n, d) + c.radius / max(di, c.radius)) * 1.0) / (d2 + c.radius * c.radius)
            * sq(saturate(1 - sq(d2 / (c.range * c.range))));
        if (c.cone > 0) w *= smoothstep(c.cone, lerp(c.cone, 1, .35), dot(-d, c.dir));
        float3 ce = c.color * w;
        float g = lum(ce);
        if (g <= 0) continue;
        sum += g;
        if (rnd(s) * sum < g) {
            id = k;
            best = g;
            be = ce;
        }
    }
    l = {};
    dir = 0;
    dist = 0;
    e = 0;
    if (sum <= 0) return false;
    l = f->lights[id];
    // Punkt auf der Lichtkugel: ergibt weiche Halbschatten
    float z = 1 - 2 * u.x, r = sqrt(max(0, 1 - z * z));
    float3 q = l.pos + l.radius * float3(r * cos(2 * PI * u.y), z, r * sin(2 * PI * u.y));
    dir = q - p;
    dist = length(dir);
    dir /= dist;
    e = be * (sum / best);
    return true;
}
