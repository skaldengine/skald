#pragma once
#include "noise.slang"
#include "rays.slang"
#include "trace.slang"
#include "water_dress.slang"
#include "water_spot.slang"

float fall_rho(float3 q, float e, float h, float run, float seed, float distant) {
    bool fine = distant < .1;
    float above = smoothstep(.2, 7, h), y = q.y - run;
    q.x += (vnoise(float3(q.x * .55, y * .16, seed)) - .5) * .9 * above;
    float strand = smoothstep(.22, .62,
        vnoise(float3(q.x * .95 + seed * 7, q.y * .035, seed)) * .75
            + vnoise(float3(q.x * 2.7 + seed * 3, q.y * .06, seed + 5)) * .25);
    float big = vnoise(float3(q.x * 1.5, y * .42, q.z * 1.6 + seed));
    float v = y + big * 1.9;
    float middle = vnoise(float3(q.x * 3.6, v * .95, q.z * 3.4 + 9));
    float small = vnoise(float3(q.x * 9.5, v * 2.1, q.z * 8 + 3));
    small = lerp(small, .5, distant * .85);
    middle = lerp(middle, .5, distant * .35);
    float thread = fine
        ? vnoise(float3(q.x * 31, v * 1.5, q.z * 14 + 21)) * .6 + vnoise(float3(q.x * 64, v * 3.6, q.z * 25)) * .4
        : .5;
    thread = lerp(thread, .5, saturate(distant * 10));
    float w0 = lerp(.16, .52, smoothstep(0, 2.5, h)) + (vnoise(float3(q.x * .8, y * .25, seed + 31)) - .5) * .5 * above;
    float thick = lerp(.07, .36, above) * (.55 + .75 * strand);
    float sheet = exp(-sq((q.z - w0) / thick));
    float rim = 1 - smoothstep(.72, 1.12, abs(e) + (big - .5) * .55 * above + (middle - .5) * .35);
    float n = big * .34 + middle * .30 + small * .20 + thread * .16;
    n = (n - .5) * 1.75 + .5;
    float spread = lerp(.24, .56 - .20 * strand, above);
    float d = smoothstep(spread - .10 * distant, spread + lerp(.30, .46, distant), n) * sheet * rim
        * lerp(1, .22 + .95 * strand, above);
    return d * lerp(7, 6, above);
}

float free_way(Frame* f, float3 o, float3 d, float tmax) {
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r;
    r.Origin = o;
    r.Direction = d;
    r.TMin = .02;
    r.TMax = tmax;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 8, r);
    WALK(q, f)
    return q.CommittedStatus() == COMMITTED_NOTHING ? tmax : q.CommittedRayT();
}

struct Curtain {
    float3 across, down, out_;
    float h;
    float shift;
    float stretch;
    float seed;
};
Curtain curtain_at(Spot s, float speed, float t) {
    float2 fd = normalize(s.flow + 1e-4);
    float fs = sqrt(max(1 - s.steep * s.steep, 0));
    float tempo = speed * 4.5;
    Curtain c;
    c.across = float3(-fd.y, 0, fd.x);
    c.down = float3(fd.x * fs, -s.steep, fd.y * fs);
    c.out_ = float3(fd.x * s.steep, fs, fd.y * s.steep);
    c.h = s.place.z;
    c.shift = t * tempo;
    c.stretch = tempo / max(s.speed, .5);
    c.seed = s.id * 1.7;
    return c;
}

float2 stones_in_fall(Frame* f, Spot s, Curtain c) {
    float2 suv = s.place.xy;
    float3 middle = s.p - c.out_ * .42 + c.across * (vnoise(float3(suv.x * 3, suv.y * .8 - c.shift, 4)) - .5) * .35;
    float above = free_way(f, middle, -c.down, 3.2);
    float beneath = free_way(f, middle, c.down, .9);
    float gap = smoothstep(3.2, .2, above) * step(.05, above) * lerp(1, .3, smoothstep(30, 65, s.dist));
    return float2(gap, smoothstep(.9, .05, beneath));
}

float3 march_fall(Frame* f, Spot s, Curtain c, float2 stones, float3 sun, float3 lamps, out float tr) {
    float3 ld = float3(dot(f->sun_dir, c.across), dot(f->sun_dir, c.down) * c.stretch, -dot(f->sun_dir, c.out_)) * .16;
    float dw = -dot(s.d, c.out_);
    float len = min(1.15 / max(abs(dw), .28), 3.2);
    float before = dw > 0 ? 0 : -len;
    len = min(len, max(length(s.bed - s.p) - before, 0));
    if (before < 0) len = min(len, s.dist);
    float distant = smoothstep(20, 60, s.dist);
    int M = int4(8, 10, 14, 20)[f->water - 1];
    float ds = len / M;
    tr = 1;
    float3 ls = 0, env = ambient_foam(f, s.p, -s.d);
    float ph = .55 + 1.5 * pow(saturate(dot(s.d, f->sun_dir)), 5);
    for (int k = 0; k < M && tr > .02; k++) {
        float a = before + (k + blue2(f, uint2(s.px), 5).x) * ds;
        float3 q = float3(s.place.x + dot(s.d, c.across) * a, s.place.y + dot(s.d, c.down) * a * c.stretch, a * dw);
        float e = s.edge + dot(s.d, c.across) * a / s.half;
        float hh = max(c.h + dot(s.d, c.down) * a, 0);
        float rho = fall_rho(q, e, hh, c.shift, c.seed, distant) * (1 - .82 * stones.x) * (1 + 2.2 * stones.y);
        if (rho < .01) continue;
        float sunward = fall_rho(q + ld, e, hh, c.shift, c.seed, max(distant, .1));
        float sh = lerp(.10, 1, exp(-sunward * .62)), aus = 1 - exp(-rho * ds * 1.7);
        ls += tr * aus * (sun * sh * ph * .25 + (env + lamps) * lerp(.26, .92, exp(-sunward * .5)));
        tr *= 1 - aus;
    }
    return ls;
}

float3 falling_water(Frame* f, Spot s, Water* w, float3 c, float3 under, float3 sun, Dress look, float k,
    inout uint r, float2 bl) {
    Curtain v = curtain_at(s, w->speed, f->time);
    float2 stones = stones_in_fall(f, s, v);
    float3 lamps = 0;
    Light l;
    float3 ld, e;
    float di;
    if (pick_light(f, s.p, -s.d, r, l, ld, di, e, bl)) lamps = min(e / PI * .38, 3);
    float tr;
    float3 white = dyed(look, march_fall(f, s, v, stones, sun, lamps, tr) * float3(.88, .92, .94));
    float unrest = (vnoise(float3(s.place.x * 2.2, s.place.y * .6 - v.shift, 8)) - .5) * 1.6;
    float glass = smoothstep(1.3, .05, v.h + unrest) * smoothstep(1.02, .90, abs(s.edge));
    float3 behind = lerp(under * lerp(1, .82, smoothstep(1.1, .7, abs(s.edge)) * .6), c, glass);
    return lerp(c, lerp(behind * tr + white, c, glass * .55), k);
}
