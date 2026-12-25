// Licht im Inneren: Trübung, Risse und Blasen, und was Staub oder Rauch von den Lampen abbekommt.
#pragma once
#include "glass_surface.slang"
#include "trace.slang"

/// Wie viel eine Sonne oder Lampe in Richtung c nach vorn streut, im Mittel 1
float lobe(float c) { return .7 + 1.1 * pow(saturate(c), 3) + .2 * sq(c); }

/// Eine Lampe nach Stärke am Ort auswählen, ohne Rücksicht auf eine Fläche. dist: so weit muss der Weg frei sein
bool pick_lamp(Frame* f, float3 p, inout uint s, out float3 dir, out float dist, out float3 e) {
    float sum = 0, best = 0, w;
    dir = 0;
    dist = 0;
    e = 0;
    Draw lots = Draw(cell_at(f, p), 6, rnd(s));
    uint id;
    while (lots.next(f->lamps, id, w)) {
        Light l = f->lights[id];
        if ((l.flags & LF_KEYED) != 0) continue;
        Ray2Lamp r = to_lamp(l, p, float2(rnd(s), rnd(s)));
        float g = lum(r.e) * w;
        if (g <= 0) continue;
        sum += g;
        if (rnd(s) * sum < g) {
            best = lum(r.e);
            e = r.e;
            dir = r.dir;
            dist = free_way(l, r.dist);
        }
    }
    if (sum <= 0) return false;
    e *= sum / best;
    return true;
}
/// Sonne oder eine Lampe, nach Stärke gewürfelt, die an einem Punkt in der Schwebe ankommt und zum Auge gestreut wird.
/// n = 0: nach allen Seiten, sonst eine matte Fläche
float3 light_in(Frame* f, float3 p, float3 d, float3 n, inout uint s) {
    bool flat = dot(n, n) > .5;
    float3 l, e, t, b, q = f->sun_dir;
    float far;
    if (!pick_lamp(f, p, s, l, far, e)) e = 0;
    basis(q, t, b);
    float w = sqrt(rnd(s)) * f->sun_radius, a = 6.2832 * rnd(s);
    q = normalize(q + (t * cos(a) + b * sin(a)) * w);
    float3 sun = f->sun_color * (flat ? saturate(dot(n, q)) : .5 * lobe(dot(d, q)));
    e *= flat ? saturate(dot(n, l)) : .5 * lobe(dot(d, l));
    float x = lum(sun), y = lum(e);
    if (x + y <= 0) return 0;
    if (rnd(s) * (x + y) < x) {
        e = sun * (x + y) / x;
        l = q;
        far = 300;
    } else
        e *= (x + y) / max(y, 1e-9);
    return shadowed(f, p, l, .001, far, 1) ? 0 : e * through(f, p, l, far) / PI;
}
/// Alles, was auf dem ganzen Weg beleuchtet werden will. Licht bekommt nur eines davon, nach Stärke: Fünf staubige
/// Scheiben hintereinander kosten so viel wie eine. Den Rest macht das Mitteln über Bilder, siehe calm
struct Ask {
    float3 p, n, w;
    float3 d, now; // Richtung des Blicks dort und gerade
    float3 all; // Anteile zusammen: So viel vom Licht kommt an
    float sum;
    [mutating]
    void add(Frame* f, float3 share, float3 at, float3 normal, inout uint s) {
        float g = lum(share);
        all += share;
        sum += g;
        if (g > 0 && rnd(s) * sum <= g) {
            p = at;
            n = normal;
            w = share / g;
            d = now;
        }
    }
};

