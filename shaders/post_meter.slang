// Belichtungsmesser: mittlere Helligkeit des Bildes, langsam nachgeführt.
#pragma once
#include "math.slang"
#include "post_types.slang"

/// Die Bildmitte zählt mehr, langsame Anpassung wie beim Auge
[shader("compute")] [numthreads(1, 1, 1)]
void meter(uint3 id: SV_DispatchThreadID) {
    float s = 0, w = 0;
    for (int y = 0; y < 16; y++)
        for (int x = 0; x < 24; x++) {
            float2 u = (float2(x, y) + .5) / float2(24, 16);
            float k = exp(-dot(u - .5, u - .5) * 3);
            s += k * log2(lum(T2[pc.src].SampleLevel(S_LINEAR, u, 0).rgb) + 1e-4);
            w += k;
        }
    float t = clamp(.16 / exp2(s / w), .55, 2.4);
    t = pow(t, .55);
    if (pc.f->reference != 0) {
        pc.expo[0] = 1;
        return;
    }
    float o = pc.expo[0];
    pc.expo[0] = o <= 0 || pc.f->reset == 1 ? t : lerp(o, t, 1 - exp(-pc.f->dt * 1.6));
}
