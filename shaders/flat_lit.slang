// Licht auf einer Fläche der 2D-Szene, gerechnet in flat_light.slang und flat_glow.slang.
#pragma once
#include "flat_types.slang"

/// `at`: Punkt des gezeichneten Bildes, `n`: wohin die Fläche zeigt
float3 received(Flat* f, float2 at, float3 n) {
    float2 uv = at / f->size;
    float3 l0 = T2[f->l0].SampleLevel(S_LINEAR, uv, 0).rgb;
    float4 lx = T2[f->lx].SampleLevel(S_LINEAR, uv, 0);
    float3 ly = T2[f->ly].SampleLevel(S_LINEAR, uv, 0).rgb;
    float3 l = max(l0 * n.z + lx.rgb * n.x + ly * n.y, 0);
    if (f->steps > 0) {
        // Stufen nach Helligkeit, die Farbe bleibt
        float v = lum(l), k = f->steps;
        float dither = odd_at(f, at) ? .25 : -.25;
        l *= v > 1e-4 ? max(round(sqrt(v) * k + dither), 0) / k / sqrt(v) : 0;
    }
    // In Ecken kommt weniger von dem Licht an, das überall ist
    float open = f->around ? lerp(.45, 1.1, smoothstep(0, .8, lx.a)) : 1;
    return f->ambient * (1 + .3 * n.y) * open + l;
}
/// Glanzlicht auf einer Fläche. Alle Lampen zusammen gelten als eine, die von dort kommt, woher das meiste Licht kommt
float3 gleam(Flat* f, float2 at, float3 n, float gloss) {
    float2 uv = at / f->size;
    float3 l0 = T2[f->l0].SampleLevel(S_LINEAR, uv, 0).rgb;
    float3 lx = T2[f->lx].SampleLevel(S_LINEAR, uv, 0).rgb;
    float3 ly = T2[f->ly].SampleLevel(S_LINEAR, uv, 0).rgb;
    float3 d = float3(lum(lx), lum(ly), max(lum(l0), 0));
    float power = length(d);
    if (power < 1e-4) return 0;
    float s = pow(saturate(dot(n, normalize(d / power + float3(0, 0, 1)))), exp2(3 + gloss * 4));
    // Flaches bliebe sonst wie mit Milch übergossen: Es glänzt, was sich vom Betrachter wegneigt
    s *= lerp(.15, 1, saturate((1 - n.z) * 4)) * gloss * 1.6;
    if (f->pixel) s = floor(s * 4 + .5) / 4;
    float3 hue = abs(lx) + abs(ly) + max(l0, 0);
    return hue / max(lum(hue), 1e-4) * min(power, 2) * s;
}
