// Bewegte Ecken: Skelett, Wind, niedergetretene Halme und Spuren im Schnee, für dieses und das letzte Bild.
#pragma once
#include "cluster_grow.slang"
#include "ground_maps.slang"
#include "land_types.slang"
#include "math.slang"
#include "noise.slang"
#ifdef OWN
#include "own_move.slang"
#endif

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

/// Ganze Bäume wiegen sich: oben viel, am Fuß nichts, jeder in seinem Takt. at: Fuß, tall: Höhe
float3 sway(Frame* f, float3 w, float3 at, float tall, float variation, float t) {
    at -= f->origin;
    float g = vnoise(float3(at.xz * .06 - t * float2(.35, .14), t * .12)) * 1.6 - .1;
    float beat = sin(t * (6.5 / sqrt(tall)) + variation * 40) * .45;
    return float3(.93, 0, .37) * (g + beat) * sq(saturate((w.y - f->origin.y - at.y) / tall)) * min(tall * .012, .16)
        * f->wind;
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
float snow_lift(Frame* f, float3 w, float d) {
    float2 q = w.xz - f->origin.xz;
    float weh = vnoise(float3(q * .35, 5)) * .6 + vnoise(float3(q * 1.3, 8)) * .3 + .45;
    return min(f->air->snow_depth, .4) * weh * saturate(1 - d * 14);
}

/// Vom Modell in die Welt, jetzt und im letzten Bild. p, pp: Ruhelage oder Stelle der verformten Figur
void place(Frame* f, Instance* i, float3 p, float3 pp, uint color, out float3 w, out float3 wp) {
    float time = f->time;
    w = xform(i->m0, i->m1, i->m2, p);
    wp = xform(i->p0, i->p1, i->p2, pp);
    if ((i->flags & I_WIND) != 0) {
        // Was keinen halben Bildpunkt ausmacht, bewegt sich nicht: Fernes kostet dadurch nichts
        float k = float(color >> 24) / 255, px = f->wind * f->lod_px / max(length(w - f->cam), f->near);
        float tall = f->meshes[i->mesh].sphere.w * 2 * i->scale, far = saturate(k * px - .5);
        if (tall > 2.5 && px * tall * .012 > .5) {
            float3 at = float3(i->m0.w, i->m1.w, i->m2.w);
            float v = i->variation;
            float3 now = sway(f, w, at, tall, v, time), old = sway(f, wp, at, tall, v, time - f->dt);
            w += now;
            wp += old;
        }
        if (far > 0) {
            w += wind(f, w, k * far, time);
            wp += wind(f, wp, k * far, time - f->dt);
        }
        // Hinter dem letzten Tritt steht ein Kreis um alle: Weiter weg fragt niemand die einzelnen
        float4 all = *(float4*)(f->treads + f->treads_n);
        if (k > 0 && sq(w.x - all.x) + sq(w.z - all.z) < sq(all.w)) {
            w += yield(f, w, k, time, 0);
            wp += yield(f, wp, k, time - f->dt, f->dt);
        }
    }
    if ((i->flags & I_TERRAIN) != 0) {
        float d = trail(f, w.xz).x;
        if (f->air->snow_depth > 0) {
            float up = snow_lift(f, w, d);
            w.y += up;
            wp.y += up;
        }
        w.y -= d;
        wp.y -= d;
    }
}

/// Eine Ecke in der Welt, jetzt und im letzten Bild. k: ihre Nummer im Cluster, p und color: ihre Ruhelage und Farbe
void corner(Frame* f, Instance* i, Mesh* m, Slab s, uint k, float3 p, uint color, out float3 w, out float3 wp) {
    float3 pp = p;
    if (i->skinned != nullptr) {
        uint vi = figure_vertex(m, s.c, k);
        p = i->skinned[vi].pos;
        pp = i->skinned[vi].prev;
    }
    if ((i->flags & I_LAND) != 0) land_corner(f, i, m->verts[figure_vertex(m, s.c, k)].uv.x, p, pp);
    place(f, i, p, pp, color, w, wp);
#ifdef OWN
    own_corner(f, i, m, s, k, w, wp);
#endif
}
