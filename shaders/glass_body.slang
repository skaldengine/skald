// Licht im Inneren: Trübung, Risse und Blasen, und was Staub oder Rauch von den Lampen abbekommt.
#pragma once
#include "glass_surface.slang"
#include "trace.slang"

/// Wie viel eine Sonne oder Lampe in Richtung c nach vorn streut, im Mittel 1
float lobe(float c) { return .7 + 1.1 * pow(saturate(c), 3) + .2 * sq(c); }

/// Eine Lampe nach Stärke am Ort auswählen, ohne Rücksicht auf eine Fläche
bool pick_lamp(Frame* f, float3 p, inout uint s, out float3 dir, out float dist, out float3 e, out float r) {
    float sum = 0, best = 0;
    dir = 0;
    dist = 0;
    e = 0;
    r = 0;
    for (uint k = 0; k < f->light_count; k++) {
        Light l = f->lights[k];
        float3 q = l.pos - p;
        float d2 = dot(q, q);
        if (d2 > l.range * l.range) continue;
        float di = sqrt(d2), w = sq(saturate(1 - sq(d2 / (l.range * l.range)))) / (d2 + l.radius * l.radius);
        if (l.cone > 0) w *= smoothstep(l.cone, lerp(l.cone, 1, .35), dot(-q / di, l.dir));
        float g = lum(l.color) * w;
        if (g <= 0) continue;
        sum += g;
        if (rnd(s) * sum < g) {
            best = g;
            e = l.color * w;
            dir = q / di;
            dist = di;
            r = l.radius;
        }
    }
    if (sum <= 0) return false;
    e *= sum / best;
    return true;
}
/// Licht, das an einem Punkt in der Schwebe ankommt und zum Auge gestreut wird. n = 0: nach allen Seiten,
/// sonst eine matte Fläche
float3 light_in(Frame* f, float3 p, float3 d, float3 n, inout uint s) {
    bool flat = dot(n, n) > .5;
    float3 c = 0, t, b;
    float nl = flat ? dot(n, f->sun_dir) : 1;
    if (lum(f->sun_color) > 0 && nl > 0) {
        basis(f->sun_dir, t, b);
        float r = sqrt(rnd(s)) * f->sun_radius, a = 6.2832 * rnd(s);
        float3 l = normalize(f->sun_dir + (t * cos(a) + b * sin(a)) * r);
        if (!shadowed(f, p, l, .001, 300, 1))
            c += f->sun_color * through(f, p, l, 300) * (flat ? nl : .5 * lobe(dot(d, l)));
    }
    float3 l, e;
    float di, r;
    if (pick_lamp(f, p, s, l, di, e, r)) {
        nl = flat ? saturate(dot(n, l)) : .5 * lobe(dot(d, l));
        if (nl > 0 && !shadowed(f, p, l, .001, di - max(.03, r * 1.2), 1)) c += e * nl * through(f, p, l, di);
    }
    return c / PI + f->ambient * (flat ? lerp(.35, 1, n.y * .5 + .5) : .75);
}

/// Risse und Blasen auf einem Stück Weg: Flächen, an denen das Rauschen durch die Mitte geht.
/// x: Deckkraft, y: Funkeln, z: wo
float3 flaws(Glass g, float3 lp, float3 ld, float t, float j) {
    static const int N = 9;
    float dt = t / N, a = 0, glint = 0, at = 0;
    float3 u = 1 / g.flaw_size;
    float3 q = lp * u, s = ld * u * dt;
    // Risse stehen hoch und laufen quer: das Feld ist in einer Richtung gestreckt
    static const float3 K = float3(1, .38, 1);
    float last = vnoise(q * K) - .5;
    for (int k = 0; k < N; k++) {
        float3 e = q + s;
        float v = vnoise(e * K) - .5;
        if (v * last < 0) {
            float w = last / (last - v);
            float3 c = lerp(q, e, w);
            float patch = smoothstep(.62 - .28 * g.flaws, .86 - .2 * g.flaws, vnoise(c * 1.3 + 40));
            float fein = .35 + .65 * smoothstep(.35, .75, vnoise(c * 9));
            float o = patch * fein * .8 * saturate(g.flaws * 1.4);
            glint += (1 - a) * o * smoothstep(.72, .9, vnoise(c * 21 + 3));
            at += (1 - a) * o * (k + w) * dt;
            a += (1 - a) * o;
        }
        // Blasen: eine Kugel je Zelle, nur ihr Rand ist zu sehen
        float3 m = q + s * j, z = floor(m * 3);
        float h = hash31(z + 7);
        if (h < g.flaws * .22) {
            float3 mid = z + .3 + .4 * float3(hash31(z + 1), hash31(z + 2), hash31(z + 3));
            float3 r = mid - m * 3, dir = normalize(ld);
            float x = length(r - dir * dot(r, dir)) / (.03 + .13 * h / max(g.flaws * .22, .01));
            float o = smoothstep(.55, .92, x) * smoothstep(1.0, .95, x) * .7;
            at += (1 - a) * o * (k + .5) * dt;
            a += (1 - a) * o;
        }
        q = e;
        last = v;
    }
    return float3(a, glint, a > 0 ? at / a : t);
}

/// Ein Stück Weg durch einen Körper: schwächt thr, sammelt Licht in rad
void body(Frame* f, Glass g, uint inst, float3 o, float3 d, float t, inout float3 thr, inout float3 rad, inout uint s) {
    if (g.flaws > 0) {
        Instance* i = f->instances + inst;
        // Ort und Richtung im Modell, damit die Risse mitwandern
        float3 r = o - float3(i->m0.w, i->m1.w, i->m2.w);
        float k = 1 / sq(max(length(float3(i->m0.x, i->m1.x, i->m2.x)), 1e-4));
        float3 lp = (i->m0.xyz * r.x + i->m1.xyz * r.y + i->m2.xyz * r.z) * k;
        float3 ld = (i->m0.xyz * d.x + i->m1.xyz * d.y + i->m2.xyz * d.z) * k;
        float3 w = flaws(g, lp, ld, min(t, g.flaw_size * 8), rnd(s));
        if (w.x > .003) {
            float3 l = light_in(f, o + d * w.z, d, 0, s);
            rad += thr * exp(-g.absorb * w.z) * l * lerp(float3(.85), g.haze_color, .5) * (w.x + w.y * 3);
            thr *= 1 - w.x;
        }
    }
    if (g.haze > 0) {
        float w = 1 - exp(-g.haze * t);
        float x = -log(1 - rnd(s) * w) / g.haze;
        if (w > .002) rad += thr * exp(-g.absorb * x) * g.haze_color * w * light_in(f, o + d * x, d, 0, s);
        thr *= 1 - w;
    }
    thr *= exp(-g.absorb * t);
}
