// Licht in den Wolken: Weg zur Sonne, mehrfache Streuung als Reihe schwächerer Lichter, Himmel, Blitze.
#pragma once
#include "cloud_density.slang"
#include "cloud_shade.slang"
#include "rays.slang"

/// Doppelte Streukeule: silberner Rand gegen die Sonne, etwas Licht zurück
float lobe(float c, float g) { return (1 - g * g) / (4 * PI * pow(max(1 + g * g - 2 * g * c, 1e-4), 1.5)); }
float phase_cloud(float c, float k) { return lerp(lobe(c, -.28 * k), lobe(c, .82 * k), .58); }

/// Wasser und Eis zwischen dem Punkt und der Sonne, als optische Dicke. dt: erster Schritt in Metern
float depth_to_sun(Frame* f, float3 p, float y, int n, float dt = 34) {
    float s = 0, t = 0;
    for (int i = 0; i < n; i++) {
        float3 q = p + f->sun_dir * (t + dt * .5);
        float h, yy = y + f->sun_dir.y * (t + dt * .5);
        float d = cloud_form(f, q, yy, 1 + i * .4, h);
        // Fein nur am Anfang: Dort formt der Schatten die Knollen
        if (d > 0 && i < 2) d = cloud_frayed(f, q, yy, d, h, 1);
        s += cloud_ext(f->air, q.xz - f->origin.xz, d, h) * dt;
        t += dt;
        dt *= 2.1;
    }
    return s;
}
/// Umgebung und Sonne einmal je Strahl
struct Glow {
    float3 sun, top, low;
    float c;
};
Glow glow_of(Frame* f, float3 d) {
    Air* a = f->air;
    Glow g;
    g.c = dot(d, f->sun_dir);
    float mid = lerp(a->cloud_low, a->cloud_high, .45);
    g.sun = key_at(f, mid);
    if ((a->on & AIR_SKY) != 0) {
        float3 hor = normalize(float3(f->sun_dir.x, .12, f->sun_dir.z) + 1e-4);
        float open = min(f->sky_intensity, 1);
        g.top = (sky_air(f, float3(0, 1, 0)) * .7 + sky_air(f, normalize(hor * float3(-1, 1, -1))) * .3) * open;
        g.low = sky_air(f, hor) * .10 * open + g.sun * saturate(f->sun_dir.y) * .035;
    } else {
        g.top = lerp(f->sky_zenith, f->sky_horizon, .4) * f->sky_intensity;
        g.low = g.top * .30 + g.sun * saturate(f->sun_dir.y) * .03;
    }
    return g;
}
/// Licht, das ein Stück Wolke zur Kamera schickt (geteilt durch seine Schwächung)
float3 cloud_glow(Frame* f, Glow g, float3 p, float od, float h, float form) {
    float3 l = 0;
    // Vier Runden: jede streut breiter, dringt tiefer ein und ist schwächer (Wrenninge)
    float w = 1.35, e = 1, k = 1;
    // Flaches Licht kommt durch viele Wolken: Was im Schatten liegt, zeigt dann die Farbe des Himmels
    float flach = smoothstep(.36, .06, f->sun_dir.y);
    od *= 1 + 1.4 * flach;
    // Was oft gestreut ist, hat auch das Blau des Himmels wieder dabei: Unter dichten Wolken ist das Licht grau
    float3 grau = lerp(g.sun, lum(g.sun) * float3(.93, 1, 1.09), .8 * smoothstep(.04, .4, f->sun_dir.y));
    for (int i = 0; i < 4; i++) {
        l += (i == 0 ? g.sun : grau) * (w * exp(-od * e) * phase_cloud(g.c, k));
        w *= .62;
        e *= .26;
        k *= .45;
    }
    // Zuckerwatte: Am Rand fehlt das Licht aus der Tiefe
    l *= lerp(1, .55 + .9 * saturate(form * 2.2), .5 - .5 * g.c);
    l += lerp(g.low, g.top, saturate(h * 1.1)) * lerp(.95, .50, saturate(form)) * lerp(.35, 1, h) * (1 + .5 * flach);
    if (f->air->flash > 0) {
        float3 q = p - f->air->flash_pos;
        float r2 = dot(q, q);
        l += f->air->flash_color * f->air->flash * exp(-sqrt(r2) / 900) / (1 + r2 / 1.2e5);
    }
    return l;
}
