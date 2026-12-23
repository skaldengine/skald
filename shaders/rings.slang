// Regen auf stehendem Wasser: Ringe, die sich ausbreiten, als Neigung der Oberfläche.
#pragma once
#include "math.slang"
#include "noise.slang"

float2 rain_rings(float2 p, float t, float amount, float dist) {
    float2 s = 0;
    float fade = smoothstep(26, 5, dist);
    if (fade <= 0) return s;
    for (int k = 0; k < 4; k++) {
        float2 q = p * (3.1 + k * .9) + k * 13.7, i = floor(q), f = q - i;
        float r = hash31(float3(i, k * 7.3)), takt = t * (1.15 + .5 * r) + r * 19;
        float leben = frac(takt), jetzt = floor(takt);
        float2 z = float2(hash31(float3(i, jetzt)), hash31(float3(i.yx, jetzt + 5))) * .5 + .25;
        if (hash31(float3(i + 3, jetzt)) > amount) continue;
        float2 o = f - z;
        float l = length(o) + 1e-4, w = (l - leben * .42) * 34;
        s += o / l * sin(clamp(w, -PI, PI)) * sq(1 - leben) * smoothstep(.25, .14, abs(l - leben * .42) + leben * .1);
    }
    return s * fade;
}
