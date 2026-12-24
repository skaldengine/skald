// Nadeln und Halme aus der Ferne sind schmaler als ein Pixel: eine Projektion, ein Bild, Schnee im Mittel.
// Davon gibt es Millionen, deshalb zählt hier jede Texturabfrage.
#pragma once
#include "material_pixel.slang"
#include "noise.slang"

/// Die beiden Achsen, auf die projiziert wird: von oben, von der Seite oder von vorn
float2 plane(float3 a, bool top, bool side) { return top ? a.xz : side ? a.yz : a.xy; }

/// Kein Stein gleicht dem anderen: heller oder dunkler, wärmer oder kühler
float3 varied(Work w) {
    float a = w.i->variation, b = frac(a * 7.31), k = w.m.vary;
    return (1 + (a - .5) * .8 * k) * lerp(float3(1), float3(1.10, 1, .88), (b - .5) * 2 * max(k - .2, 0));
}
/// k: so viel davon liegt unter Schnee
void snow_mean(inout Work w, float k) {
    w.s.base = lerp(w.s.base, T2[w.f->snow_base].SampleLevel(S_REPEAT, float2(.5), 12).rgb, k);
    w.s.rough = lerp(w.s.rough, .8, k);
    w.sss = max(w.sss * (1 - k), .55 * k);
}
/// Schnee im Mittel, ohne seine Struktur
void foliage_snow(inout Work w, VOut v) {
    float cover = w.i->snow * w.m.snow_scale;
    if (cover > 0 && (w.m.flags & M_NO_SNOW) == 0) {
        float flake = vnoise_seen(v.place * 5, foot_of(w.wx, w.wy) * 5) * .875 - .5;
        float up = w.n.y + (w.s.height - .5) * -.25 + flake * .55 + (v.color.r - 1) * .4;
        float k = max(smoothstep(1.02 - cover * .85, 1.22 - cover * .85, up), v.color.g);
        snow_mean(w, lerp(.06, .94, smoothstep(.15, .85, k)));
    }
}
void foliage_far(inout Work w, VOut v) {
    float3 an = abs(normalize(v.rest));
    bool top = an.y > an.x && an.y > an.z, side = !top && an.x > an.z;
    float2 q = plane(v.local, top, side), qx = plane(w.lx, top, side), qy = plane(w.ly, top, side);
    float4 c =
        T2[NonUniformResourceIndex(w.m.a.base)].SampleGrad(S_REPEAT, q * w.m.a.tile, qx * w.m.a.tile, qy * w.m.a.tile);
    w.s.base = c.rgb * w.m.a.tint.rgb * lerp(.82, 1.18, v.color.b) * lerp(float3(1), w.i->tint.rgb, w.i->tint.a)
        * lerp(.92, 1.08, w.i->variation);
    w.s.height = c.a;
    w.s.n = w.n;
    w.s.ao = v.color.r;
    w.s.rough = w.m.a.rough * .85;
    w.s.metal = 0;
    w.s.mask = 0;
    foliage_snow(w, v);
}
