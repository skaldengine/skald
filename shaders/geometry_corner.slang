// Bewegte Ecken: Skelett, Wind, niedergetretene Halme und Spuren im Schnee, für dieses und das letzte Bild.
#pragma once
#include "ground_maps.slang"
#include "land_types.slang"
#include "math.slang"
#include "noise.slang"

/// Auslenkung durch den Wind. amount: wie weich die Ecke ist, t: Sekunden
float3 wind(Frame* f, float3 w, float amount, float t) {
    if (amount <= 0) return 0;
    w -= f->origin;
    float g = vnoise(float3(w.xz * .22 - t * float2(.9, .35), t * .25)) * 2 - .35;
    // Böen ziehen als Wellen über Wiesen und Wälder und drücken alles in ihre Richtung
    float b = f->air->gust > 0 ? f->air->gust * (vnoise(float3((w.xz - f->air->drift * 1.6) * .045, 7)) * 2.4 - .5) : 0;
    float s = sin(t * 2.3 + w.x * 1.7 + w.z * 1.1) * .35 + sin(t * 5.1 + w.x * 4.1 + w.y * 3.3) * .16;
    return float3(.9, -.10, .4) * (g + s + b) * amount * f->wind;
}

/// Halme weichen Füßen aus und legen sich unter Schwingen. `back` = Sekunden zurück, fürs vorige Bild
float3 yield(Frame* f, float3 w, float amount, float t, float back) {
    float3 o = 0;
    if (amount <= 0) return o;
    for (uint n = 0; n < f->treads_n; n++) {
        Tread q = f->treads[n];
        float3 d = w - (q.pos - q.vel * back);
        float l = length(d.xz) + 1e-3;
        if (l >= q.radius) continue;
        float k = sq(1 - l / q.radius);
        if (q.gust > 0) {
            float h = saturate(1 - max(-d.y, 0) / 22);
            float z = sin(t * 17 + w.x * 2.3 + w.z * 3.1) * .5 + .7;
            o += (normalize(float3(d.x, 0, d.z) / l + q.vel * .04 + 1e-4) + float3(0, -.35, 0)) * k * h * q.gust * z
                * min(amount * 1.6, .24);
        } else {
            k = 1 - sq(l / q.radius);
            o += float3(d.x / l, -.55, d.z / l) * k * saturate(1.6 - abs(d.y - .3)) * min(amount * 7, .34 * q.radius);
        }
    }
    float l = length(o);
    return l > .24 ? o * (.24 / l) : o;
}

/// Höhe der Schneedecke auf dem Gelände. Wo jemand gegangen ist, liegt sie flach
float snow_lift(Frame* f, float3 w, float y, float d) {
    float2 q = w.xz - f->origin.xz;
    float weh = vnoise(float3(q * .35, 5)) * .6 + vnoise(float3(q * 1.3, 8)) * .3 + .45;
    return min(f->air->snow_depth, .4) * weh * saturate(1 - d * 14);
}

/// Eine Ecke in der Welt, jetzt und im letzten Bild
void corner(Frame* f, Instance* i, Vertex* a, uint vi, float time, out float3 w, out float3 wp) {
    float3 p = a->pos, pp = p;
    if (i->skinned != nullptr) {
        p = i->skinned[vi].pos;
        pp = i->skinned[vi].prev;
    }
    if ((i->flags & I_LAND) != 0) land_corner(f, i, a, p, pp);
    w = xform(i->m0, i->m1, i->m2, p);
    wp = xform(i->p0, i->p1, i->p2, pp);
    if ((i->flags & I_WIND) != 0) {
        float k = float(a->color >> 24) / 255;
        w += wind(f, w, k, time);
        wp += wind(f, wp, k, time - f->dt);
        if (f->treads_n > 0) {
            w += yield(f, w, k, time, 0);
            wp += yield(f, wp, k, time - f->dt, f->dt);
        }
    }
    if ((i->flags & I_TERRAIN) != 0) {
        float d = trail(f, w.xz).x;
        if (f->air->snow_depth > 0) {
            float up = snow_lift(f, w, float(a->normal >> 16) / 65535, d);
            w.y += up;
            wp.y += up;
        }
        w.y -= d;
        wp.y -= d;
    }
}
