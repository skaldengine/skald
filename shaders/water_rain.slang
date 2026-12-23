// Regen auf dem Wasser: In jedem Feld eines Gitters fällt immer wieder ein Tropfen und schickt einen Ring hinaus.
#pragma once
#include "noise.slang"

/// Neigung durch Tropfen. rain: 0 bis 1
float2 rain_slope(float2 p, float t, float rain, float px) {
    float2 g = 0;
    if (rain <= 0 || px > .05) return g;
    [unroll] for (int k = 0; k < 2; k++) {
        float size = k == 0 ? .34 : .21;
        float2 q = p / size + k * 11.3;
        int2 c = int2(floor(q));
        for (int n = 0; n < 9; n++) {
            int2 i = c + int2(n % 3, n / 3) - 1;
            float h = hash31(float3(float2(i), k * 7 + 1)), z = t * (1.1 + h * .7) + h * 9, life = frac(z);
            float2 o = float2(hash31(float3(float2(i), floor(z) + 3)), hash31(float3(float2(i), floor(z) + 8)));
            if (hash31(float3(float2(i), floor(z) + 5)) > rain) continue;
            float2 d = (q - float2(i) - o) * size;
            float r = length(d), front = life * .30, w = .010 + life * .012;
            float x = (r - front) / w;
            if (abs(x) > 3) continue;
            g += d / max(r, .001) * sin(x * 2.4) * exp(-x * x * .5) * sq(1 - life) * .55;
        }
    }
    return g * smoothstep(.05, .012, px);
}
