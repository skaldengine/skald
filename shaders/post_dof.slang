// Tiefenschärfe mit Kreisblende, für Zwischensequenzen und Bosskamera.
#pragma once
#include "math.slang"
#include "noise.slang"
#include "post_types.slang"

/// Zerstreuungskreis in Bildpunkten, vorn positiv
float coc(Frame* f, float2 u) {
    float z = T2[pc.depth].SampleLevel(S_POINT, u, 0).x;
    // Wo mehr vom Glas als vom Dahinter zu sehen ist, zählt der Abstand des Glases
    if (f->glass_depth != NONE && T2[f->glass_mask].SampleLevel(S_POINT, u, 0).x > .3)
        z = max(z, f->near / max(abs(T2[f->glass_depth].SampleLevel(S_POINT, u, 0).x), f->near));
    return clamp((1 - f->focus * z / f->near) * f->aperture, -1, 1) * pc.size.y * .018;
}

[shader("compute")] [numthreads(8, 8, 1)]
void dof(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    Frame* f = pc.f;
    float2 uv = (float2(id.xy) + .5) / pc.size;
    float c0 = coc(f, uv);
    float3 c = T2[pc.src].SampleLevel(S_LINEAR, uv, 0).rgb;
    float w = 1, n = pc.mode; // mode: Zahl der Proben
    float R = pc.size.y * .018 * min(f->aperture, 1.0);
    float j = blue2(f, id.xy, 7).x * 6.28;
    for (int i = 1; i < n; i++) {
        float r = sqrt(float(i) / n) * R, a = i * 2.39996 + j;
        float2 u = uv + float2(cos(a) / f->squeeze, sin(a)) * r / pc.size;
        float cc = coc(f, u);
        float k = saturate(abs(cc) - r + 1.5);
        if (cc > c0 + 1) k *= saturate(abs(c0) * .5);
        float3 q = T2[pc.src].SampleLevel(S_LINEAR, u, 0).rgb;
        k *= 1 + lum(q) * f->exposure * .12;
        c += q * k;
        w += k;
    }
    RW[pc.dst][id.xy] = float4(c / w, 1);
}
