// Bodennebel jenseits des Volumens: eine Rechnung je Blick, damit Schneetreiben, Sandsturm und Regen auch die Ferne
// und den Himmel darüber einhüllen. Gilt für Szenen mit [sky] oder [weather].
#pragma once
#include "ambient.slang"
#include "cloud_shade.slang"
#include "haze.slang"
#include "math.slang"
#include "noise.slang"

/// Nebel aus dem Raster `tex` bis zur Tiefe z in Metern. Wie fein es geteilt ist, hängt von der Qualität ab
float4 fog_within(Frame* f, uint tex, float2 uv, uint2 px, float z) {
    uint w, h, n;
    T3[tex].GetDimensions(w, h, n);
    float2 j = blue2(f, px, 6) - .5;
    float s = pow(saturate(z / f->fog_far), 1 / 2.2) - .5 / n;
    return T3[tex].SampleLevel(S_LINEAR, float3(uv + j / float2(w, h) * .8, s), 0);
}
/// Strecke t0 bis t1 entlang d, von der Kamera aus gemessen: Licht des Nebels und was von dahinter durchkommt
float4 fog_between(Frame* f, float3 d, float t0, float t1) {
    if (f->air->on == 0 || t1 <= t0) return float4(0, 0, 0, 1);
    // Dichte wie in fog_at: am Boden dicht, darüber ein dünner Rest bis in 900 m Höhe
    float y = f->cam.y, H = f->fog_height, s = abs(d.y) < 1e-3 ? 1e-3 : d.y;
    float oben = s > 0 ? min(t1, max(900 - y, 0) / s) : t1;
    float a = max(y + s * t0, 0), b = max(y + s * t1, 0);
    float unten = min(abs((exp(-a / H) - exp(-b / H)) * H / s), t1 - t0) * 1.2;
    float od = f->fog_density * (unten + .10 * max(oben - t0, 0));
    if (od < .002) return float4(0, 0, 0, 1);
    float k = dot(d, f->sun_dir), g = .65, g2 = g * g;
    float keule = (1 - g2) / (4 * PI * pow(max(1 + g2 - 2 * g * k, 1e-3), 1.5));
    float3 l = f->sun_color * cloud_shade(f, f->cam + d * min(t1, 400)) * (keule * .8 + .02)
        + ambient_fog(f, f->cam + d * t0);
    l *= lerp(float3(1), f->air->sand_color, saturate(f->air->sand * 1.5));
    return float4(l * (1 - exp(-od)), exp(-od));
}
void fog_beyond(Frame* f, float3 d, float t0, float t1, inout float3 c) {
    float4 v = fog_between(f, d, t0, t1);
    c = c * v.a + v.rgb;
}
