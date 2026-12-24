// Licht, das auf eine Stelle der Welt fällt, unabhängig von der Kamera: Sonne, eine Lampe und ein Abpraller, der an
// seinem Ende den Lichtspeicher fragt. So wandert Licht von Bild zu Bild beliebig weit.
#pragma once
#include "brdf.slang"
#include "trace.slang"

/// Sonne und eine ausgewählte Lampe mit Schatten, als Beleuchtung / PI. fresh: wie sehr sich die Lampe gerade ändert
float3 direct_at(Frame* f, float3 p, float3 n, float lift, uint channels, inout uint s, out float fresh) {
    fresh = 0;
    float3 o = p + n * lift, c = 0;
    float nl = dot(n, f->sun_dir);
    if (nl > 0 && lum(f->sun_color) > 0) {
        float3 t, b;
        basis(f->sun_dir, t, b);
        float r = sqrt(rnd(s)) * f->sun_radius, a = 2 * PI * rnd(s);
        float far = (f->air->on & AIR_SKY) != 0 ? 7000 : 300, clear = cloud_shade(f, p);
        if (sunny(f, clear) && !shadowed(f, o, normalize(f->sun_dir + t * r * cos(a) + b * r * sin(a)), .0005, far, 1))
            c += f->sun_color * clear * nl / PI * through(f, o, f->sun_dir, far);
    }
    c += lamp_at(f, p, n, o, channels, 1, s, fresh);
    return c;
}
/// Leuchtdichte, die ein Strahl findet, der bei p beginnt
float3 bounce_from(Frame* f, float3 o, float3 d, inout uint s, out Hit h) {
    h = trace(f, o, d, 250, .3);
    if (h.sky) return behind_glass(f, o, d, 250, 3, sky_map(f, d, 3));
    float3 e;
    float k = pane_side(h, s);
    if (h.pane > 0 || !cache_read(f, h.pos, h.n, s, e, false)) {
        float fresh;
        e = direct_at(f, h.pos, h.n, .004 + h.t * .001, h.channels, s, fresh) + ambient_at(f, h.pos, h.n);
    }
    // Das Leuchten von Lampen ist ihr direktes Licht, und das rechnet jeder selbst
    e = e * k * lerp(h.albedo, h.albedo * .6, h.metal) + (h.lamp ? float3(0) : h.emissive);
    return behind_glass(f, o, d, h.t, 3, e);
}
