#pragma once
#include "trace.slang"

struct Hazy {
    float3 o, d, w, c, tint, add;
    float t;
    uint kind;
};
static const uint H_THERE = 1, H_SKY = 2, H_SEEN = 4;
static const uint HAZY_END = 0, HAZY_FRONT = 1, HAZY_INNER = 2;

groupshared Hazy HAZY[3 * 64];
groupshared float3 SHARE[64];
static uint SLOT;

void hazy(uint which, float3 o, float3 d, float t, bool sky, float3 w, float3 c, float3 tint, float3 add) {
    Hazy h = { o, d, w, c, tint, add, t, H_THERE | (sky ? H_SKY : 0u) | (SEEN ? H_SEEN : 0u) };
    HAZY[which * 64 + SLOT] = h;
}
float4 mists_plain(Frame* f, float3 o, float3 d, float t) {
    float4 sum = 0;
    for (uint k = 0; k < min(f->mists_n, 32u); k++) {
        Mist m = f->mists[k];
        float3 q = mist_local(m, o), v = float3(dot(d, m.x), dot(d, m.y), dot(d, m.z));
        v = select(abs(v) < 1e-6, float3(1e-6), v);
        float3 x = (-1 - q) / v, y = (1 - q) / v, lo = min(x, y), hi = max(x, y);
        float from = max(max(lo.x, lo.y), max(lo.z, 0)), way = min(min(hi.x, hi.y), min(hi.z, t)) - from;
        if (way <= 0) continue;
        q += v * from;
        v *= way;
        float body = mist_body(m, q + v * .1127) * .2778 + mist_body(m, q + v * .5) * .4444
            + mist_body(m, q + v * .8873) * .2778;
        sum += float4(m.color, 1) * (m.density * way * body * lerp(1, .8, m.clumps));
    }
    return sum;
}
float3 in_fog_plain(Frame* f, float3 o, float3 d, float t, bool sky, float3 c) {
    if (!foggy(f)) return c;
    float way = sky ? f->fog_far : min(t, f->fog_far);
    float4 od = f->fog_density * (low_way(f, o.y, d.y, way) * 1.12 + .10 * way) + mists_plain(f, o, d, way);
    float k = exp(-od.a), gone = 1 - k;
    float3 p = o + d * (gone > .01 ? way * (1 / od.a - k / gone) : way * .5);
    float clear = cloud_shade(f, p);
    float3 l = ambient_fog(f, p);
    if (sunny(f, clear)) l += f->sun_color * clear * sun_in_fog(f, dot(d, f->sun_dir));
    l *= lerp(float3(1), f->air->sand_color, saturate(f->air->sand * 1.5));
    float4 near = float4(l * od.rgb * (gone / max(od.a, 1e-7)), k);
    float4 v = fog_whole(f, o.y, d, t, sky, near, fog_from(f, o, d, f->fog_far, sky ? 9000 : t));
    return c * v.a + v.rgb;
}
float3 hazed(Frame* f, uint which) {
    Hazy h = HAZY[which * 64 + SLOT];
    float3 c = h.c;
    if ((h.kind & H_SEEN) != 0) c = cleared(f, h.o + h.d * h.t, c);
    return h.w * in_fog_plain(f, h.o, h.d, h.t, (h.kind & H_SKY) != 0, c * h.tint + h.add);
}
