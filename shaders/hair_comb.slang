// Bewegung der Führungen: Trägheit, Schwerkraft, Wind. Gerechnet wird mit der Auslenkung aus der Ruhelage. Steht eine
// Figur so da, wie sie gemacht ist, ist die null, und die Gestalt bleibt, wie sie in materials.toml steht.
#include "hair_shape.slang"

/// Dieselbe Richtung wie bei Pflanzen und Schnee, Böen laufen als Wellen darüber
float3 gust_at(float3 p) {
    float t = pc.f->time, air = pc.f->wind;
    float g = sin(dot(p, float3(2.1, 1.3, 1.7)) - t * 3.1) + .6 * sin(dot(p, float3(-5, 4, 7)) - t * 6.7);
    float3 swirl = float3(sin(p.z * 9 + t * 5.7), .6 * sin(p.x * 8 + t * 4.1), sin(p.y * 9 + t * 7.3));
    return air * (float3(.9, 0, .4) * (1 + .55 * g) + swirl * .3);
}

[shader("compute")] [numthreads(64, 1, 1)]
void hair_comb(uint3 id: SV_DispatchThreadID) {
    Hair* h = pc.all + pc.n;
    uint i = id.x;
    if (i >= h->guides) return;
    Bend* mine = nth(h->bends, i * POINTS);
    Strand s = h->strands[i];
    Plot t = plot_of(h, s);
    Groom g = h->g;
    Trait me = guide_self(g, float(s.shares >> 16 & 255) / 255);
    float3 n = rest_normal(h, t), up = turned(t.rest, t.now, n);
    // Locken und Strähnen hat jedes Haar für sich, eine Führung zeigt nur, wohin alle pendeln
    g.curl = 0;
    float3 rest[POINTS];
    lie(g, me, t.p, n, 0, 0, h->ball, SEGS, rest);
    float dt = pc.f->dt, scale = h->scale;
    float3 carried = (t.at - t.was) / dt;
    // So schnell läuft niemand: Er wurde versetzt
    bool still = h->fresh != 0 || dot(carried, carried) > 3600 || me.length <= 0;
    if (still || h->steps == 0) {
        [loop]
        for (uint k = 0; k < POINTS; k++) {
            if (still) {
                mine[k].now = 0;
                mine[k].speed = 0;
            }
            mine[k].old = mine[k].now;
        }
        return;
    }
    float len = me.length * scale, part = len / SEGS, tick = dt / h->steps;
    // Lange Haare pendeln langsamer
    float beat = 2 * PI * lerp(1, 7, g.stiff) * clamp(sqrt(.05 / len), .3, 1.6);
    float inner = 2 * lerp(.12, .9, g.damp) * beat;
    // Schon in Ruhe hängt es, wie es soll. Zu spüren ist nur, was die Haltung daran ändert
    float3 heavy = 9.81 * g.weight * (float3(0, -1, 0) - turned(t.rest, t.now, float3(0, -1, 0)));
    float3 c = turned(t.rest, t.now, h->ball.xyz - t.p) * scale;
    float ring = h->ball.w * scale;
    bool hug = ring > 0 && len > ring * .5;
    float3 wind = gust_at(t.at);
    float3 x[POINTS], v[POINTS], from[POINTS], to[POINTS], begin[POINTS];
    [loop]
    for (uint k = 0; k < POINTS; k++) {
        from[k] = turned(t.rest, t.old, rest[k]) * scale;
        to[k] = turned(t.rest, t.now, rest[k]) * scale;
        begin[k] = mine[k].now;
        x[k] = from[k] + begin[k];
        v[k] = mine[k].speed;
    }
    [loop]
    for (uint n0 = 1; n0 <= h->steps; n0++) {
        float u = float(n0) / h->steps;
        [loop]
        for (uint k = 1; k < POINTS; k++) {
            float along = float(k) / SEGS;
            // An der Wurzel fest, an der Spitze lose
            float w = beat * lerp(1.7, .75, along), outer = 1.5 * along * g.wind;
            float3 aim = lerp(from[k], to[k], u), lead = carried + (to[k] - from[k]) / dt;
            // Implizit: bleibt bei jeder Bildrate und Steifheit ruhig
            float3 push = w * w * (aim - x[k]) + heavy + inner * lead + outer * wind;
            v[k] = (v[k] + tick * push) / (1 + tick * (inner + outer) + sq(tick * w));
            float3 q = x[k] + (v[k] - carried) * tick, was = q;
            // Nicht in die Haut hinein
            float high = dot(q, up), least = dot(to[k], up) * (dot(to[k], up) > 0 ? .3 : 1);
            q += up * max(least - high, 0);
            if (hug) {
                float3 o = q - c;
                float r = length(o);
                if (r < ring) q = c + o * (ring / max(r, 1e-5));
            }
            // Haare dehnen sich nicht
            q = x[k - 1] + normalize(q - x[k - 1] + 1e-7) * part;
            v[k] += (q - was) / tick * .85;
            x[k] = q;
        }
    }
    [loop]
    for (uint k = 0; k < POINTS; k++) {
        float3 d = x[k] - to[k];
        bool fine = all(isfinite(d)) && dot(d, d) < 9 * len * len;
        mine[k].old = begin[k];
        mine[k].now = fine ? d : 0;
        mine[k].speed = fine ? v[k] : 0;
    }
}