/// Risse und Blasen auf einem Stück Weg: Flächen, an denen das Rauschen durch die Mitte geht.
/// x: Deckkraft, y: Funkeln, z: wo. n: Schritte
float3 flaws(Glass g, float3 lp, float3 ld, float t, float j, int n) {
    float dt = t / n, a = 0, glint = 0, at = 0;
    float3 u = 1 / g.flaw_size;
    float3 q = lp * u, s = ld * u * dt;
    // Risse stehen hoch und laufen quer: das Feld ist in einer Richtung gestreckt
    static const float3 K = float3(1, .38, 1);
    float last = vnoise(q * K) - .5;
    for (int k = 0; k < n; k++) {
        float3 e = q + s;
        float v = vnoise(e * K) - .5;
        if (v * last < 0) {
            float w = last / (last - v);
            float3 c = lerp(q, e, w);
            float patch = smoothstep(.62 - .28 * g.flaws, .86 - .2 * g.flaws, vnoise(c * 1.3 + 40));
            float fein = .35 + .65 * smoothstep(.35, .75, vnoise(c * 9));
            float o = patch * fein * .8 * saturate(g.flaws * 1.4);
            float2 z = float2(c.x * .8 - c.z * .6, c.x * .6 + c.z * .8);
            float fleck = vnoise(c * 21 + 3) * .5 + vnoise(float3(z.x, c.y * .9 + z.y * .4, z.y) * 34) * .5;
            glint += (1 - a) * o * smoothstep(.66, .8, fleck);
            at += (1 - a) * o * (k + w) * dt;
            a += (1 - a) * o;
        }
        // Blasen: eine Kugel je Zelle, nur ihr Rand ist zu sehen
        float3 m = q + s * j, z = floor(m * 3);
        float h = hash31(z + 7);
        if (h < g.flaws * .13) {
            float3 mid = z + .3 + .4 * float3(hash31(z + 1), hash31(z + 2), hash31(z + 3));
            float3 r = mid - m * 3, dir = normalize(ld);
            float x = length(r - dir * dot(r, dir)) / (.02 + .11 * sq(h / max(g.flaws * .13, .01)));
            float o = smoothstep(.55, .92, x) * smoothstep(1.0, .95, x) * .7;
            at += (1 - a) * o * (k + .5) * dt;
            a += (1 - a) * o;
        }
        q = e;
        last = v;
    }
    return float3(a, glint, a > 0 ? at / a : t);
}

/// Ein Stück Weg durch einen Körper: schwächt thr, meldet an, was Licht braucht. Gibt zurück, was er selbst leuchtet
float3 body(Frame* f, uint mat, uint inst, float3 o, float3 d, float t, inout float3 thr, inout Ask ask, inout uint s) {
    Glass g = f->materials[mat].glass;
    float3 own = f->materials[mat].emissive * f->instances[inst].glow;
    if (max(own.r, max(own.g, own.b)) > 0) {
        float3 k = max(g.absorb + g.haze, 8);
        own *= thr * (1 - exp(-k * t));
    }
    if (g.flaws > 0) {
        Instance* i = f->instances + inst;
        // Ort und Richtung im Modell, damit die Risse mitwandern
        float3 r = o - float3(i->m0.w, i->m1.w, i->m2.w);
        float k = 1 / sq(max(length(float3(i->m0.x, i->m1.x, i->m2.x)), 1e-4));
        float3 lp = (i->m0.xyz * r.x + i->m1.xyz * r.y + i->m2.xyz * r.z) * k;
        float3 ld = (i->m0.xyz * d.x + i->m1.xyz * d.y + i->m2.xyz * d.z) * k;
        // Weit hinten im Körper genügt es gröber
        int n = saves(f, T_GLASS_WEIGHT) && max(thr.r, max(thr.g, thr.b)) < .4 ? 5 : 9;
        float3 w = flaws(g, lp, ld, min(t, g.flaw_size * 8), rnd(s), n);
        if (w.x > .003) {
            float3 l = lerp(float3(.85), g.haze_color, .5) * (w.x + w.y * 3);
            ask.add(f, thr * exp(-g.absorb * w.z) * l, o + d * w.z, 0, s);
            thr *= 1 - w.x;
        }
    }
    if (g.haze > 0) {
        float w = 1 - exp(-g.haze * t);
        float x = -log(1 - rnd(s) * w) / g.haze;
        if (w > .002) ask.add(f, thr * exp(-g.absorb * x) * g.haze_color * w, o + d * x, 0, s);
        thr *= 1 - w;
    }
    thr *= exp(-g.absorb * t);
    return own;
}
