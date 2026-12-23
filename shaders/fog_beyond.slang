// Bodennebel jenseits des Volumens: eine Rechnung je Blick, damit Schneetreiben, Sandsturm und Regen auch die Ferne
// und den Himmel darüber einhüllen. Gilt für Szenen mit [sky] oder [weather].
#pragma once
#include "cloud_shade.slang"
#include "math.slang"

/// Strecke t0 bis t1 entlang d, von der Kamera aus gemessen
void fog_beyond(Frame* f, float3 d, float t0, float t1, inout float3 c) {
    if (f->air->on == 0 || t1 <= t0) return;
    // Dichte wie in fog_at: am Boden dicht, darüber ein dünner Rest bis in 900 m Höhe
    float y = f->cam.y, H = f->fog_height, s = abs(d.y) < 1e-3 ? 1e-3 : d.y;
    float oben = s > 0 ? min(t1, max(900 - y, 0) / s) : t1;
    float a = max(y + s * t0, 0), b = max(y + s * t1, 0);
    float unten = min(abs((exp(-a / H) - exp(-b / H)) * H / s), t1 - t0) * 1.2;
    float od = f->fog_density * (unten + .10 * max(oben - t0, 0));
    if (od < .002) return;
    float k = dot(d, f->sun_dir), g = .65, g2 = g * g;
    float keule = (1 - g2) / (4 * PI * pow(max(1 + g2 - 2 * g * k, 1e-3), 1.5));
    float3 l = f->sun_color * cloud_shade(f, f->cam + d * min(t1, 400)) * (keule * .8 + .02) + f->ambient * .5 / PI
        + f->sky_horizon * f->sky_intensity * .12;
    l *= lerp(float3(1), f->air->sand_color, saturate(f->air->sand * 1.5));
    c = lerp(c, l, 1 - exp(-od));
}
