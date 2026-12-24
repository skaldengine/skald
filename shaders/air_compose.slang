// Luft, Wolken und Regenbogen über das fertige Bild legen. Hier fließen die Tabellen in composite.slang ein.
#pragma once
#include "air.slang"
#include "cloud_shade.slang"
#include "night.slang"

/// Luft bis zur Entfernung t (Meter): zur Kamera gestreutes Licht und Durchlass
float4 far_air(Frame* f, float2 uv, float t) {
    uint w, h, n;
    T3[f->air->aerial].GetDimensions(w, h, n);
    float s = sqrt(saturate(t / 48000));
    float4 a = T3[f->air->aerial].SampleLevel(S_LINEAR, float3(uv, s - .5 / n), 0);
    float k = saturate(s * n); // vor der ersten Schicht ist fast nichts
    return float4(a.rgb * k, lerp(1, a.a, k));
}
/// Wolken an diesem Bildpunkt, ohne über Bergkanten zu mischen. far: mittlere Entfernung in Metern
float4 clouds_here(Frame* f, float2 uv, float t, out float far) {
    far = t;
    if (before_clouds(f, t)) return float4(0, 0, 0, 1);
    uint w, h;
    T2[f->air->clouds].GetDimensions(w, h);
    float2 p = uv * float2(w, h) - .5, b = floor(p), r = p - b;
    float lim = t >= 1e4 ? 1000 : t * 1e-3;
    float4 s = 0;
    float ws = 0;
    far = 0;
    for (int i = 0; i < 4; i++) {
        int2 o = int2(i & 1, i >> 1), q = clamp(int2(b) + o, int2(0), int2(w, h) - 1);
        float2 n = T2[f->air->cloud_info].Load(int3(q, 0)).xy;
        float g = (o.x == 0 ? 1 - r.x : r.x) * (o.y == 0 ? 1 - r.y : r.y);
        g *= exp(-abs(log2(max(n.y, .001) / max(lim, .001))) * 4) + 1e-4;
        s += T2[f->air->clouds].Load(int3(q, 0)) * g;
        far += n.x * g;
        ws += g;
    }
    far *= 1000 / ws;
    s /= ws;
    // Gemischt mit dem Himmel nebenan: Vor der Wolke ist keine Wolke
    if (t < 1e4) s = lerp(s, float4(0, 0, 0, 1), saturate((far - t) / max(t * .12, 30)));
    return s;
}

/// Farbe des Regenbogens im Winkel w (Grad) um den Gegenpunkt der Sonne: beide Bögen, das helle Feld im inneren
/// und das dunkle Band dazwischen
float3 bow_color(float w) {
    float3 r0 = float3(42.3, 41.5, 40.5), r1 = float3(50.5, 51.6, 53.4);
    float3 a = (w - r0) / float3(.62, .58, .62), b = (w - r1) / float3(1.1, 1.05, 1.15);
    // Überzählige Bögen innen, nach Airy
    float3 x = saturate((r0 - w) / 3.2);
    float3 innen = (.5 + .5 * cos((r0 - w) * 5.2)) * exp(-(r0 - w) * 1.1) * step(w, r0) * .22;
    float3 c = exp(-a * a) + innen + exp(-b * b) * .32;
    c += .085 * smoothstep(42, 38, w) + .03 * smoothstep(53, 57, w);
    return c - .035 * smoothstep(42.4, 43.4, w) * smoothstep(50.4, 49.4, w);
}
float3 rainbow(Frame* f, float3 d, float t) {
    if (f->air->bow <= 0) return 0;
    float w = degrees(acos(clamp(-dot(d, f->sun_dir), -1, 1)));
    if (w > 60 || d.y < -.35) return 0;
    // Je weiter der Blick durch Regen geht, desto kräftiger
    float weg = 1 - exp(-min(t, 6000) / 1400);
    return bow_color(w) * f->sun_color * f->air->bow * weg * .034 * smoothstep(.75, .1, d.y);
}

/// Ersetzt die Luftperspektive aus [env], sobald es eine Atmosphäre oder Wolken gibt. t ab 10 km: Himmel
/// Ergebnis: Entfernung der Wolken und wie viel vom Bild sie verdecken
float2 through_air(Frame* f, float2 uv, float3 d, float t, inout float3 c) {
    Air* a = f->air;
    float2 cloud = 0;
    if (a->on == 0) return 0;
    bool sky = t >= 1e4;
    if ((a->on & AIR_SKY) != 0 && !sky) {
        float4 l = far_air(f, uv, t);
        c = c * l.a + l.rgb;
    }
    if ((a->on & AIR_CLOUDS) != 0) {
        float far;
        float4 s = clouds_here(f, uv, t, far);
        if (s.a < .999) {
            cloud = float2(far, 1 - s.a);
            if ((a->on & AIR_SKY) != 0) {
                float4 l = far_air(f, uv, far);
                s.rgb = s.rgb * l.a + l.rgb * (1 - s.a);
            } else
                s.rgb = lerp(s.rgb, f->sky_horizon * f->sky_intensity * (1 - s.a), 1 - exp(-far / 38000));
            c = c * s.a + max(s.rgb, 0);
        }
    }
    c = max(c + rainbow(f, d, sky ? 6000 : t), 0);
    return cloud;
}
