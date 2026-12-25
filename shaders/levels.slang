#pragma once
#ifdef RASTER
#include "raster_lists.slang"
#else
#include "geometry_lists.slang"
#endif

static const uint AT_START = 1, AT_END = 2, AT_BOTH = 3;
static const uint LEAVING = 128;

float2 err_ends(InstanceView i, float4 sphere, float err) {
    Scene f = here();
    precise float3 c = xform(i.m0, i.m1, i.m2, sphere.xyz);
    precise float3 go = (c - xform(i.p0, i.p1, i.p2, sphere.xyz)) / max(f.dt, .004);
    if (dot(go, go) > 1e4) go = 0;
    precise float r = sphere.w * i.scale, e = err * i.scale * i.lod_bias;
    precise float far = length(c + go * f.level_time.y - f.level_b);
    precise float end = e * f.level_px.y / max(far - r, f.near);
    if (f.level_mix >= 1 || r * f.level_px.y * f.lod < f.level_min * far) return float2(end, end);
    precise float start = length(c - go * f.level_time.x - f.level_a);
    start = e * f.level_px.x / max(start - r, f.near);
    return float2(start, end);
}
uint too_coarse(InstanceView i, float4 sphere, float err) {
    float2 e = given(i.skinned) ? float2(err > i.lod_error ? 2 : 0, err > i.lod_bias ? 2 : 0)
                                : err_ends(i, sphere, err);
    return (e.x > 1 ? AT_START : 0) | (e.y > 1 ? AT_END : 0);
}

static const uint PAGE_SLOT = 0xffff, PAGE_NEW = 1u << 30, PAGE_WAITS = 1u << 31;
uint page_ends(uint entry) {
    if (entry == HERE) return AT_BOTH;
    if (entry == NONE || (entry & PAGE_WAITS) != 0) return 0;
    return (entry & PAGE_NEW) != 0 ? AT_END : AT_BOTH;
}

uint fade_state(Scene f, uint ends) {
    if (ends == AT_BOTH) return 0;
    return 1 + uint(saturate(f.level_mix) * 126) | (ends == AT_START ? LEAVING : 0);
}
bool level_hides(uint state, float n) {
    bool under = n * 128 < float(state & 127);
    return state != 0 && under == ((state & LEAVING) != 0);
}
