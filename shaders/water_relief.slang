// Relief eines Bildpunkts Wasser: Wellenfelder, Ringe und der Stau vor Steinen ergeben zusammen die Neigung.
#pragma once
#include "noise.slang"
#include "water_open.slang"
#include "water_rain.slang"
#include "water_spot.slang"

struct Relief {
    Wave wave;
    float2 slope;
    float ring; // Steilheit der Wellenringe
    float crest; // brechende Kämme der Dünung
    // Nur auf dem offenen Meer, siehe OpenSea
    float rough;
    float lift;
    float2 wash;
    float far;
};

/// Neigung der Wellenringe
float2 ring_slope(float2 xz) {
    float2 r = (xz - pc.s->ripple_pos) / pc.s->ripple_size + .5;
    if (any(r <= .01) || any(r >= .99)) return 0;
    float e = 1.0 / 512;
    float hx = T2[pc.s->ripple].SampleLevel(S_LINEAR, r + float2(e, 0), 0).x
        - T2[pc.s->ripple].SampleLevel(S_LINEAR, r - float2(e, 0), 0).x;
    float hz = T2[pc.s->ripple].SampleLevel(S_LINEAR, r + float2(0, e), 0).x
        - T2[pc.s->ripple].SampleLevel(S_LINEAR, r - float2(0, e), 0).x;
    return float2(hx, hz) / (2 * e * pc.s->ripple_size);
}
/// Stau vor Steinen, Mulde dahinter
float2 river_slope(float2 xz) {
    float e = pc.s->ripple_size / 512, z;
    return float2(river_at(xz + float2(e, 0), z).w - river_at(xz - float2(e, 0), z).w,
               river_at(xz + float2(0, e), z).w - river_at(xz - float2(0, e), z).w)
        / (2 * e);
}
/// Neigung des gerechneten Spiegels
float2 level_slope(float2 p) {
    Tide* t = pc.s->tide;
    float2 u = in_window(t, p);
    float e = 1.0 / float(t->n);
#define LEVEL(q) T2[t->level].SampleLevel(S_LINEAR, u + q, 0).x
    float2 g = float2(LEVEL(float2(e, 0)) - LEVEL(float2(-e, 0)), LEVEL(float2(0, e)) - LEVEL(float2(0, -e)));
#undef LEVEL
    g /= 2 * e * t->size;
    // Neben dem Wasser stehen keine Höhen
    return any(abs(g) > 8) ? float2(0) : g;
}
/// Windwellen ohne sichtbare Kacheln: eine zweite Lage, gedreht und größer, und Böen, die über das Wasser ziehen
Wave open_waves(Spot s, float amount) {
    float2 p = s.live && s.sea > 0 ? s.rest : s.p.xz;
    float gust = .55 + .9 * vnoise(float3(p * .021 + pc.f->time * .05, pc.f->time * .03));
    Wave a = flow_waves(p, s.flow, s.pxm, amount * gust);
    float2 q = float2(p.x * .77 - p.y * .64, p.x * .64 + p.y * .77) * .43 + 9;
    Wave b = waves_at(q, s.pxm * .43, amount * gust);
    float k = smoothstep(4, 40, s.dist) * .8;
    float2 quer = float2(b.slope.x * .77 + b.slope.y * .64, b.slope.y * .77 - b.slope.x * .64);
    a.slope = a.slope * lerp(1, .75, k) + quer * k;
    a.fold = lerp(a.fold, min(a.fold, b.fold), k);
    return a;
}
Relief relief_live(Spot s, float waves, float rain) {
    Live* l = pc.s->tide->list + (uint(s.id + .5) - 1);
    Relief r = {};
    float amount = waves * (1 + min(s.speed, 4) * .35) * smoothstep(0, .35, s.thick);
    bool wide = l->ocean != nullptr && s.sea >= 1;
    if (!wide) r.wave = open_waves(s, amount);
    float2 g = s.fine && !wide ? level_slope(s.p.xz) : float2(0);
    if (s.sea > 0 && l->trains_n > 0) {
        float3 w = swell_slope(l, s.rest, s.pxm);
        g = lerp(g, w.xy, s.sea);
        r.crest = smoothstep(.55, .22, w.z + (vnoise(float3(s.rest * .6, pc.f->time * .4)) - .5) * .25) * s.sea;
    }
    if (s.sea > 0 && l->ocean != nullptr) {
        OpenSea q = open_sea(l, s, rain);
        float gust = .7 + .6 * vnoise(float3(s.p.xz * .05 - l->ocean->wind * pc.f->time * .12, pc.f->time * .05));
        // Ohne Grund dahinter ist es tief, wie flach man auch darüber schaut
        float room = s.bed_z > 0 ? smoothstep(0, .35, s.thick) : 1;
        Wave w = ocean_fine(l->ocean, s.rest, s.pxm, waves * l->ocean->ripple * gust * room);
        r.wave.slope = lerp(r.wave.slope, w.slope, s.sea);
        r.wave.lap = lerp(r.wave.lap, w.lap, s.sea);
        r.wave.fold = lerp(r.wave.fold, w.fold, s.sea);
        g = lerp(g, q.slope, s.sea);
        r.rough = q.rough * s.sea;
        r.lift = q.lift * s.sea;
        r.wash = q.wash * s.sea;
        r.far = q.far * s.sea;
    }
    float2 rings = ring_slope(s.p.xz);
    r.ring = length(rings);
    r.slope = r.wave.slope + g + rings;
    return r;
}
Relief relief_at(Spot s, float waves, float rain) {
    if (s.live) {
        Relief q = relief_live(s, waves, rain);
        q.slope += rain_slope(s.p.xz, pc.f->time, rain, s.pxm);
        return q;
    }
    float amount = waves * (1 + min(s.speed, 4) * .45) * smoothstep(0, .25, s.thick + s.steep);
    Relief r = {};
    r.wave = flow_waves(s.p.xz, s.flow, s.pxm, amount);
    r.slope = r.wave.slope;
    if (pc.s->ripple != NONE) {
        float2 g = ring_slope(s.p.xz);
        r.slope += g;
        r.ring = length(g);
    }
    if (s.sim_k > 0) r.slope += clamp(river_slope(s.p.xz), -1.2, 1.2) * smoothstep(.42, .2, s.steep) * .8;
    r.slope += rain_slope(s.p.xz, pc.f->time, rain, s.pxm);
    return r;
}
