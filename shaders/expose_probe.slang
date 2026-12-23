// Wie hebt sich eine Figur vom Hintergrund ab? Mittlere Helligkeit auf ihr und rund um sie herum.
#pragma once
#include "develop_types.slang"
#include "math.slang"

/// src: Bild in einem Viertel der Auflösung, noch ohne Belichtung. Ergebnis in probe->res:
/// Blendenstufen, um die die Figur heller ist, wie viele Stellen auf ihr und daneben zählten, Nummer der Figur
[shader("compute")] [numthreads(1, 1, 1)]
void probe() {
    Probe* q = pc.probe;
    q->res[0] = float4(0, 0, 0, q->id);
    float4 a = mul(pc.f->vp_clean, float4(q->foot, 1)), b = mul(pc.f->vp_clean, float4(q->head, 1));
    if (min(a.w, b.w) < .1) return;
    // In Anteilen der Bildhöhe, damit die Breite stimmt
    float2 wide = float2(pc.src_size.x / pc.src_size.y, 1);
    float2 p = (a.xy / a.w * float2(.5, -.5) + .5) * wide, e = (b.xy / b.w * float2(.5, -.5) + .5) * wide - p;
    float2 side = normalize(float2(-e.y, e.x) + 1e-6);
    float r = length(e) * q->radius / max(distance(q->foot, q->head), .01), far = (a.w + b.w) * .5;
    float2 on = 0, off = 0; // Summe der Blendenstufen, Zahl
    for (int i = 0; i < 24; i++)
        for (int k = -12; k <= 12; k++) {
            float s = k / 12.0 * 5;
            float2 uv = (p + e * ((i + .5) / 24 * 1.2) + side * s * r) / wide;
            if (any(uv < 0) || any(uv > 1)) continue;
            float d = pc.f->near / max(T2[pc.depth].SampleLevel(S_POINT, uv, 0).x, 1e-6);
            float l = log2(lum(T2[pc.src].SampleLevel(S_LINEAR, uv, 0).rgb) + 1e-4);
            // Auf der Figur nur, was auch so weit weg ist wie sie. Daneben nur, was hinter ihr liegt
            if (abs(s) < 1 && i < 20 && abs(d - far) < .7) on += float2(l, 1);
            else if (abs(s) > 1.8 && d > far + .8) off += float2(l, 1);
        }
    if (min(on.y, off.y) < 6) return;
    q->res[0] = float4(on.x / on.y - off.x / off.y, on.y, off.y, q->id);
}
