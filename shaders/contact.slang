// Feine Schatten dicht an der Fläche: Das Tiefenbild kennt Halme, Riemen und Kanten, die im Raytracing-Netz fehlen.
#pragma once
#include "common.slang"
#include "view.slang"

/// Streift der Weg von p in Richtung d kurz etwas Sichtbares? most: nicht weiter als bis dort, j: Zufall
bool touched(Frame* f, uint depth, float3 p, float3 n, float3 d, float most, float j) {
    float dist = length(f->cam - p), len = min(.05 + dist * .02, most);
    if (dist > 60) return false;
    static const uint STEPS = 6;
    float3 a = p + n * dist * .0012;
    float4 q0 = mul(f->vp, float4(a, 1)), q1 = mul(f->vp, float4(a + d * len, 1));
    if (q1.w < f->near * 2) return false;
    for (uint k = 0; k < STEPS; k++) {
        float t = (k + .3 + j * .7) / STEPS;
        float4 q = lerp(q0, q1, t);
        float2 uv = q.xy / q.w * .5 + .5;
        if (any(uv <= 0) || any(uv >= 1)) return false;
        float z = T2[depth].SampleLevel(S_POINT, uv, 0).x;
        if (z <= 0) continue;
        // Davor, aber nicht so weit davor, dass der Weg dahinter vorbeiführen könnte
        float over = q.w - f->near / z;
        if (over > dist * .0025 + .002 && over < len * .35 + .01) return true;
    }
    return false;
}
