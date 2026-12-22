// Relief eines Bildpunkts Wasser: Wellenfelder, Ringe und der Stau vor Steinen ergeben zusammen die Neigung.
#pragma once
#include "water_spot.slang"

struct Relief {
    Wave wave;
    float2 slope;
    float ring; // Steilheit der Wellenringe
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
Relief relief_at(Spot s, float waves) {
    float amount = waves * (1 + min(s.speed, 4) * .45) * smoothstep(0, .25, s.thick + s.steep);
    Relief r;
    r.wave = flow_waves(s.p.xz, s.flow, s.pxm, amount);
    r.slope = r.wave.slope;
    r.ring = 0;
    if (pc.s->ripple != NONE) {
        float2 g = ring_slope(s.p.xz);
        r.slope += g;
        r.ring = length(g);
    }
    if (s.sim_k > 0) r.slope += clamp(river_slope(s.p.xz), -1.2, 1.2) * smoothstep(.42, .2, s.steep) * .8;
    return r;
}
