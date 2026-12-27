#pragma once
#include "trace.slang"

struct Hazy {
    float3 o, d;
    float t;
    uint kind;
    uint3 w_c, tint_add;
};
static const uint H_THERE = 1, H_SKY = 2, H_SEEN = 4;
static const uint HAZY_END = 0, HAZY_FRONT = 1, HAZY_INNER = 2;

groupshared Hazy HAZY[3 * 64];
groupshared uint2 SHARE[64];
static uint SLOT;

uint3 halves(float3 a, float3 b) { return f32tof16(min(a, 65000)) | f32tof16(min(b, 65000)) << 16; }
float3 lower(uint3 v) { return f16tof32(v & 0xffff); }
float3 upper(uint3 v) { return f16tof32(v >> 16); }
void set_share(float3 c) { SHARE[SLOT] = halves(c, float3(c.z, 0, 0)).xy; }
float3 share_of() { return float3(lower(SHARE[SLOT].xyy).xy, upper(SHARE[SLOT].xxx).x); }

void hazy(uint which, float3 o, float3 d, float t, bool sky, float3 w, float3 c, float3 tint, float3 add) {
    uint kind = H_THERE | (sky ? H_SKY : 0u) | (SEEN ? H_SEEN : 0u);
    Hazy h = { o, d, t, kind, halves(w, c), halves(tint, add) };
    HAZY[which * 64 + SLOT] = h;
}
void hazy_red(float w, float c, float add) {
    HAZY[SLOT].w_c.x = halves(w, c).x;
    HAZY[SLOT].tint_add.x = halves(1, add).x;
}
void hazy_blue(float w, float c, float add) {
    HAZY[SLOT].w_c.z = halves(w, c).x;
    HAZY[SLOT].tint_add.z = halves(1, add).x;
}
void hazy_less(uint which, float3 k) {
    uint3 v = HAZY[which * 64 + SLOT].w_c;
    HAZY[which * 64 + SLOT].w_c = halves(lower(v) / k, upper(v));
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
    float3 c = upper(h.w_c);
    if ((h.kind & H_SEEN) != 0) c = cleared(f, h.o + h.d * h.t, c);
    c = c * lower(h.tint_add) + upper(h.tint_add);
    return lower(h.w_c) * in_fog_plain(f, h.o, h.d, h.t, (h.kind & H_SKY) != 0, c);
}
