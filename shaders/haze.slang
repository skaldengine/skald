// Luft jenseits des Nebelvolumens
#pragma once
#include "common.slang"

/// Optische Tiefe von f->fog_far bis t entlang d. Mit fog_fade wird der Nebel wie im Volumen nach oben dünner: der
/// Fuß eines Berges versinkt, sein Gipfel bleibt klar
float haze_depth(Frame* f, float3 d, float t) {
    float a = f->fog_far, b = min(t, 900);
    if (b <= a) return 0;
    if (f->fog_fade <= 0) return (b - a) * f->fog_density * .30;
    float H = f->fog_height, s = abs(d.y) < 1e-3 ? 1e-3 : d.y;
    float low = max(f->cam.y + s * a, 0), top = max(f->cam.y + s * b, 0);
    float dense = min(abs((exp(-low / H) - exp(-top / H)) * H / s), b - a);
    return f->fog_density * (dense + .07 * (b - a));
}
/// Streuung nach vorn (Henyey-Greenstein), c: Kosinus zum Licht
float hg(float c, float g) {
    float g2 = g * g;
    return (1 - g2) / (4 * PI * pow(max(1 + g2 - 2 * g * c, 1e-3), 1.5));
}
/// Wie viel Sonne der Nebel zur Kamera streut, c: Kosinus zwischen Blick und Sonne
float sun_in_fog(Frame* f, float c) { return (hg(c, .65) * .8 + .02) * lerp(sq(saturate(c)), 1, f->fog_back); }
