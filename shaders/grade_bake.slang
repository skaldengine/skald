// Farbtabelle backen: Weißabgleich, Schatten/Mitten/Lichter, Tonkurve, Kontrast, Kurven und LUT in einem Schritt.
// Läuft nur, wenn sich etwas daran geändert hat. Das fertige Bild schlägt einmal nach.
#pragma once
#include "develop_types.slang"
#include "grade_table.slang"
#include "math.slang"

/// Tonkurve AgX (Troy Sobotka), Näherung von Benjamin Wrensch, mit kräftigerem Look
float3 agx(float3 c) {
    c = float3(dot(c, float3(.842479062253094, .0784335999999992, .0792237451477643)),
        dot(c, float3(.0423282422610123, .878468636469772, .0791661274605434)),
        dot(c, float3(.0423756549057051, .0784336, .879142973793104)));
    c = saturate((log2(max(c, 1e-10)) + 12.47393) / 16.5);
    float3 x2 = c * c, x4 = x2 * x2;
    c = 15.5 * x4 * x2 - 40.14 * x4 * c + 31.96 * x4 - 6.868 * x2 * c + .4298 * x2 + .1191 * c - .00232;
    c = pow(max(c, 0), 1.16);
    float l = lum(c);
    c = l + (c - l) * 1.22;
    return max(float3(dot(c, float3(1.19687900512017, -.0980208811401368, -.0990297440797205)),
                   dot(c, float3(-.0528968517574562, 1.15190312990417, -.0989611768448433)),
                   dot(c, float3(-.0529716355144438, -.0980434501171241, 1.15107367264116))),
        0);
}
float3 toned(float3 c, Tone t) {
    c *= t.v.rgb;
    float l = lum(c);
    return max(l + (c - l) * t.v.w, 0);
}
/// Schatten, Mitten und Lichter gehen über je drei Blendenstufen ineinander über
float3 split_tone(Develop* d, float3 c) {
    float e = log2(max(lum(c), 1e-6) / .18);
    float lo = 1 - smoothstep(d->split.x - 1.5, d->split.x + 1.5, e);
    float hi = smoothstep(d->split.y - 1.5, d->split.y + 1.5, e);
    return toned(c, d->low) * lo + toned(c, d->mid) * max(1 - lo - hi, 0) + toned(c, d->high) * hi;
}
float curve(Develop* d, uint k, float x) {
    float p = saturate(x) * (CURVE - 1);
    uint i = min(uint(p), CURVE - 2);
    return lerp(d->curves[k * CURVE + i], d->curves[k * CURVE + i + 1], p - i);
}
/// Farbtabelle einer Datei, Eingabe sind fertige Farben
float3 file_table(uint t, float3 c) {
    if (t == NONE) return c;
    uint w, h, n;
    T3[NonUniformResourceIndex(t)].GetDimensions(w, h, n);
    return T3[NonUniformResourceIndex(t)].SampleLevel(S_LINEAR, (saturate(c) * (w - 1) + .5) / w, 0).rgb;
}

[shader("compute")] [numthreads(4, 4, 4)]
void grade_bake(uint3 id: SV_DispatchThreadID) {
    Develop* d = pc.d;
    float3 c = table_out(float3(id) / (TABLE - 1));
    c = max(float3(dot(d->balance[0].xyz, c), dot(d->balance[1].xyz, c), dot(d->balance[2].xyz, c)), 0);
    c = agx(split_tone(d, c));
    if (d->contrast != 1) c = min(pow(max(c / .42, 1e-5), d->contrast) * .42, lerp(c, 1, .35));
    float l = lum(c);
    // Blasses gewinnt mehr als ohnehin Kräftiges
    float s = (max(c.r, max(c.g, c.b)) - min(c.r, min(c.g, c.b))) / max(max(c.r, max(c.g, c.b)), 1e-4);
    c = l + (c - l) * d->saturation * (1 + d->vibrance * sq(1 - saturate(s)));
    c = saturate(c + d->lift * (1 - c) * (1 - c) * .5);
    c = float3(curve(d, 1, c.r), curve(d, 2, c.g), curve(d, 3, c.b));
    c = float3(curve(d, 0, c.r), curve(d, 0, c.g), curve(d, 0, c.b));
    float3 t = lerp(file_table(d->lut[0], c), file_table(d->lut[1], c), d->lut_mix);
    RW3[pc.dst][id] = float4(saturate(lerp(c, t, d->lut_strength)), 1);
}
