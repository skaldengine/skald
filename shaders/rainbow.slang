#pragma once
#include "common.slang"
#include "math.slang"

float3 bow_color(float w) {
    float3 r0 = float3(42.3, 41.5, 40.5), r1 = float3(50.5, 51.6, 53.4);
    float3 a = (w - r0) / float3(.62, .58, .62), b = (w - r1) / float3(1.1, 1.05, 1.15);
    float3 x = saturate((r0 - w) / 3.2);
    float3 inner = (.5 + .5 * cos((r0 - w) * 5.2)) * exp(-(r0 - w) * 1.1) * step(w, r0) * .22;
    float3 c = exp(-a * a) + inner + exp(-b * b) * .32;
    c += .085 * smoothstep(42, 38, w) + .03 * smoothstep(53, 57, w);
    return c - .035 * smoothstep(42.4, 43.4, w) * smoothstep(50.4, 49.4, w);
}
float3 rainbow(Scene f, float3 d, float t) {
    if (air(f).bow <= 0) return 0;
    float w = degrees(acos(clamp(-dot(d, f.sun_dir), -1, 1)));
    if (w > 60 || d.y < -.35) return 0;
    float gone = 1 - exp(-min(t, 6000) / 1400);
    return bow_color(w) * f.sun_color * air(f).bow * gone * .034 * smoothstep(.75, .1, d.y);
}
