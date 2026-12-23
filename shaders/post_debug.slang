// Kontrollansichten 9 und 10: Stimmen die Bewegungen, von denen Hochskalieren und Zwischenbilder leben?
#pragma once
#include "post_final.slang"

/// Woher ein Bildpunkt kam, als Farbe: Richtung = Farbton, 16 Bildpunkte der Ausgabe je Bild = volle Kraft
float3 way(float2 m) {
    float a = atan2(m.y, m.x) / (2 * PI);
    float3 hue = saturate(abs(frac(a + float3(0, 2. / 3, 1. / 3)) * 6 - 3) - 1);
    return hue * sqrt(saturate(length(m) / 16));
}
/// Von dunkel bis grell in 0 bis 1
float3 squashed(float3 c) { return sqrt(c / (1 + c)); }
/// pc.depth: Bewegung, pc.aux: das hochskalierte Bild davor
[shader("compute")] [numthreads(8, 8, 1)]
void movement(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    Frame* f = pc.f;
    float2 uv = (float2(id.xy) + .5) / pc.size;
    float2 m = T2[pc.depth].SampleLevel(S_POINT, uv, 0).xy;
    float ex = f->exposure * pc.expo[0];
    float3 now = squashed(T2[pc.src].Load(int3(id.xy, 0)).rgb * ex), c;
    if (f->debug == 9) {
        c = lum(now) * .25 + way(m * pc.size) * .8;
    } else {
        // Zieht man das alte Bild entlang der Bewegung herüber, dürfte kein Unterschied bleiben.
        // Blau: war nicht im Bild
        float2 from = uv + m;
        float3 was = squashed(T2[pc.aux].SampleLevel(S_LINEAR, from, 0).rgb * ex);
        bool gone = any(from < 0) || any(from > 1);
        c = gone ? float3(0, 0, .25) : lum(now) * .15 + abs(now - was) * 4 * float3(1, .6, .2);
    }
    RW[pc.dst][id.xy] = float4(saturate(c), 1);
}
